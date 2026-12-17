//! Optional, reversible hiding of the native taskbar (RF-016, ADR-009, PoC-12).
//!
//! Main path (documented): `SHAppBarMessage(ABM_SETSTATE, ABS_AUTOHIDE)`. It frees the work
//! area on every monitor, but it changes the user's persistent auto-hide preference, and the
//! taskbar still slides in on bottom-edge hover.
//! Optional layer (`hide_windows`, ADR-020 Proposta): `ShowWindow(SW_HIDE)` on the windows of
//! the classes `Shell_TrayWnd` / `Shell_SecondaryTrayWnd`. These class names are Explorer
//! internals, not a contract. They are looked up again on every call and never cached.
//!
//! Restoring: [`TaskbarGuard`] on drop · [`restore_native_taskbar_now`] (panic cleanup,
//! `WM_ENDSESSION`) · [`repair_native_taskbar`] from the state file (next start after a hard
//! crash, `--restore-taskbar`) · [`install_crash_restore`] (unhandled native exception, shows
//! the taskbars without locks). The state file is written *before* anything is hidden.
//!
//! Blocking (it sleeps while Explorer settles): call it from a worker or the platform thread,
//! never from the UI thread.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError, TryLockError};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::System::Diagnostics::Debug::{
    EXCEPTION_POINTERS, LPTOP_LEVEL_EXCEPTION_FILTER, SetUnhandledExceptionFilter,
};
use windows::Win32::UI::Shell::{
    ABM_GETSTATE, ABM_SETSTATE, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, FindWindowW, GetClassNameW, IsWindowVisible, SW_HIDE, SW_SHOWNA, ShowWindow,
};
use windows::core::w;

use crate::core::CapabilityLevel;
use crate::platform::{PlatformError, PlatformResult};

/// After `ABM_SETSTATE`, Explorer shows the secondary taskbars again asynchronously. Measured
/// on build 26300 (PoC-12): hiding 0 ms after the change was undone, hiding 1.5 s after held.
const SETTLE: Duration = Duration::from_millis(1500);
/// Upper bound to wait for Explorer to report the restored state.
const VERIFY_TIMEOUT: Duration = Duration::from_secs(4);

/// What was hidden and how to undo it. One per process.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Active {
    /// `ABM_GETSTATE` before we touched it (bit `ABS_AUTOHIDE`).
    original: u32,
    hid_windows: bool,
    state_file: PathBuf,
}

static ACTIVE: Mutex<Option<Active>> = Mutex::new(None);

/// `Active::original` while something is hidden, else `NOT_HIDDEN`: the crash filter reads it
/// without the lock.
static CRASH_ORIGINAL: AtomicU32 = AtomicU32::new(NOT_HIDDEN);
const NOT_HIDDEN: u32 = u32::MAX;
/// Set by the crash filter: threads still alive while Windows reports the crash must not
/// hide the taskbar it just showed.
static CRASHED: AtomicBool = AtomicBool::new(false);

/// Hidden-icons flyouts that need the taskbar up until they take the focus (`FlyoutHold`).
static FLYOUT_HOLDS: AtomicUsize = AtomicUsize::new(0);

/// While alive, nothing here hides the taskbar: Win+B and its flyout need it shown. Drop it
/// once the flyout has the focus or the attempt ended, then call [`flyout_done`].
#[derive(Debug)]
pub struct FlyoutHold(());

impl FlyoutHold {
    pub fn start() -> Self {
        FLYOUT_HOLDS.fetch_add(1, Ordering::SeqCst);
        FlyoutHold(())
    }
}

impl Drop for FlyoutHold {
    fn drop(&mut self) {
        FLYOUT_HOLDS.fetch_sub(1, Ordering::SeqCst);
    }
}

/// A flyout attempt ended (its hold already dropped). While the "barra principal" mode
/// hides the taskbar, every taskbar is hidden again, also one shown before the attempt;
/// otherwise only `revealed`, the one it showed. Nothing while a newer flyout holds it.
pub fn flyout_done(revealed: Option<HWND>) {
    if FLYOUT_HOLDS.load(Ordering::SeqCst) > 0 || CRASHED.load(Ordering::SeqCst) {
        return;
    }
    if hiding_windows() {
        hide_trays();
    } else if let Some(bar) = revealed {
        // SAFETY: the taskbar window the flyout showed; a stale handle only makes it fail.
        let _ = unsafe { ShowWindow(bar, SW_HIDE) };
    }
}

/// `EVENT_OBJECT_SHOW` from the platform thread's WinEvent hook: Explorer re-showed one of
/// its taskbars (focus handed back to it, a flyout dismissed, an AppBar change) while we
/// hide them. Hidden again at once, instead of waiting for the next AppBar notification.
pub fn on_window_shown(hwnd: HWND) {
    if !hiding_windows() {
        return;
    }
    let mut buf = [0u16; 32];
    // SAFETY: read-only query; the buffer is valid for its whole length.
    let len = unsafe { GetClassNameW(hwnd, &mut buf) };
    let class = String::from_utf16_lossy(&buf[..len.max(0) as usize]);
    if is_tray_class(&class) {
        tracing::debug!(class, "taskbar re-shown by Explorer; hidden again");
        // SAFETY: a taskbar window just reported shown; a stale handle only makes it fail.
        let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
    }
}

fn is_tray_class(class: &str) -> bool {
    matches!(class, "Shell_TrayWnd" | "Shell_SecondaryTrayWnd")
}

/// Window layer active and no flyout holding the taskbar. `try_lock`: never waits.
fn hiding_windows() -> bool {
    let hid = match ACTIVE.try_lock() {
        Ok(slot) => slot.as_ref().is_some_and(|a| a.hid_windows),
        Err(_) => false,
    };
    may_hide(
        hid,
        FLYOUT_HOLDS.load(Ordering::SeqCst),
        CRASHED.load(Ordering::SeqCst),
    )
}

fn may_hide(hid_windows: bool, flyout_holds: usize, crashed: bool) -> bool {
    hid_windows && flyout_holds == 0 && !crashed
}

/// Restores the native taskbar when dropped. Keep it alive while the taskbar should stay hidden.
#[derive(Debug)]
#[must_use = "dropping the guard shows the taskbar again"]
pub struct TaskbarGuard(());

impl TaskbarGuard {
    /// Hides again after `TaskbarCreated` (Explorer restarted with a fresh, visible taskbar),
    /// a display change, or an AppBar change (`ABN_POSCHANGED`: Explorer re-shows the
    /// secondary taskbars, PoC-12). Blocking (settle wait).
    pub fn reapply(&self) -> PlatformResult<()> {
        if CRASHED.load(Ordering::SeqCst) {
            return Ok(());
        }
        let Some(active) = lock_active().clone() else {
            return Ok(());
        };
        apply(active.original, active.hid_windows)
    }
}

impl Drop for TaskbarGuard {
    fn drop(&mut self) {
        restore_native_taskbar_now();
    }
}

/// Can the native taskbar be hidden here? `hide_windows` = the window layer is enabled.
pub fn taskbar_hide_capability(hide_windows: bool) -> CapabilityLevel {
    if primary_tray().is_none() {
        CapabilityLevel::Unavailable("no Explorer taskbar (other shell or Explorer not running)")
    } else if hide_windows {
        CapabilityLevel::Supported
    } else {
        CapabilityLevel::Degraded("auto-hide only: the taskbar slides in on bottom-edge hover")
    }
}

/// Hides the native taskbar until the guard drops. Writes `state_file` (original state)
/// first; an existing file (left by a crash) is kept, because it holds the true original.
pub fn hide_native_taskbar(state_file: &Path, hide_windows: bool) -> PlatformResult<TaskbarGuard> {
    if primary_tray().is_none() {
        return Err(PlatformError::Unavailable {
            feature: "hide native taskbar",
        });
    }
    let mut slot = lock_active();
    if slot.is_some() {
        return Err(PlatformError::Denied {
            operation: "hide native taskbar twice",
        });
    }
    let original = match read_state_file(state_file) {
        Some(recorded) => {
            tracing::warn!("taskbar state file left by an earlier run; keeping its original");
            recorded.original
        }
        None => {
            let original = appbar_state();
            write_state_file(state_file, original, hide_windows)?;
            original
        }
    };
    *slot = Some(Active {
        original,
        hid_windows: hide_windows,
        state_file: state_file.to_path_buf(),
    });
    CRASH_ORIGINAL.store(original, Ordering::SeqCst);
    drop(slot);
    if let Err(e) = apply(original, hide_windows) {
        restore_native_taskbar_now();
        return Err(e);
    }
    tracing::info!(original, hide_windows, "native taskbar hidden");
    Ok(TaskbarGuard(()))
}

/// Shows the taskbar again and restores the original auto-hide state, then deletes the state
/// file. Idempotent, no-op when nothing is hidden, never panics, never blocks on a lock:
/// safe for `diagnostics::register_crash_cleanup` and `WM_ENDSESSION`.
pub fn restore_native_taskbar_now() {
    let taken = match ACTIVE.try_lock() {
        Ok(mut slot) => slot.take(),
        Err(TryLockError::Poisoned(p)) => p.into_inner().take(),
        Err(TryLockError::WouldBlock) => {
            // Only hide/reapply hold the lock, briefly; the state file still allows repair.
            tracing::error!("taskbar restore skipped: state is locked; repair runs next start");
            return;
        }
    };
    let Some(active) = taken else { return };
    CRASH_ORIGINAL.store(NOT_HIDDEN, Ordering::SeqCst);
    match restore(active.original) {
        Ok(()) => {
            remove_state_file(&active.state_file);
            tracing::info!("native taskbar restored");
        }
        Err(e) => tracing::error!(error = %e, "native taskbar restore not verified"),
    }
}

/// Installs, once, the process-wide unhandled-exception filter that shows the taskbar again
/// when a native crash (access violation) kills the process, which the panic hook never sees.
/// The state file stays, so the next start still repairs whatever this could not.
pub fn install_crash_restore() {
    static PREVIOUS: OnceLock<LPTOP_LEVEL_EXCEPTION_FILTER> = OnceLock::new();
    PREVIOUS.get_or_init(|| {
        // SAFETY: documented call; `crash_filter` is a plain function valid for the process.
        unsafe { SetUnhandledExceptionFilter(Some(crash_filter)) }
    });

    unsafe extern "system" fn crash_filter(info: *const EXCEPTION_POINTERS) -> i32 {
        restore_in_crash();
        super::appbar::remove_appbar_in_crash();
        match PREVIOUS.get().copied().flatten() {
            // SAFETY: the filter installed before ours, called as Windows would have.
            Some(previous) => unsafe { previous(info) },
            None => 0, // EXCEPTION_CONTINUE_SEARCH: Windows still reports the crash.
        }
    }
}

/// Crash-context restore: atomics and window/AppBar messages only. No lock, no allocation, no
/// logging, no wait (the crashed thread may hold any of them); no verification either.
fn restore_in_crash() {
    CRASHED.store(true, Ordering::SeqCst);
    let original = CRASH_ORIGINAL.swap(NOT_HIDDEN, Ordering::SeqCst);
    if original == NOT_HIDDEN {
        return;
    }
    let mut after: Option<HWND> = None;
    // SAFETY: lookups by constant class name and show requests on the shell's taskbars; a
    // stale handle only makes a call fail. `data` is a valid APPBARDATA on this stack.
    unsafe {
        if let Some(bar) = primary_tray() {
            let _ = ShowWindow(bar, SW_SHOWNA);
        }
        for _ in 0..16 {
            match FindWindowExW(None, after, w!("Shell_SecondaryTrayWnd"), None) {
                Ok(h) if !h.is_invalid() => {
                    let _ = ShowWindow(h, SW_SHOWNA);
                    after = Some(h);
                }
                _ => break,
            }
        }
        let mut data = appbar_data(original);
        SHAppBarMessage(ABM_SETSTATE, &mut data);
    }
}

/// Undoes a hide left by a run that could not restore (hard kill, power loss). Call at
/// start-up before anything else, and from `--restore-taskbar`. `Ok(false)`: nothing to do.
pub fn repair_native_taskbar(state_file: &Path) -> PlatformResult<bool> {
    if !state_file.exists() {
        return Ok(false);
    }
    let original = read_state_file(state_file).map_or_else(
        || {
            // Unknown original: a visible taskbar is the safe default.
            tracing::warn!("unreadable taskbar state file; restoring auto-hide off");
            0
        },
        |s| s.original,
    );
    restore(original)?;
    remove_state_file(state_file);
    tracing::info!(original, "native taskbar repaired from state file");
    Ok(true)
}

fn lock_active() -> std::sync::MutexGuard<'static, Option<Active>> {
    ACTIVE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn apply(original: u32, hide_windows: bool) -> PlatformResult<()> {
    let target = original | ABS_AUTOHIDE;
    if appbar_state() != target {
        set_appbar_state(target)?;
    }
    if hide_windows {
        // Hide, let Explorer finish re-showing (auto-hide or AppBar change), hide again.
        hide_trays();
        std::thread::sleep(SETTLE);
        hide_trays();
    }
    Ok(())
}

fn hide_trays() {
    // The flyout's own exit calls `flyout_done`, so nothing is left shown.
    if FLYOUT_HOLDS.load(Ordering::SeqCst) > 0 || CRASHED.load(Ordering::SeqCst) {
        return;
    }
    for hwnd in trays() {
        if is_visible(hwnd) {
            // SAFETY: `hwnd` came from FindWindow*; a stale handle only makes the call fail.
            let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
        }
    }
}

/// Shows the taskbars and sets the original auto-hide state, then waits until Explorer
/// reports both. Showing an already visible taskbar is skipped.
fn restore(original: u32) -> PlatformResult<()> {
    show_trays();
    if appbar_state() != original {
        set_appbar_state(original)?;
    }
    let start = Instant::now();
    loop {
        // Explorer may re-create the windows while settling: look them up and show them again.
        show_trays();
        if appbar_state() == original && trays().iter().all(|&h| is_visible(h)) {
            return Ok(());
        }
        if start.elapsed() > VERIFY_TIMEOUT {
            return Err(PlatformError::Denied {
                operation: "restore native taskbar",
            });
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn show_trays() {
    for hwnd in trays() {
        if !is_visible(hwnd) {
            // SAFETY: handle from FindWindow*; SW_SHOWNA never takes the foreground.
            let _ = unsafe { ShowWindow(hwnd, SW_SHOWNA) };
        }
    }
}

fn is_visible(hwnd: HWND) -> bool {
    // SAFETY: read-only query; a stale handle returns false.
    unsafe { IsWindowVisible(hwnd) }.as_bool()
}

fn primary_tray() -> Option<HWND> {
    // SAFETY: constant class name, no window name.
    unsafe { FindWindowW(w!("Shell_TrayWnd"), None) }
        .ok()
        .filter(|h| !h.is_invalid())
}

/// Primary taskbar plus one per secondary monitor (when "show on all displays" is on).
fn trays() -> Vec<HWND> {
    let mut found: Vec<HWND> = primary_tray().into_iter().collect();
    let mut after: Option<HWND> = None;
    // Bounded: a monitor count far above any real setup.
    for _ in 0..16 {
        // SAFETY: top-level search (no parent) after the previous match; constant class name.
        match unsafe { FindWindowExW(None, after, w!("Shell_SecondaryTrayWnd"), None) } {
            Ok(h) if !h.is_invalid() => {
                found.push(h);
                after = Some(h);
            }
            _ => break,
        }
    }
    found
}

/// The documentation asks for `hWnd`; the taskbar's own window is what it describes.
fn appbar_data(state: u32) -> APPBARDATA {
    APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: primary_tray().unwrap_or_default(),
        lParam: LPARAM(state as isize),
        ..Default::default()
    }
}

fn appbar_state() -> u32 {
    let mut data = appbar_data(0);
    // SAFETY: `data` is a valid, initialized APPBARDATA with cbSize set.
    let state = unsafe { SHAppBarMessage(ABM_GETSTATE, &mut data) };
    // Only the auto-hide bit is ours; always-on-top is fixed on Windows 11.
    (state as u32) & ABS_AUTOHIDE
}

fn set_appbar_state(state: u32) -> PlatformResult<()> {
    let mut data = appbar_data(state);
    // SAFETY: as above; ABM_SETSTATE always returns TRUE, so success is verified by reading back.
    unsafe { SHAppBarMessage(ABM_SETSTATE, &mut data) };
    if appbar_state() == state {
        Ok(())
    } else {
        Err(PlatformError::Denied {
            operation: "set taskbar auto-hide",
        })
    }
}

// ---- state file: `<original> <hid_windows>` on one line, e.g. `0 1` ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Recorded {
    original: u32,
    hid_windows: bool,
}

fn format_state(original: u32, hid_windows: bool) -> String {
    format!("{original} {}\n", u8::from(hid_windows))
}

fn parse_state(text: &str) -> Option<Recorded> {
    let mut parts = text.split_whitespace();
    let original = parts.next()?.parse::<u32>().ok()?;
    let hid_windows = match parts.next()? {
        "0" => false,
        "1" => true,
        _ => return None,
    };
    (original & !ABS_AUTOHIDE == 0 && parts.next().is_none()).then_some(Recorded {
        original,
        hid_windows,
    })
}

fn read_state_file(path: &Path) -> Option<Recorded> {
    let text = std::fs::read_to_string(path).ok()?;
    parse_state(&text)
}

fn write_state_file(path: &Path, original: u32, hid_windows: bool) -> PlatformResult<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, format_state(original, hid_windows))?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

fn remove_state_file(path: &Path) {
    match std::fs::remove_file(path) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => tracing::error!(error = %e, "could not delete taskbar state file"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "winmcdock-taskbar-{name}-{}.state",
            std::process::id()
        ))
    }

    #[test]
    fn state_round_trip_and_rejects_garbage() {
        for (orig, hid) in [(0, false), (0, true), (ABS_AUTOHIDE, true)] {
            assert_eq!(
                parse_state(&format_state(orig, hid)),
                Some(Recorded {
                    original: orig,
                    hid_windows: hid
                })
            );
        }
        for bad in ["", "x 1", "0", "0 2", "4 1", "0 1 9"] {
            assert_eq!(parse_state(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn state_file_write_read_remove() {
        let p = temp_file("io");
        write_state_file(&p, ABS_AUTOHIDE, true).unwrap();
        assert_eq!(
            read_state_file(&p),
            Some(Recorded {
                original: ABS_AUTOHIDE,
                hid_windows: true
            })
        );
        remove_state_file(&p);
        remove_state_file(&p); // idempotent
        assert!(!p.exists());
    }

    #[test]
    fn repair_without_state_file_touches_nothing() {
        assert!(!repair_native_taskbar(&temp_file("absent")).unwrap());
    }

    #[test]
    fn rehides_only_while_hiding_and_no_flyout_holds() {
        assert!(may_hide(true, 0, false));
        assert!(
            !may_hide(false, 0, false),
            "nothing hidden by us: never hide"
        );
        assert!(
            !may_hide(true, 1, false),
            "a flyout needs the taskbar shown"
        );
        assert!(
            !may_hide(true, 0, true),
            "after a crash the restored taskbar stays shown"
        );
        assert!(is_tray_class("Shell_TrayWnd") && is_tray_class("Shell_SecondaryTrayWnd"));
        assert!(!is_tray_class("TopLevelWindowForOverflowXamlIsland"));
    }

    #[test]
    fn restore_now_without_hide_is_a_noop() {
        restore_native_taskbar_now();
        restore_native_taskbar_now();
    }

    // ---- real taskbar (PoC-12). Run only the prebuilt test exe by hand, never in the gates:
    // `<test exe> --ignored --exact platform::windows::taskbar::tests::integration_kill_then_repair`

    fn verified_visible() -> bool {
        appbar_state() == 0 && trays().iter().all(|&h| is_visible(h))
    }

    /// Child half: hides with the real module and waits to be killed (never restores itself
    /// in time on purpose). Runs only when the parent sets the env var.
    #[test]
    #[ignore = "hides the real taskbar; spawned by integration_kill_then_repair"]
    fn child_hide_and_wait() {
        let Ok(path) = std::env::var("WINMCDOCK_TASKBAR_CHILD") else {
            return;
        };
        let guard = hide_native_taskbar(Path::new(&path), true).unwrap();
        eprintln!(
            "child: state={} visible={:?}",
            appbar_state(),
            trays().iter().map(|&h| is_visible(h)).collect::<Vec<_>>()
        );
        std::thread::sleep(Duration::from_secs(8));
        drop(guard); // only reached if the parent failed to kill us
    }

    /// One hide/kill/repair cycle, < 10 s: hard kill must leave the taskbar hidden (proving
    /// the need for the state file), then `repair_native_taskbar` must restore it.
    #[test]
    #[ignore = "hides the real taskbar for ~4 s"]
    fn integration_kill_then_repair() {
        assert!(
            verified_visible(),
            "baseline must be visible with auto-hide off"
        );
        let path = temp_file("kill");
        let _ = std::fs::remove_file(&path);
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "platform::windows::taskbar::tests::child_hide_and_wait",
            ])
            .env("WINMCDOCK_TASKBAR_CHILD", &path)
            .spawn()
            .unwrap();
        let start = Instant::now();
        while !(appbar_state() == ABS_AUTOHIDE && trays().iter().all(|&h| !is_visible(h))) {
            assert!(start.elapsed() < Duration::from_secs(5), "child never hid");
            std::thread::sleep(Duration::from_millis(100));
        }
        eprintln!("hidden after {:?}", start.elapsed());
        child.kill().unwrap(); // TerminateProcess: no Drop, no panic hook
        let _ = child.wait();
        std::thread::sleep(Duration::from_millis(500));
        let still_hidden =
            appbar_state() == ABS_AUTOHIDE && trays().iter().all(|&h| !is_visible(h));
        eprintln!("0.5 s after kill: still hidden = {still_hidden}");
        assert!(
            read_state_file(&path).is_some(),
            "state file must survive the kill"
        );
        let t = Instant::now();
        let repaired = repair_native_taskbar(&path);
        eprintln!("repair: {repaired:?} in {:?}", t.elapsed());
        assert!(verified_visible(), "taskbar NOT restored");
        assert!(!path.exists());
        assert!(still_hidden, "expected the kill to leave it hidden");
    }
}
