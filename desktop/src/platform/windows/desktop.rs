//! `DesktopToggle`: Show Desktop through `IShellDispatch4::ToggleDesktop` (RF-025).
//!
//! Pure toggle: the "desktop shown" state lives in the shell and this API cannot read it, so
//! the app keeps no shown/restored flag of its own (PoC-19).

use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Shell::{IShellDispatch4, Shell};

use super::WindowsPlatform;
use super::window_manager::{ComApartment, os_error};
use crate::platform::{DesktopToggle, PlatformResult};

impl DesktopToggle for WindowsPlatform {
    fn toggle_desktop(&self) -> PlatformResult<()> {
        // `Shell.Application` wants an STA; the guard joins the caller's apartment if it has one.
        let _com = ComApartment::enter();
        // SAFETY: COM activation of the documented `Shell` class on a COM-initialized thread.
        let shell: IShellDispatch4 =
            unsafe { CoCreateInstance(&Shell, None, CLSCTX_INPROC_SERVER) }
                .map_err(|e| os_error("CoCreateInstance(Shell)", &e))?;
        // SAFETY: no arguments; fails (e.g. Explorer not running) with an HRESULT we map.
        unsafe { shell.ToggleDesktop() }.map_err(|e| os_error("IShellDispatch4::ToggleDesktop", &e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Manual only: toggles the user's real desktop. Never run it in automated or batch runs;
    /// it also requires `WINMCDOCK_MANUAL_TOGGLE=1` so `--ignored` alone cannot trigger it.
    /// Run it twice by hand (show, then restore) with two of your own windows open.
    #[test]
    #[ignore = "manual only: toggles the user's real desktop"]
    fn manual_toggle_desktop_once() {
        if std::env::var("WINMCDOCK_MANUAL_TOGGLE").as_deref() != Ok("1") {
            eprintln!("skipped: set WINMCDOCK_MANUAL_TOGGLE=1 to run");
            return;
        }
        WindowsPlatform.toggle_desktop().unwrap();
    }
}
