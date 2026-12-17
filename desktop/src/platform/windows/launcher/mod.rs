//! `AppLauncher`: start executables, shortcuts and packaged apps (AppUserModelID).

use std::path::{Path, PathBuf};

use windows::Win32::System::Com::{CLSCTX_LOCAL_SERVER, CoCreateInstance};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    AO_NONE, ApplicationActivationManager, IApplicationActivationManager, ILCreateFromPathW,
    ILFree, IShellItemArray, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC,
    SHCreateShellItemArrayFromIDLists, SHELLEXECUTEINFOW, SHOpenFolderAndSelectItems,
    ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, PCWSTR, w};

use super::WindowsPlatform;
use super::window_manager::ComApartment;
use crate::core::LaunchTarget;
use crate::platform::{AppLauncher, PlatformError, PlatformResult};

/// Quotes one argument so `CommandLineToArgvW` (and the MSVC CRT) reads it back unchanged.
fn quote_arg(arg: &str) -> String {
    if !arg.is_empty() && !arg.contains([' ', '\t', '\n', '"']) {
        return arg.to_owned();
    }
    let mut out = String::from('"');
    let mut backslashes = 0;
    for c in arg.chars() {
        match c {
            '\\' => backslashes += 1,
            '"' => {
                out.extend(std::iter::repeat_n('\\', backslashes * 2 + 1));
                out.push('"');
                backslashes = 0;
            }
            _ => {
                out.extend(std::iter::repeat_n('\\', backslashes));
                out.push(c);
                backslashes = 0;
            }
        }
    }
    out.extend(std::iter::repeat_n('\\', backslashes * 2));
    out.push('"');
    out
}

fn join_args(args: &[String]) -> String {
    args.iter()
        .map(|a| quote_arg(a))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Typed mapping of launch failures: missing target, refusal (incl. a cancelled UAC prompt),
/// or the raw OS code.
fn launch_error(api: &'static str, e: &windows::core::Error) -> PlatformError {
    const NOT_FOUND: [u32; 5] = [
        0x8007_0002, // ERROR_FILE_NOT_FOUND
        0x8007_0003, // ERROR_PATH_NOT_FOUND
        0x8007_0483, // ERROR_NO_ASSOCIATION
        0x8027_0254, // E_APPLICATION_NOT_REGISTERED (unknown AppUserModelID)
        0x8007_3CF1, // ERROR_INSTALL_PACKAGE_NOT_FOUND (AppUserModelID of no installed package)
    ];
    const DENIED: [u32; 2] = [
        0x8007_0005, // E_ACCESSDENIED
        0x8007_04C7, // ERROR_CANCELLED
    ];
    let code = e.code().0 as u32;
    if NOT_FOUND.contains(&code) {
        PlatformError::NotFound
    } else if DENIED.contains(&code) {
        PlatformError::Denied { operation: api }
    } else {
        PlatformError::Os {
            api,
            code: code as i32,
        }
    }
}

fn shell_execute(file: &Path, args: &[String]) -> PlatformResult<()> {
    let _com = ComApartment::enter();
    let file = HSTRING::from(file.as_os_str());
    let params = HSTRING::from(join_args(args));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        // NO_UI: failures come back typed instead of as a dialog on the user's screen.
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: w!("open"),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: if args.is_empty() {
            PCWSTR::null()
        } else {
            PCWSTR(params.as_ptr())
        },
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // SAFETY: every pointer in `info` borrows an HSTRING alive until the call returns.
    unsafe { ShellExecuteExW(&mut info) }.map_err(|e| launch_error("ShellExecuteExW", &e))
}

/// Shell "open" verb: a folder opens in Explorer, an `https://` URL in the default browser.
pub fn shell_open(target: &Path) -> PlatformResult<()> {
    shell_execute(target, &[])
}

fn activate_aumid(id: &str) -> PlatformResult<u32> {
    let _com = ComApartment::enter();
    // SAFETY: standard COM activation of a system class on a COM-initialized thread.
    let manager: IApplicationActivationManager =
        unsafe { CoCreateInstance(&ApplicationActivationManager, None, CLSCTX_LOCAL_SERVER) }
            .map_err(|e| launch_error("CoCreateInstance(ApplicationActivationManager)", &e))?;
    // SAFETY: the id string outlives the call; no arguments are passed.
    unsafe { manager.ActivateApplication(&HSTRING::from(id), PCWSTR::null(), AO_NONE) }
        .map_err(|e| launch_error("ActivateApplication", &e))
}

/// Opens `paths` with the app of `target` (files dropped on its Dock icon): an exe gets them
/// as arguments, a packaged app through `ActivateForFile` (its declared file types only).
pub fn open_with(target: &LaunchTarget, paths: &[PathBuf]) -> PlatformResult<()> {
    let files: Vec<String> = paths.iter().map(|p| p.display().to_string()).collect();
    match target {
        LaunchTarget::Executable { path, args } => {
            shell_execute(path, &[args.as_slice(), files.as_slice()].concat())
        }
        LaunchTarget::Shortcut { path } => shell_execute(path, &files),
        LaunchTarget::AppUserModelId { id } => {
            let _com = ComApartment::enter();
            let items = item_array(paths)?;
            // SAFETY: standard COM activation of a system class on a COM-initialized thread.
            let manager: IApplicationActivationManager = unsafe {
                CoCreateInstance(&ApplicationActivationManager, None, CLSCTX_LOCAL_SERVER)
            }
            .map_err(|e| launch_error("CoCreateInstance(ApplicationActivationManager)", &e))?;
            // SAFETY: the id and the array are alive for the call.
            unsafe { manager.ActivateForFile(&HSTRING::from(id.as_str()), &items, w!("open")) }
                .map(|_| ())
                .map_err(|e| launch_error("ActivateForFile", &e))
        }
    }
}

/// Item ID list of a file system path; freed by `Pidl`'s drop.
struct Pidl(*mut ITEMIDLIST);

impl Pidl {
    fn new(path: &Path) -> Option<Self> {
        // SAFETY: the path string outlives the call; a null result means "not found".
        let p = unsafe { ILCreateFromPathW(&HSTRING::from(path.as_os_str())) };
        (!p.is_null()).then_some(Self(p))
    }
}

impl Drop for Pidl {
    fn drop(&mut self) {
        // SAFETY: frees a list allocated by ILCreateFromPathW, once.
        unsafe { ILFree(Some(self.0)) };
    }
}

fn item_array(paths: &[PathBuf]) -> PlatformResult<IShellItemArray> {
    let pidls: Vec<Pidl> = paths.iter().filter_map(|p| Pidl::new(p)).collect();
    if pidls.is_empty() {
        return Err(PlatformError::NotFound);
    }
    let raw: Vec<*const ITEMIDLIST> = pidls.iter().map(|p| p.0.cast_const()).collect();
    // SAFETY: every pointer is a live ID list until `pidls` drops after the call; the array
    // keeps its own copies.
    unsafe { SHCreateShellItemArrayFromIDLists(&raw) }
        .map_err(|e| launch_error("SHCreateShellItemArrayFromIDLists", &e))
}

/// Opens an Explorer window on the folder of `path` with it selected ("Mostrar no Explorer").
pub fn reveal_in_explorer(path: &Path) -> PlatformResult<()> {
    let _com = ComApartment::enter();
    let pidl = Pidl::new(path).ok_or(PlatformError::NotFound)?;
    // SAFETY: a live absolute ID list; no child list, so the item itself is selected.
    unsafe { SHOpenFolderAndSelectItems(pidl.0, None, 0) }
        .map_err(|e| launch_error("SHOpenFolderAndSelectItems", &e))
}

impl AppLauncher for WindowsPlatform {
    fn launch(&self, target: &LaunchTarget) -> PlatformResult<()> {
        match target {
            LaunchTarget::Executable { path, args } => shell_execute(path, args),
            LaunchTarget::Shortcut { path } => shell_execute(path, &[]),
            LaunchTarget::AppUserModelId { id } => activate_aumid(id).map(|_| ()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoting_follows_commandlinetoargvw_rules() {
        assert_eq!(quote_arg("plain"), "plain");
        assert_eq!(quote_arg(""), "\"\"");
        assert_eq!(quote_arg("a b"), "\"a b\"");
        assert_eq!(quote_arg("say \"hi\""), "\"say \\\"hi\\\"\"");
        assert_eq!(
            quote_arg("C:\\dir with space\\"),
            "\"C:\\dir with space\\\\\""
        );
        assert_eq!(quote_arg("C:\\no\\space\\"), "C:\\no\\space\\");
        assert_eq!(join_args(&["-a".into(), "x y".into()]), "-a \"x y\"");
    }

    #[test]
    fn launch_errors_are_typed() {
        let err =
            |code: u32| windows::core::Error::from_hresult(windows::core::HRESULT(code as i32));
        assert!(matches!(
            launch_error("x", &err(0x8007_0002)),
            PlatformError::NotFound
        ));
        assert!(matches!(
            launch_error("x", &err(0x8007_04C7)),
            PlatformError::Denied { .. }
        ));
        assert!(
            matches!(launch_error("x", &err(0x8000_4005)), PlatformError::Os { code, .. } if code as u32 == 0x8000_4005)
        );
    }

    /// Files reach the app as quoted arguments: a windowless wscript writes a marker at the
    /// "dropped" path (with spaces).
    #[test]
    #[ignore = "starts a real process"]
    fn integration_open_with_passes_paths() {
        let dir = std::env::temp_dir();
        let pid = std::process::id();
        let script = dir.join(format!("winmcdock-open-{pid}.js"));
        let marker = dir.join(format!("winmcdock open {pid}.txt"));
        let _ = std::fs::remove_file(&marker);
        std::fs::write(
            &script,
            "new ActiveXObject('Scripting.FileSystemObject').CreateTextFile(WScript.Arguments(0)).Close();",
        )
        .unwrap();
        let target = LaunchTarget::Executable {
            path: "C:\\Windows\\System32\\wscript.exe".into(),
            args: vec!["//B".into(), script.display().to_string()],
        };
        open_with(&target, std::slice::from_ref(&marker)).unwrap();
        let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !marker.exists() && std::time::Instant::now() < end {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let _ = std::fs::remove_file(&script);
        assert!(marker.exists(), "dropped path did not reach the app");
        let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while std::fs::remove_file(&marker).is_err() && std::time::Instant::now() < end {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }

    /// Manual: run once with the other ignored tests. Only error paths and a windowless
    /// process: nothing appears on the user's screen.
    #[test]
    #[ignore = "starts real processes"]
    fn integration_launch_paths() {
        let p = WindowsPlatform;
        let missing = p.launch(&LaunchTarget::Executable {
            path: "C:\\definitely\\missing\\winmcdock-test.exe".into(),
            args: vec![],
        });
        assert!(
            matches!(missing, Err(PlatformError::NotFound)),
            "{missing:?}"
        );
        let missing_lnk = p.launch(&LaunchTarget::Shortcut {
            path: "C:\\definitely\\missing\\winmcdock-test.lnk".into(),
        });
        assert!(
            matches!(missing_lnk, Err(PlatformError::NotFound)),
            "{missing_lnk:?}"
        );
        let bad_aumid = activate_aumid("WinMcDock.Test.Missing_0000000000000!App");
        eprintln!("unknown AUMID -> {bad_aumid:?}");
        assert!(matches!(bad_aumid, Err(PlatformError::NotFound)));

        // A GUI-subsystem host (no console flash) that writes a marker and exits. The marker
        // path has spaces (temp dir under the user profile), so this also checks arg quoting.
        let dir = std::env::temp_dir();
        let pid = std::process::id();
        let script = dir.join(format!("winmcdock-launch-{pid}.js"));
        let marker = dir.join(format!("winmcdock launch {pid}.txt"));
        let _ = std::fs::remove_file(&marker);
        std::fs::write(
            &script,
            "new ActiveXObject('Scripting.FileSystemObject').CreateTextFile(WScript.Arguments(0)).Close();",
        )
        .unwrap();
        p.launch(&LaunchTarget::Executable {
            path: "C:\\Windows\\System32\\wscript.exe".into(),
            args: vec![
                "//B".into(),
                script.display().to_string(),
                marker.display().to_string(),
            ],
        })
        .unwrap();
        let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !marker.exists() && std::time::Instant::now() < end {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let _ = std::fs::remove_file(&script);
        assert!(marker.exists(), "launched process did not run");
        // wscript may still hold the file for a moment after creating it.
        let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while std::fs::remove_file(&marker).is_err() && std::time::Instant::now() < end {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(!marker.exists());
    }
}
