//! OLE drop target on the Dock window (RF-009): an `.exe`, an `.lnk` or a Start menu app dragged
//! from Explorer is pinned where it is dropped; files and folders dropped on the Lixeira go to
//! the Recycle Bin (never a permanent delete; see `recycle_bin::recycle`); files dropped on an
//! app icon are opened with that app.
//!
//! Registered on the UI thread (OLE needs an STA there). The callbacks run from that thread's
//! message dispatch during the drag; they only report positions and the parsed app. The
//! mutexes are never contended (one thread); `#[implement]` requires `Send + Sync`.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use windows::Win32::Foundation::{HWND, POINT, POINTL};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CoCreateInstance, IDataObject, IPersistFile, STGM_READ,
};
use windows::Win32::System::Ole::{
    DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_LINK, DROPEFFECT_MOVE, DROPEFFECT_NONE, IDropTarget,
    IDropTarget_Impl, OleInitialize, OleUninitialize, RegisterDragDrop, RevokeDragDrop,
};
use windows::Win32::System::SystemServices::{MODIFIERKEYS_FLAGS, SFGAO_FILESYSTEM};
use windows::Win32::UI::Shell::{
    IShellItemArray, IShellLinkW, SHCreateShellItemArrayFromDataObject, SIATTRIBFLAGS_AND,
    SIGDN_DESKTOPABSOLUTEPARSING, SIGDN_FILESYSPATH, SIGDN_NORMALDISPLAY, ShellLink,
};
use windows::core::{HSTRING, Interface, Ref, implement};

use super::is_file_path;
use super::window_manager::os_error;
use crate::core::{AppId, LaunchTarget, PinnedApp};
use crate::platform::PlatformResult;

/// Drag-and-drop input on the Dock, in client pixels of the Dock window.
#[derive(Debug, Clone, PartialEq)]
pub enum DropInput {
    /// Something the Dock accepts is over it: an app to pin (`pinnable`), files that the
    /// Lixeira takes (`on_trash`) or files over an app icon that would open them (`open_on`).
    Over {
        x: i32,
        y: i32,
        pinnable: bool,
        on_trash: bool,
        open_on: Option<AppId>,
    },
    /// The drag left the Dock or was cancelled.
    Leave,
    Drop {
        x: i32,
        y: i32,
        app: PinnedApp,
    },
    /// Files and folders dropped on the Lixeira.
    Recycle {
        paths: Vec<PathBuf>,
    },
    /// Files and folders dropped on an app icon: open them with that app.
    Open {
        app_id: AppId,
        paths: Vec<PathBuf>,
    },
}

/// Where things can land, in client px, kept current by the application so the drop effect
/// (a synchronous OLE answer) knows them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DropZones {
    /// Lixeira column `[left, right)`.
    pub trash: Option<(i32, i32)>,
    /// App icon columns `[left, right)`; the gaps between them stay pin slots.
    pub apps: Vec<(i32, i32, AppId)>,
}

/// Shared drop zones (named for the Lixeira, its first zone).
pub type TrashZone = Arc<Mutex<DropZones>>;

/// What a drop at a point would do.
#[derive(Debug, Clone, PartialEq)]
enum Landing {
    Recycle,
    Pin,
    Open(AppId),
    Nothing,
}

/// Files over the Lixeira are recycled; an app (`pinnable`) is pinned anywhere else; files
/// over an app icon open with it.
fn landing(z: &DropZones, x: i32, pinnable: bool, files: bool) -> Landing {
    let inside = |l: i32, r: i32| x >= l && x < r;
    if files && z.trash.is_some_and(|(l, r)| inside(l, r)) {
        Landing::Recycle
    } else if pinnable {
        Landing::Pin
    } else if let Some((_, _, id)) = z.apps.iter().find(|(l, r, _)| files && inside(*l, *r)) {
        Landing::Open(id.clone())
    } else {
        Landing::Nothing
    }
}

type Sink = Box<dyn FnMut(DropInput) + Send>;

/// Keeps the window registered; revokes and releases OLE on drop (before the window dies).
pub struct Registration {
    hwnd: HWND,
}

impl Registration {
    pub fn register(
        hwnd: HWND,
        trash: TrashZone,
        sink: impl FnMut(DropInput) + Send + 'static,
    ) -> PlatformResult<Self> {
        // SAFETY: OLE init on the calling (UI) thread, balanced in `Drop` or below on failure.
        unsafe { OleInitialize(None) }.map_err(|e| os_error("OleInitialize", &e))?;
        let target: IDropTarget = DropTarget {
            hwnd: hwnd.0 as usize,
            sink: Mutex::new(Box::new(sink)),
            pending: Mutex::new(None),
            files: Mutex::new(false),
            trash,
        }
        .into();
        // SAFETY: `hwnd` is a live window of this thread; OLE keeps its own reference.
        if let Err(e) = unsafe { RegisterDragDrop(hwnd, &target) } {
            // SAFETY: balances the OleInitialize above.
            unsafe { OleUninitialize() };
            return Err(os_error("RegisterDragDrop", &e));
        }
        Ok(Self { hwnd })
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        // SAFETY: revokes our own registration on the registering thread, then balances OLE.
        unsafe {
            if let Err(e) = RevokeDragDrop(self.hwnd) {
                tracing::warn!(error = %e, "RevokeDragDrop failed");
            }
            OleUninitialize();
        }
    }
}

#[implement(IDropTarget)]
struct DropTarget {
    hwnd: usize,
    sink: Mutex<Sink>,
    /// App parsed on enter; `None` = not pinnable.
    pending: Mutex<Option<PinnedApp>>,
    /// Every dragged item is a file system item (the Lixeira takes it).
    files: Mutex<bool>,
    trash: TrashZone,
}

impl DropTarget {
    fn send(&self, input: DropInput) {
        // Busy = re-entered from inside the sink: drop the intermediate position.
        if let Ok(mut sink) = self.sink.try_lock() {
            sink(input);
        }
    }

    fn has_pending(&self) -> bool {
        self.pending.lock().is_ok_and(|p| p.is_some())
    }

    fn set_pending(&self, app: Option<PinnedApp>, files: bool) {
        if let Ok(mut p) = self.pending.lock() {
            *p = app;
        }
        if let Ok(mut f) = self.files.lock() {
            *f = files;
        }
    }

    fn landing(&self, x: i32) -> Landing {
        let files = self.files.lock().is_ok_and(|f| *f);
        let pinnable = self.has_pending();
        self.trash
            .lock()
            .map_or(Landing::Nothing, |z| landing(&z, x, pinnable, files))
    }

    /// Reports the position and answers the drop effect: move to the bin, link (pin), copy
    /// (open with an app) or none.
    fn over(&self, pt: &POINTL, out: *mut DROPEFFECT) {
        let (x, y) = self.client(pt);
        let land = self.landing(x);
        let e = match land {
            Landing::Recycle => DROPEFFECT_MOVE,
            Landing::Pin => DROPEFFECT_LINK,
            Landing::Open(_) => DROPEFFECT_COPY,
            Landing::Nothing => DROPEFFECT_NONE,
        };
        if !out.is_null() {
            // SAFETY: OLE passes a valid in/out pointer (checked non-null).
            unsafe { *out = e };
        }
        if e != DROPEFFECT_NONE || self.files.lock().is_ok_and(|f| *f) {
            self.send(DropInput::Over {
                x,
                y,
                pinnable: land == Landing::Pin,
                on_trash: land == Landing::Recycle,
                open_on: match land {
                    Landing::Open(id) => Some(id),
                    _ => None,
                },
            });
        }
    }

    fn client(&self, pt: &POINTL) -> (i32, i32) {
        let mut p = POINT { x: pt.x, y: pt.y };
        // SAFETY: our own live window and a valid point; on failure the screen point is kept.
        let _ = unsafe { ScreenToClient(HWND(self.hwnd as *mut _), &mut p) };
        (p.x, p.y)
    }
}

impl IDropTarget_Impl for DropTarget_Impl {
    fn DragEnter(
        &self,
        data: Ref<IDataObject>,
        _keys: MODIFIERKEYS_FLAGS,
        pt: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> windows::core::Result<()> {
        let app = data.as_ref().and_then(pinnable);
        let files = data.as_ref().is_some_and(all_files);
        self.set_pending(app, files);
        self.over(pt, effect);
        Ok(())
    }

    fn DragOver(
        &self,
        _keys: MODIFIERKEYS_FLAGS,
        pt: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> windows::core::Result<()> {
        self.over(pt, effect);
        Ok(())
    }

    fn DragLeave(&self) -> windows::core::Result<()> {
        self.set_pending(None, false);
        self.send(DropInput::Leave);
        Ok(())
    }

    fn Drop(
        &self,
        data: Ref<IDataObject>,
        _keys: MODIFIERKEYS_FLAGS,
        pt: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> windows::core::Result<()> {
        let (x, y) = self.client(pt);
        let land = self.landing(x);
        let app = self.pending.lock().ok().and_then(|mut p| p.take());
        let paths = match land {
            Landing::Recycle | Landing::Open(_) => {
                data.as_ref().map(file_paths).unwrap_or_default()
            }
            _ => Vec::new(),
        };
        let (input, e) = match (land, app) {
            // NONE, not MOVE: a reported move lets the source delete the originals itself
            // (permanently). We recycle them on a worker instead.
            (Landing::Recycle, _) if !paths.is_empty() => {
                (DropInput::Recycle { paths }, DROPEFFECT_NONE)
            }
            (Landing::Open(app_id), _) if !paths.is_empty() => {
                (DropInput::Open { app_id, paths }, DROPEFFECT_COPY)
            }
            (Landing::Pin, Some(app)) => (DropInput::Drop { x, y, app }, DROPEFFECT_LINK),
            _ => (DropInput::Leave, DROPEFFECT_NONE),
        };
        self.set_pending(None, false);
        if !effect.is_null() {
            // SAFETY: OLE passes a valid in/out pointer (checked non-null).
            unsafe { *effect = e };
        }
        self.send(input);
        Ok(())
    }
}

/// First item of the dragged data as a pin, if it is an app.
fn pinnable(data: &IDataObject) -> Option<PinnedApp> {
    let items = shell_items(data)?;
    // SAFETY: plain COM calls on live interfaces; strings are freed by their wrappers.
    let (parsing, name) = unsafe {
        let item = items.GetItemAt(0).ok()?;
        let parsing = item.GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING).ok()?;
        let name = item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?;
        let out = (parsing.to_string().ok(), name.to_string().ok());
        windows::Win32::System::Com::CoTaskMemFree(Some(parsing.0 as *const _));
        windows::Win32::System::Com::CoTaskMemFree(Some(name.0 as *const _));
        out
    };
    let pin = classify(parsing?.trim(), name?.trim(), shortcut_target)?;
    tracing::debug!(app = %pin.app_id, "pinnable item dragged over the Dock");
    Some(pin)
}

fn shell_items(data: &IDataObject) -> Option<IShellItemArray> {
    // SAFETY: `data` is a live data object for the duration of the call.
    unsafe { SHCreateShellItemArrayFromDataObject(data) }.ok()
}

/// Every dragged item lives in the file system (so the Recycle Bin can take it).
fn all_files(data: &IDataObject) -> bool {
    shell_items(data).is_some_and(|items| {
        // SAFETY: plain COM call on a live array.
        unsafe { items.GetAttributes(SIATTRIBFLAGS_AND, SFGAO_FILESYSTEM) }
            .is_ok_and(|a| a.contains(SFGAO_FILESYSTEM))
    })
}

/// File system paths of the dragged items (items without one are skipped).
fn file_paths(data: &IDataObject) -> Vec<PathBuf> {
    let Some(items) = shell_items(data) else {
        return Vec::new();
    };
    // SAFETY: plain COM calls on live interfaces; each string is freed after copying.
    unsafe {
        let n = items.GetCount().unwrap_or(0);
        (0..n)
            .filter_map(|i| {
                let p = items
                    .GetItemAt(i)
                    .ok()?
                    .GetDisplayName(SIGDN_FILESYSPATH)
                    .ok()?;
                let s = p.to_string().ok();
                windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const _));
                s.map(PathBuf::from)
            })
            .collect()
    }
}

/// Desktop-absolute parsing name prefix of the Start menu's AppsFolder.
const APPS_FOLDER_PREFIX: &str = "::{4234D49B-0245-4DF3-B780-3893943456E1}\\";

/// Pure part of `pinnable`: an `.exe` or `.lnk` path, or an AppsFolder entry (AUMID or path).
/// `resolve` gives a shortcut's target, so a pinned `.lnk` groups the windows of its exe.
fn classify(
    parsing: &str,
    name: &str,
    resolve: impl Fn(&str) -> Option<String>,
) -> Option<PinnedApp> {
    let (inner, from_apps) = match parsing.get(..APPS_FOLDER_PREFIX.len()) {
        Some(p) if p.eq_ignore_ascii_case(APPS_FOLDER_PREFIX) => {
            (&parsing[APPS_FOLDER_PREFIX.len()..], true)
        }
        _ => (parsing, false),
    };
    if inner.is_empty() || name.is_empty() {
        return None;
    }
    let ext = |e: &str| {
        inner
            .rsplit_once('.')
            .is_some_and(|(_, x)| x.eq_ignore_ascii_case(e))
    };
    let display_name = name
        .strip_suffix(".exe")
        .or_else(|| name.strip_suffix(".EXE"))
        .unwrap_or(name)
        .to_owned();
    let (app_id, target) = if is_file_path(inner) && ext("exe") {
        (
            AppId::from_executable_path(inner),
            LaunchTarget::Executable {
                path: inner.into(),
                args: Vec::new(),
            },
        )
    } else if is_file_path(inner) && ext("lnk") {
        let exe = resolve(inner).filter(|t| t.to_lowercase().ends_with(".exe"));
        (
            AppId::from_executable_path(exe.as_deref().unwrap_or(inner)),
            LaunchTarget::Shortcut { path: inner.into() },
        )
    } else if from_apps && !is_file_path(inner) {
        (
            AppId::from_app_user_model_id(inner),
            LaunchTarget::AppUserModelId {
                id: inner.to_owned(),
            },
        )
    } else {
        return None;
    };
    Some(PinnedApp {
        app_id,
        display_name,
        target,
    })
}

/// Target path of a `.lnk` (empty for shortcuts to non-file items).
fn shortcut_target(lnk: &str) -> Option<String> {
    // SAFETY: COM activation of the documented ShellLink class on this STA thread; the buffer
    // outlives `GetPath`, which writes at most its length.
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let file: IPersistFile = link.cast().ok()?;
        file.Load(&HSTRING::from(lnk), STGM_READ).ok()?;
        let mut buf = [0u16; 1024];
        link.GetPath(&mut buf, std::ptr::null_mut(), 0).ok()?;
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let s = String::from_utf16_lossy(&buf[..len]);
        (!s.is_empty()).then_some(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn classifies_exe_lnk_and_apps_folder() {
        let exe = classify(r"C:\Tools\Foo.exe", "Foo.exe", none).unwrap();
        assert_eq!(exe.app_id.as_str(), r"c:\tools\foo.exe");
        assert_eq!(exe.display_name, "Foo");
        assert!(matches!(exe.target, LaunchTarget::Executable { .. }));

        let lnk = classify(r"C:\Users\u\Desktop\Bar.lnk", "Bar", |_| {
            Some(r"C:\Apps\Bar.exe".into())
        })
        .unwrap();
        assert_eq!(lnk.app_id.as_str(), r"c:\apps\bar.exe");
        assert!(matches!(lnk.target, LaunchTarget::Shortcut { .. }));
        let unresolved = classify(r"C:\x\Doc.lnk", "Doc", none).unwrap();
        assert_eq!(unresolved.app_id.as_str(), r"c:\x\doc.lnk");

        let pkg = classify(
            "::{4234d49b-0245-4df3-b780-3893943456e1}\\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App",
            "Calculadora",
            none,
        )
        .unwrap();
        assert_eq!(
            pkg.app_id.as_str(),
            "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"
        );
        assert!(matches!(pkg.target, LaunchTarget::AppUserModelId { .. }));
        let start_exe = classify(
            "::{4234D49B-0245-4DF3-B780-3893943456E1}\\C:\\Apps\\Baz.exe",
            "Baz",
            none,
        )
        .unwrap();
        assert!(matches!(start_exe.target, LaunchTarget::Executable { .. }));
    }

    #[test]
    fn drop_lands_on_bin_pin_or_app_icon() {
        let foo = AppId::from_executable_path(r"C:\Apps\foo.exe");
        let z = DropZones {
            trash: Some((300, 340)),
            apps: vec![(100, 144, foo.clone())],
        };
        assert_eq!(landing(&z, 320, false, true), Landing::Recycle);
        assert_eq!(
            landing(&z, 320, true, true),
            Landing::Recycle,
            "bin wins for files"
        );
        assert_eq!(
            landing(&z, 120, true, true),
            Landing::Pin,
            "an app pins, even on an icon"
        );
        assert_eq!(landing(&z, 120, false, true), Landing::Open(foo));
        assert_eq!(
            landing(&z, 144, false, true),
            Landing::Nothing,
            "gap between icons"
        );
        assert_eq!(
            landing(&z, 120, false, false),
            Landing::Nothing,
            "not files"
        );
        assert_eq!(landing(&z, 200, true, false), Landing::Pin);
    }

    #[test]
    fn rejects_documents_folders_and_empty() {
        assert!(classify(r"C:\Docs\report.pdf", "report", none).is_none());
        assert!(classify(r"C:\Docs", "Docs", none).is_none());
        assert!(classify("::{645FF040-5081-101B-9F08-00AA002F954E}", "Lixeira", none).is_none());
        assert!(classify("", "x", none).is_none());
    }
}
