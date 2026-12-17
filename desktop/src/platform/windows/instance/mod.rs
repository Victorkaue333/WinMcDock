//! Single instance: named mutex plus activation of the running instance.

use tracing::{debug, warn};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, LPARAM, WPARAM,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, FindWindowW, GetWindowThreadProcessId, PostMessageW,
    RegisterWindowMessageW,
};
use windows::core::{HSTRING, PCWSTR};

use super::events::{ACTIVATE_MESSAGE, WINDOW_CLASS};
use super::window_manager::os_error;
use crate::platform::PlatformResult;

/// Holds the session-wide instance mutex; released on drop.
#[derive(Debug)]
pub struct InstanceGuard(HANDLE);

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        // SAFETY: the handle came from CreateMutexW and is closed exactly once.
        if let Err(e) = unsafe { CloseHandle(self.0) } {
            warn!(error = %e, "instance mutex handle not closed");
        }
    }
}

/// `Some(guard)` for the first instance in this session (`Local\<name>`). A later instance
/// gets `None` after asking the running one, through its platform window, to open the
/// Control Center.
pub fn acquire_single_instance(name: &str) -> PlatformResult<Option<InstanceGuard>> {
    let full = HSTRING::from(format!("Local\\{name}"));
    // SAFETY: creates or opens a named mutex; the handle is owned by the guard or closed below.
    let handle =
        unsafe { CreateMutexW(None, false, &full) }.map_err(|e| os_error("CreateMutexW", &e))?;
    // SAFETY: reads the last error set by CreateMutexW on this thread.
    if unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
        return Ok(Some(InstanceGuard(handle)));
    }
    // SAFETY: we own this handle and only needed it to learn that the mutex existed.
    let _ = unsafe { CloseHandle(handle) };
    signal_running_instance();
    Ok(None)
}

fn signal_running_instance() {
    // SAFETY: lookups and a parameterless registered message; the target window may vanish
    // in between, which only makes the post fail.
    unsafe {
        let Ok(hwnd) = FindWindowW(WINDOW_CLASS, PCWSTR::null()) else {
            debug!("running instance has no platform window yet");
            return;
        };
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&raw mut pid));
        // We were just started by the user, so we may hand our foreground right to the dock.
        let _ = AllowSetForegroundWindow(pid);
        let msg = RegisterWindowMessageW(ACTIVATE_MESSAGE);
        if let Err(e) = PostMessageW(Some(hwnd), msg, WPARAM(0), LPARAM(0)) {
            warn!(error = %e, "running instance not signalled");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::Command;
    use crate::platform::windows::events::spawn_with;
    use crate::platform::windows::tray::TrayAction;
    use std::sync::mpsc;
    use std::time::Duration;

    fn unique_name() -> String {
        format!("WinMcDock.Test.{}", std::process::id())
    }

    #[test]
    fn second_acquire_is_refused_and_first_drop_frees_the_name() {
        let name = format!("{}.unit", unique_name());
        let first = acquire_single_instance(&name).unwrap();
        assert!(first.is_some());
        assert!(acquire_single_instance(&name).unwrap().is_none());
        drop(first);
        assert!(acquire_single_instance(&name).unwrap().is_some());
    }

    /// Manual: run once with the other ignored tests. Creates only a hidden window.
    #[test]
    #[ignore = "creates a platform window"]
    fn integration_second_instance_signals_first() {
        let (tx, rx) = mpsc::channel();
        let thread = spawn_with(
            0,
            Box::new(|_| {}),
            Box::new(move |a| {
                let _ = tx.send(a);
            }),
        )
        .unwrap();
        let name = format!("{}.signal", unique_name());
        let _first = acquire_single_instance(&name).unwrap().unwrap();
        assert!(acquire_single_instance(&name).unwrap().is_none());
        let action = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(
            action,
            TrayAction::Command(Command::OpenControlCenter { control: None })
        );
        thread.shutdown().unwrap();
    }
}
