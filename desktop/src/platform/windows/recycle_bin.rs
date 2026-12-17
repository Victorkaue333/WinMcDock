//! Lixeira (Recycle Bin): state, stock icon, open, empty and change notifications.
//!
//! State changes arrive by `SHChangeNotifyRegister` on the platform window (no polling); the
//! window debounces them and re-reads the state on a worker (`SHQueryRecycleBin` walks every
//! drive and can be slow). Emptying always goes through the Windows confirmation dialog.

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    FOF_ALLOWUNDO, FOF_WANTNUKEWARNING, FOFX_RECYCLEONDELETE, FOLDERID_RecycleBinFolder,
    FileOperation, IFileOperation, IShellItem, KF_FLAG_DEFAULT, SEE_MASK_FLAG_NO_UI,
    SHCNE_ALLEVENTS, SHCNRF_InterruptLevel, SHCNRF_ShellLevel, SHChangeNotifyDeregister,
    SHChangeNotifyEntry, SHChangeNotifyRegister, SHCreateItemFromParsingName, SHELLEXECUTEINFOW,
    SHEmptyRecycleBinW, SHGSI_SYSICONINDEX, SHGetKnownFolderIDList, SHGetStockIconInfo,
    SHQUERYRBINFO, SHQueryRecycleBinW, SHSTOCKICONINFO, SIID_RECYCLER, SIID_RECYCLERFULL,
    ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{BOOL, HSTRING, PCWSTR, w};

use super::icons::jumbo_by_index;
use super::window_manager::{ComApartment, os_error};
use crate::core::RgbaImage;
use crate::platform::{PlatformError, PlatformResult};

/// Whether the Recycle Bin of all drives holds at least one item. Blocking.
pub fn is_full() -> PlatformResult<bool> {
    let mut info = SHQUERYRBINFO {
        cbSize: size_of::<SHQUERYRBINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: null root path = all drives; `info` is a correctly sized out struct.
    unsafe { SHQueryRecycleBinW(PCWSTR::null(), &mut info) }
        .map_err(|e| os_error("SHQueryRecycleBinW", &e))?;
    Ok(info.i64NumItems > 0)
}

/// System stock icon of the empty or full bin, at jumbo size. Blocking.
pub fn icon(full: bool) -> PlatformResult<RgbaImage> {
    let _com = ComApartment::enter();
    let mut info = SHSTOCKICONINFO {
        cbSize: size_of::<SHSTOCKICONINFO>() as u32,
        ..Default::default()
    };
    let id = if full {
        SIID_RECYCLERFULL
    } else {
        SIID_RECYCLER
    };
    // SAFETY: `info` is a correctly sized out struct; SYSICONINDEX returns no handle to free.
    unsafe { SHGetStockIconInfo(id, SHGSI_SYSICONINDEX, &mut info) }
        .map_err(|e| os_error("SHGetStockIconInfo", &e))?;
    jumbo_by_index(info.iSysImageIndex)
}

/// Opens the Recycle Bin folder in File Explorer. Blocking; call from a worker.
pub fn open() -> PlatformResult<()> {
    let _com = ComApartment::enter();
    let mut sei = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_FLAG_NO_UI,
        lpVerb: w!("open"),
        lpFile: w!("shell:RecycleBinFolder"),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // SAFETY: `sei` is fully initialized and its strings are static.
    unsafe { ShellExecuteExW(&mut sei) }.map_err(|e| os_error("ShellExecuteExW(RecycleBin)", &e))
}

/// Empties the Recycle Bin of all drives. Windows asks the user to confirm (no
/// `SHERB_NOCONFIRMATION`); a cancel comes back as an error. Blocking; never call it in tests.
pub fn empty() -> PlatformResult<()> {
    let _com = ComApartment::enter();
    // SAFETY: no owner window, null root path = all drives, flags 0 = confirmation, progress
    // and sound as the user configured them.
    unsafe { SHEmptyRecycleBinW(None, PCWSTR::null(), 0) }
        .map_err(|e| os_error("SHEmptyRecycleBinW", &e))
}

/// Moves files and folders to the Recycle Bin, as dropping them on the bin in Explorer does.
/// `FOF_ALLOWUNDO | FOFX_RECYCLEONDELETE` recycle instead of deleting; `FOF_WANTNUKEWARNING`
/// makes Windows ask before any item that cannot be recycled (too big, network drive) would be
/// deleted for good. Returns false if the user cancelled. Blocking (shows the shell's own
/// progress UI); call from a worker.
pub fn recycle(paths: &[std::path::PathBuf]) -> PlatformResult<bool> {
    let _com = ComApartment::enter();
    // SAFETY: COM activation of the documented FileOperation class on this STA; every item
    // and the operation are released by their wrappers.
    unsafe {
        let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)
            .map_err(|e| os_error("CoCreateInstance(FileOperation)", &e))?;
        op.SetOperationFlags(FOF_ALLOWUNDO | FOFX_RECYCLEONDELETE | FOF_WANTNUKEWARNING)
            .map_err(|e| os_error("IFileOperation::SetOperationFlags", &e))?;
        for p in paths {
            let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(p.as_os_str()), None)
                .map_err(|e| os_error("SHCreateItemFromParsingName", &e))?;
            op.DeleteItem(&item, None)
                .map_err(|e| os_error("IFileOperation::DeleteItem", &e))?;
        }
        op.PerformOperations()
            .map_err(|e| os_error("IFileOperation::PerformOperations", &e))?;
        let aborted = op.GetAnyOperationsAborted().is_ok_and(|b| b.as_bool());
        Ok(!aborted)
    }
}

/// Change-notification registration on the Recycle Bin folder; deregistered on drop.
pub(super) struct Watch {
    id: u32,
    pidl: *mut ITEMIDLIST,
}

impl Watch {
    /// Posts `msg` to `hwnd` (a window of the calling thread) on any change inside the bin.
    pub(super) fn register(hwnd: HWND, msg: u32) -> PlatformResult<Watch> {
        // SAFETY: known folder id and default flags; the returned PIDL is owned here and
        // freed in `Drop` (or below on failure).
        let pidl = unsafe {
            SHGetKnownFolderIDList(&FOLDERID_RecycleBinFolder, KF_FLAG_DEFAULT.0 as u32, None)
        }
        .map_err(|e| os_error("SHGetKnownFolderIDList(RecycleBin)", &e))?;
        let entry = SHChangeNotifyEntry {
            pidl,
            fRecursive: BOOL(1),
        };
        // SAFETY: `hwnd` belongs to this thread; `entry` points at a live PIDL. The parameters
        // of the posted message are not read (old-style delivery), so nothing must be locked.
        let id = unsafe {
            SHChangeNotifyRegister(
                hwnd,
                SHCNRF_ShellLevel | SHCNRF_InterruptLevel,
                SHCNE_ALLEVENTS.0 as i32,
                msg,
                1,
                &entry,
            )
        };
        if id == 0 {
            // SAFETY: frees the PIDL allocated above with the COM allocator.
            unsafe { CoTaskMemFree(Some(pidl as *const _)) };
            return Err(PlatformError::Unavailable {
                feature: "Recycle Bin change notifications",
            });
        }
        Ok(Watch { id, pidl })
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        // SAFETY: `id` came from a successful registration; the PIDL is freed after it.
        unsafe {
            if !SHChangeNotifyDeregister(self.id).as_bool() {
                tracing::warn!("SHChangeNotifyDeregister failed");
            }
            CoTaskMemFree(Some(self.pidl as *const _));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Read-only: queries the real bin and its stock icons. Never empties it.
    #[test]
    #[ignore = "reads the real Recycle Bin"]
    fn reads_state_and_icons() {
        let full = is_full().unwrap();
        for f in [false, true] {
            let img = icon(f).unwrap();
            assert!(img.width() >= 48, "jumbo icon expected");
        }
        eprintln!("recycle bin full={full}");
    }
}
