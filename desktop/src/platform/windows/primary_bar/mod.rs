//! Host of the "barra principal" mode (ADR-020): one thread with a hidden window that owns
//! the [`TaskbarGuard`] and the [`AppBar`]. The blocking calls (settle waits) run here, never
//! on the UI thread. The window receives the AppBar notifications and `WM_ENDSESSION`.
//!
//! The reserved strip is separate from the Dock's own window, so the Dock's window
//! procedure is not involved.

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, KillTimer, MSG,
    PostMessageW, PostQuitMessage, RegisterClassW, SetTimer, WM_APP, WM_CLOSE, WM_ENDSESSION,
    WM_TIMER, WNDCLASSW, WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::w;

use super::appbar::{self, AppBar, AppBarNotice};
use super::taskbar::{self, TaskbarGuard};
use crate::platform::{PhysicalRect, PlatformError, PlatformResult};

const WM_SET_HEIGHT: u32 = WM_APP + 1;
const WM_EXPLORER_RESTARTED: u32 = WM_APP + 2;
const WM_SET_EXTRAS: u32 = WM_APP + 3;
/// Coalesces the burst of `ABN_POSCHANGED` that follows any bar change into one re-hide.
const SETTLE_TIMER: usize = 1;
const SETTLE_TIMER_MS: u32 = 300;

/// Strips to reserve on monitors other than the primary (one per Dock copy): the monitor's
/// bounds and the strip height in that monitor's physical pixels.
pub type ExtraStrips = Vec<(PhysicalRect, u32)>;

/// Reported on the host thread; hop to the UI thread before touching UI state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrimaryBarEvent {
    /// The taskbar is hidden and this strip is reserved: anchor the Dock to it.
    Reserved(PhysicalRect),
    /// Strips reserved on the other monitors (the Dock copies anchor to them).
    Extras(Vec<PhysicalRect>),
    /// Could not hide or reserve; everything was restored. The Dock goes back to `rcWork`.
    Failed,
    /// `ABN_FULLSCREENAPP` on one of the strips: a full-screen app opened or closed.
    FullScreen,
}

/// Running "barra principal" mode. Dropping it restores and waits (exit path); use
/// [`PrimaryBar::stop`] to restore without waiting (live toggle).
#[derive(Debug)]
pub struct PrimaryBar {
    hwnd: isize,
    thread: Option<JoinHandle<()>>,
    extras: Arc<Mutex<ExtraStrips>>,
}

impl PrimaryBar {
    /// Starts the host. `wait_for` (a previous host still restoring) is joined on the new
    /// thread first, so the UI thread never waits.
    pub fn start(
        state_file: PathBuf,
        height_px: u32,
        extras: ExtraStrips,
        wait_for: Option<JoinHandle<()>>,
        on_event: impl Fn(PrimaryBarEvent) + Send + 'static,
    ) -> PlatformResult<PrimaryBar> {
        let extras = Arc::new(Mutex::new(extras));
        let host_extras = extras.clone();
        let (ready_tx, ready_rx) = mpsc::channel::<PlatformResult<isize>>();
        let thread = std::thread::Builder::new()
            .name("primary-bar".into())
            .spawn(move || {
                if let Some(previous) = wait_for
                    && previous.join().is_err()
                {
                    tracing::error!("previous primary-bar host panicked");
                }
                run(
                    state_file,
                    height_px,
                    host_extras,
                    Box::new(on_event),
                    &ready_tx,
                );
            })?;
        match ready_rx.recv() {
            Ok(Ok(hwnd)) => Ok(PrimaryBar {
                hwnd,
                thread: Some(thread),
                extras,
            }),
            Ok(Err(e)) => {
                let _ = thread.join();
                Err(e)
            }
            Err(_) => {
                let _ = thread.join();
                Err(PlatformError::Unavailable {
                    feature: "primary bar host",
                })
            }
        }
    }

    /// New strip height (icon size, margin or DPI changed). 0 releases the strip but keeps
    /// the taskbar hidden (Dock auto-hide, RF-013); a height again re-reserves it.
    pub fn set_height(&self, height_px: u32) {
        self.post(WM_SET_HEIGHT, WPARAM(height_px as usize));
    }

    /// Strips on the other monitors (Dock copies came or went, or a DPI changed).
    pub fn set_extras(&self, extras: ExtraStrips) {
        match self.extras.lock() {
            Ok(mut e) => *e = extras,
            Err(_) => {
                tracing::error!("primary-bar extras lock poisoned");
                return;
            }
        }
        self.post(WM_SET_EXTRAS, WPARAM(0));
    }

    /// `TaskbarCreated`: the new Explorer forgot the AppBar and shows its taskbar again.
    pub fn explorer_restarted(&self) {
        self.post(WM_EXPLORER_RESTARTED, WPARAM(0));
    }

    /// Restores in the background. Join the handle before exiting, or pass it to the next
    /// [`PrimaryBar::start`].
    pub fn stop(mut self) -> Option<JoinHandle<()>> {
        self.post(WM_CLOSE, WPARAM(0));
        self.thread.take()
    }

    fn post(&self, msg: u32, wparam: WPARAM) {
        // SAFETY: posting to a window of our host thread; a destroyed window fails cleanly.
        if let Err(e) =
            unsafe { PostMessageW(Some(HWND(self.hwnd as *mut _)), msg, wparam, LPARAM(0)) }
        {
            tracing::warn!(error = %e, msg, "primary-bar host unreachable");
        }
    }
}

impl Drop for PrimaryBar {
    fn drop(&mut self) {
        if let Some(thread) = self.thread.take() {
            self.post(WM_CLOSE, WPARAM(0));
            if thread.join().is_err() {
                tracing::error!("primary-bar host panicked");
            }
        }
    }
}

struct Host {
    state_file: PathBuf,
    height_px: u32,
    on_event: Box<dyn Fn(PrimaryBarEvent)>,
    guard: Option<TaskbarGuard>,
    bar: Option<AppBar>,
    wanted_extras: Arc<Mutex<ExtraStrips>>,
    /// One hidden window per other monitor, each owning that monitor's AppBar.
    extras: Vec<Extra>,
}

struct Extra {
    hwnd: HWND,
    monitor: PhysicalRect,
    bar: Option<AppBar>,
}

impl Drop for Extra {
    fn drop(&mut self) {
        drop(self.bar.take());
        // SAFETY: our own hidden window, destroyed on the thread that created it.
        if let Err(e) = unsafe { DestroyWindow(self.hwnd) } {
            tracing::warn!(error = %e, "extra AppBar window not destroyed");
        }
    }
}

thread_local! {
    static HOST: RefCell<Option<Host>> = const { RefCell::new(None) };
}

fn run(
    state_file: PathBuf,
    height_px: u32,
    wanted_extras: Arc<Mutex<ExtraStrips>>,
    on_event: Box<dyn Fn(PrimaryBarEvent)>,
    ready: &mpsc::Sender<PlatformResult<isize>>,
) {
    let hwnd = match create_window() {
        Ok(h) => h,
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };
    HOST.with_borrow_mut(|h| {
        *h = Some(Host {
            state_file,
            height_px,
            on_event,
            guard: None,
            bar: None,
            wanted_extras,
            extras: Vec::new(),
        });
    });
    let _ = ready.send(Ok(hwnd.0 as isize));
    with_host(hwnd, |host, hwnd| host.activate(hwnd));

    let mut msg = MSG::default();
    // SAFETY: standard loop of this thread; `msg` outlives each call.
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.as_bool() {
        // SAFETY: `msg` was filled by GetMessageW.
        unsafe { DispatchMessageW(&msg) };
    }
    // Teardown already ran on WM_CLOSE; this covers a loop that ended another way.
    HOST.with_borrow_mut(|h| drop(h.take()));
}

impl Host {
    fn activate(&mut self, hwnd: HWND) {
        let result = taskbar::hide_native_taskbar(&self.state_file, true).and_then(|guard| {
            self.guard = Some(guard);
            self.reserve(hwnd)
        });
        match result {
            Ok(()) => self.rehide(),
            Err(e) => {
                tracing::error!(error = %e, "primary bar not activated; restored");
                self.bar = None;
                self.guard = None;
                (self.on_event)(PrimaryBarEvent::Failed);
            }
        }
    }

    /// Registers the strip unless the height is 0 (auto-hide: nothing reserved).
    fn reserve(&mut self, hwnd: HWND) -> PlatformResult<()> {
        if self.height_px == 0 {
            return Ok(());
        }
        let bar = AppBar::register(hwnd, self.height_px)?;
        let rect = bar.rect();
        self.bar = Some(bar);
        (self.on_event)(PrimaryBarEvent::Reserved(rect));
        self.sync_extras();
        Ok(())
    }

    fn rehide(&self) {
        if let Some(guard) = &self.guard
            && let Err(e) = guard.reapply()
        {
            tracing::warn!(error = %e, "taskbar not hidden again");
        }
    }

    fn report(&self) {
        if let Some(bar) = &self.bar {
            (self.on_event)(PrimaryBarEvent::Reserved(bar.rect()));
        }
        self.report_extras();
    }

    fn report_extras(&self) {
        let rects = self
            .extras
            .iter()
            .filter_map(|e| e.bar.as_ref().map(AppBar::rect))
            .collect();
        (self.on_event)(PrimaryBarEvent::Extras(rects));
    }

    fn bar_of(&mut self, hwnd: HWND) -> Option<&mut AppBar> {
        if self.bar.as_ref().is_some_and(|b| b.hwnd() == hwnd) {
            return self.bar.as_mut();
        }
        self.extras
            .iter_mut()
            .find(|e| e.hwnd == hwnd)
            .and_then(|e| e.bar.as_mut())
    }

    /// Reserves a strip on each wanted monitor and releases the others. Only while active.
    fn sync_extras(&mut self) {
        if self.bar.is_none() {
            self.extras.clear();
            return;
        }
        let wanted = match self.wanted_extras.lock() {
            Ok(w) => w.clone(),
            Err(_) => {
                tracing::error!("primary-bar extras lock poisoned");
                return;
            }
        };
        self.extras
            .retain(|e| wanted.iter().any(|(m, _)| *m == e.monitor));
        for (monitor, height) in wanted {
            if let Some(e) = self.extras.iter_mut().find(|e| e.monitor == monitor) {
                if let Some(bar) = e.bar.as_mut()
                    && let Err(err) = bar.set_height(height)
                {
                    tracing::warn!(error = %err, "extra AppBar height not applied");
                }
                continue;
            }
            let hwnd = match create_window() {
                Ok(h) => h,
                Err(e) => {
                    tracing::warn!(error = %e, "extra AppBar window not created");
                    continue;
                }
            };
            let bar = AppBar::register_on_monitor(hwnd, height, monitor)
                .map_err(|e| tracing::warn!(error = %e, ?monitor, "extra AppBar not registered"))
                .ok();
            self.extras.push(Extra { hwnd, monitor, bar });
        }
        self.report_extras();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StripStep {
    /// Dock auto-hide turned on: drop every strip, keep the taskbar hidden.
    Release,
    Resize,
    /// Auto-hide turned off again while the taskbar is still hidden.
    Reserve,
    Nothing,
}

/// What a new strip height (0 = auto-hide, RF-013) does to the reserved strips.
fn strip_step(height_px: u32, reserved: bool, taskbar_hidden: bool) -> StripStep {
    match (height_px, reserved) {
        (0, true) => StripStep::Release,
        (0, false) => StripStep::Nothing,
        (_, true) => StripStep::Resize,
        (_, false) if taskbar_hidden => StripStep::Reserve,
        (_, false) => StripStep::Nothing,
    }
}

/// Runs `f` on the host state; a re-entrant message (sent to us while an `SHAppBarMessage`
/// call is in flight) is posted again for the next loop turn.
fn with_host(hwnd: HWND, f: impl FnOnce(&mut Host, HWND)) -> bool {
    HOST.with(|cell| match cell.try_borrow_mut() {
        Ok(mut slot) => {
            if let Some(host) = slot.as_mut() {
                f(host, hwnd);
            }
            true
        }
        Err(_) => false,
    })
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let handled = match msg {
        m if m == appbar::callback_message() && m != 0 => with_host(hwnd, |host, hwnd| {
            let notice = host.bar_of(hwnd).map(|bar| bar.on_callback(wp, lp));
            if let Some(notice) = notice {
                match notice {
                    AppBarNotice::Moved(_) => {
                        // SAFETY: timer on our own window; re-arming replaces it.
                        unsafe { SetTimer(Some(hwnd), SETTLE_TIMER, SETTLE_TIMER_MS, None) };
                    }
                    AppBarNotice::FullScreen(on) => {
                        tracing::debug!(on, "full-screen app on the AppBar monitor");
                        (host.on_event)(PrimaryBarEvent::FullScreen);
                    }
                    AppBarNotice::None => {}
                }
            }
        }),
        WM_TIMER if wp.0 == SETTLE_TIMER => with_host(hwnd, |host, hwnd| {
            // SAFETY: our own timer.
            let _ = unsafe { KillTimer(Some(hwnd), SETTLE_TIMER) };
            host.report();
            host.rehide();
        }),
        WM_SET_EXTRAS => with_host(hwnd, |host, _| {
            host.sync_extras();
            host.rehide();
        }),
        WM_SET_HEIGHT => with_host(hwnd, |host, hwnd| {
            host.height_px = wp.0 as u32;
            let step = strip_step(host.height_px, host.bar.is_some(), host.guard.is_some());
            match (step, host.bar.as_mut()) {
                (StripStep::Release, _) => {
                    host.extras.clear();
                    drop(host.bar.take());
                    tracing::info!("AppBar strips released (auto-hide)");
                    host.rehide();
                }
                (StripStep::Resize, Some(bar)) => match bar.set_height(host.height_px) {
                    Ok(rect) => (host.on_event)(PrimaryBarEvent::Reserved(rect)),
                    Err(e) => tracing::warn!(error = %e, "AppBar height not applied"),
                },
                (StripStep::Reserve, _) => {
                    if let Err(e) = host.reserve(hwnd) {
                        tracing::warn!(error = %e, "AppBar not registered again");
                    }
                    host.rehide();
                }
                _ => {}
            }
        }),
        WM_EXPLORER_RESTARTED => with_host(hwnd, |host, hwnd| {
            drop(host.bar.take());
            // The new Explorer forgot the extra strips too: `reserve` registers them again.
            host.extras.clear();
            if let Err(e) = host.reserve(hwnd) {
                tracing::error!(error = %e, "AppBar not registered after restart");
            }
            host.report();
            host.rehide();
        }),
        WM_ENDSESSION if wp.0 != 0 => {
            // The session ends: restore now; the process may not get another chance.
            appbar::remove_appbar_now();
            taskbar::restore_native_taskbar_now();
            true
        }
        WM_CLOSE => {
            let done = with_host(hwnd, |host, _| {
                // Order: release the strips, then show the taskbar.
                host.extras.clear();
                drop(host.bar.take());
                drop(host.guard.take());
            });
            if done {
                HOST.with_borrow_mut(|h| drop(h.take()));
                // SAFETY: our own window, on its thread.
                if let Err(e) = unsafe { DestroyWindow(hwnd) } {
                    tracing::warn!(error = %e, "primary-bar window not destroyed");
                }
                // SAFETY: ends this thread's loop.
                unsafe { PostQuitMessage(0) };
            }
            done
        }
        _ => {
            // SAFETY: default handling for our own window.
            return unsafe { DefWindowProcW(hwnd, msg, wp, lp) };
        }
    };
    if !handled {
        // SAFETY: re-queue the same message for the next loop turn.
        let _ = unsafe { PostMessageW(Some(hwnd), msg, wp, lp) };
    }
    LRESULT(0)
}

fn create_window() -> PlatformResult<HWND> {
    // SAFETY: module handle of this exe; no ownership taken.
    let instance = unsafe { GetModuleHandleW(None) }.map_err(super::os_err("GetModuleHandleW"))?;
    let class = WNDCLASSW {
        lpfnWndProc: Some(wndproc),
        hInstance: instance.into(),
        lpszClassName: w!("WinMcDock.PrimaryBar"),
        ..Default::default()
    };
    // SAFETY: `class` is fully initialized; re-registering (second start) fails harmlessly.
    unsafe { RegisterClassW(&class) };
    // SAFETY: hidden tool window of our own class, never shown; destroyed on WM_CLOSE.
    unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("WinMcDock.PrimaryBar"),
            w!("WinMcDock primary bar"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance.into()),
            None,
        )
    }
    .map_err(super::os_err("CreateWindowExW"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_hide_releases_and_off_reserves_again() {
        assert_eq!(strip_step(0, true, true), StripStep::Release);
        assert_eq!(strip_step(0, false, true), StripStep::Nothing);
        assert_eq!(strip_step(80, true, true), StripStep::Resize);
        assert_eq!(strip_step(80, false, true), StripStep::Reserve);
        // Not active (hide failed or stopping): never reserve without the taskbar hidden.
        assert_eq!(strip_step(80, false, false), StripStep::Nothing);
    }
}
