//! "Forçar saída" of a Dock app: `TerminateProcess` on the processes that own its windows,
//! same user, no admin. Refused for our own process, the system's critical processes and the
//! shell's hosts, whose loss would take the desktop or other apps down with them.

use std::collections::BTreeSet;

use windows::Win32::Foundation::{CloseHandle, HANDLE, POINT};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, IsProcessCritical, OpenProcess, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, QueryFullProcessImageNameW,
    TerminateProcess,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetWindowThreadProcessId};
use windows::core::{BOOL, PWSTR};

use super::window_manager::hwnd_of;
use crate::core::WindowId;
use crate::platform::{PlatformError, PlatformResult};

/// Processes the shell, the session or other apps depend on (file names, any case).
const PROTECTED: &[&str] = &[
    "explorer.exe",
    "dwm.exe",
    "csrss.exe",
    "winlogon.exe",
    "wininit.exe",
    "lsass.exe",
    "services.exe",
    "smss.exe",
    "svchost.exe",
    "sihost.exe",
    "fontdrvhost.exe",
    "ctfmon.exe",
    "taskhostw.exe",
    "applicationframehost.exe",
    "shellexperiencehost.exe",
    "startmenuexperiencehost.exe",
    "searchhost.exe",
    "textinputhost.exe",
    "lockapp.exe",
    "logonui.exe",
    "runtimebroker.exe",
];

/// Shift is down right now (physical state: the Dock never has keyboard focus).
pub fn shift_held() -> bool {
    // SAFETY: plain query, no pointers.
    unsafe { GetAsyncKeyState(i32::from(VK_SHIFT.0)) < 0 }
}

/// Pointer position in screen px; (0, 0) when it cannot be read.
pub fn cursor_pos() -> (i32, i32) {
    let mut p = POINT::default();
    // SAFETY: writes into a local POINT.
    if let Err(e) = unsafe { GetCursorPos(&mut p) } {
        tracing::debug!(error = %e, "GetCursorPos failed");
    }
    (p.x, p.y)
}

/// Pure guard: never our own process, the idle/System pseudo-processes or a protected name.
fn may_force_quit(pid: u32, own_pid: u32, exe_path: &str) -> bool {
    let name = exe_path.rsplit(['\\', '/']).next().unwrap_or(exe_path);
    pid > 4 && pid != own_pid && !PROTECTED.iter().any(|p| p.eq_ignore_ascii_case(name))
}

/// Terminates the processes owning `windows`. Returns how many were ended; errors when none
/// could be (all refused or protected).
pub fn force_quit(windows: &[WindowId]) -> PlatformResult<usize> {
    let pids: BTreeSet<u32> = windows
        .iter()
        .filter_map(|&w| {
            let mut pid = 0u32;
            // SAFETY: writes the owner pid of a window handle; a stale handle yields 0.
            unsafe { GetWindowThreadProcessId(hwnd_of(w), Some(&mut pid)) };
            (pid != 0).then_some(pid)
        })
        .collect();
    // SAFETY: plain query.
    let own = unsafe { GetCurrentProcessId() };
    let mut ended = 0;
    let mut last_err = PlatformError::NotFound;
    for pid in pids {
        match terminate(pid, own) {
            Ok(()) => ended += 1,
            Err(e) => last_err = e,
        }
    }
    if ended == 0 { Err(last_err) } else { Ok(ended) }
}

fn terminate(pid: u32, own: u32) -> PlatformResult<()> {
    let denied = || PlatformError::Denied {
        operation: "force quit",
    };
    // SAFETY: opens a handle closed by `Handle`'s drop; fails for other users and elevated
    // processes (no admin rights).
    let h = Handle(
        unsafe {
            OpenProcess(
                PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION,
                false,
                pid,
            )
        }
        .map_err(|_| denied())?,
    );
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    // SAFETY: the buffer outlives the call and its length is passed in.
    unsafe {
        QueryFullProcessImageNameW(h.0, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len)
    }
    .map_err(|_| denied())?;
    let exe = String::from_utf16_lossy(&buf[..len as usize]);
    let mut critical = BOOL(0);
    // SAFETY: valid process handle with query rights; writes a local BOOL.
    let critical = unsafe { IsProcessCritical(h.0, &mut critical) }.is_err() || critical.as_bool();
    if critical || !may_force_quit(pid, own, &exe) {
        tracing::warn!(pid, "force quit refused: protected process");
        return Err(denied());
    }
    // SAFETY: valid handle with terminate rights to a same-user, non-protected process.
    unsafe { TerminateProcess(h.0, 1) }
        .map_err(|e| super::window_manager::os_error("TerminateProcess", &e))
}

struct Handle(HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: closes a handle this module opened.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_refuses_self_system_and_shell_hosts() {
        assert!(may_force_quit(4242, 1000, r"C:\Apps\notepad.exe"));
        assert!(
            !may_force_quit(1000, 1000, r"C:\Apps\windock.exe"),
            "own process"
        );
        assert!(!may_force_quit(4, 1000, "System"));
        assert!(!may_force_quit(0, 1000, ""));
        assert!(!may_force_quit(77, 1000, r"C:\Windows\explorer.exe"));
        assert!(!may_force_quit(
            77,
            1000,
            r"C:\Windows\System32\ApplicationFrameHost.exe"
        ));
        assert!(!may_force_quit(77, 1000, r"C:\WINDOWS\system32\DWM.EXE"));
    }

    /// Ends a windowless child this test starts; refuses our own process.
    #[test]
    #[ignore = "starts and kills a child process; run with --ignored"]
    fn real_terminate_child_and_refuse_self() {
        let mut child = std::process::Command::new("ping")
            .args(["-n", "30", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        // SAFETY: plain query.
        let own = unsafe { GetCurrentProcessId() };
        assert!(terminate(own, own).is_err(), "own process refused");
        terminate(child.id(), own).unwrap();
        let status = child.wait().unwrap();
        assert_eq!(status.code(), Some(1), "ended by TerminateProcess(1)");
    }
}
