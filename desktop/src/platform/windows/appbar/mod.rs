//! The Dock as the main bar: a documented AppBar on the bottom edge of a monitor (the primary,
//! and one more per monitor with a Dock copy), via `SHAppBarMessage`
//! `ABM_NEW`/`ABM_QUERYPOS`/`ABM_SETPOS`/`ABM_REMOVE`, so maximized windows on each monitor
//! stop above its Dock. One window per AppBar. Used with [`super::taskbar`] (RF-016, PoC-12).
//!
//! The reserved strip is independent of the dock window's own rect: the layered window may be
//! taller (magnification) and stays click-through above the strip.
//!
//! The owner's window procedure must forward `callback_message()` to [`AppBar::on_callback`]
//! and `WM_WINDOWPOSCHANGED` to [`AppBar::window_pos_changed`] (both required by the docs).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicIsize, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, MONITORINFO,
    MonitorFromPoint,
};
use windows::Win32::UI::Shell::{
    ABE_BOTTOM, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS, ABM_WINDOWPOSCHANGED,
    ABN_FULLSCREENAPP, ABN_POSCHANGED, APPBARDATA, SHAppBarMessage,
};
use windows::Win32::UI::WindowsAndMessaging::RegisterWindowMessageW;
use windows::core::w;

use crate::platform::{PhysicalRect, PlatformError, PlatformResult};

/// Registered AppBar windows, for the crash cleanup (0 = free slot). One per monitor at most.
const MAX_BARS: usize = 8;
static REGISTERED: [AtomicIsize; MAX_BARS] = [const { AtomicIsize::new(0) }; MAX_BARS];

/// What the owner must do after an AppBar notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppBarNotice {
    /// Not ours, or nothing to do.
    None,
    /// Another bar or the taskbar moved; the strip was negotiated again: move the dock into it.
    Moved(PhysicalRect),
    /// A full-screen app opened (`true`) or closed (`false`) on the AppBar's monitor.
    FullScreen(bool),
}

/// A reserved strip on the bottom edge of one monitor. `ABM_REMOVE` on drop.
#[derive(Debug)]
pub struct AppBar {
    hwnd: HWND,
    height_px: i32,
    rect: PhysicalRect,
    /// A point inside the monitor; `None` = the primary monitor.
    on: Option<POINT>,
}

/// Registered message id the shell uses for AppBar notifications (0 if registration failed).
pub fn callback_message() -> u32 {
    static ID: OnceLock<u32> = OnceLock::new();
    // SAFETY: constant message name; 0 on failure is never delivered.
    *ID.get_or_init(|| unsafe { RegisterWindowMessageW(w!("WinMcDock.AppBarNotify")) })
}

impl AppBar {
    /// Registers `hwnd` (a window of this process, with a message loop) and reserves
    /// `height_px` physical pixels at the bottom of the primary monitor.
    pub fn register(hwnd: HWND, height_px: u32) -> PlatformResult<AppBar> {
        Self::register_on(hwnd, height_px, None)
    }

    /// Like [`AppBar::register`], on the monitor whose bounds are `monitor`. Each AppBar
    /// needs its own window.
    pub fn register_on_monitor(
        hwnd: HWND,
        height_px: u32,
        monitor: PhysicalRect,
    ) -> PlatformResult<AppBar> {
        let center = POINT {
            x: monitor.x + (monitor.width / 2) as i32,
            y: monitor.y + (monitor.height / 2) as i32,
        };
        Self::register_on(hwnd, height_px, Some(center))
    }

    fn register_on(hwnd: HWND, height_px: u32, on: Option<POINT>) -> PlatformResult<AppBar> {
        let Some(slot) = REGISTERED.iter().find(|s| s.load(Ordering::SeqCst) == 0) else {
            return Err(PlatformError::Denied {
                operation: "register more AppBars than monitors supported",
            });
        };
        let message = callback_message();
        if message == 0 {
            return Err(PlatformError::Os {
                api: "RegisterWindowMessageW",
                code: 0,
            });
        }
        let mut data = appbar_data(hwnd);
        data.uCallbackMessage = message;
        // SAFETY: valid APPBARDATA; `hwnd` belongs to the caller's process.
        if unsafe { SHAppBarMessage(ABM_NEW, &mut data) } == 0 {
            return Err(PlatformError::Denied {
                operation: "ABM_NEW",
            });
        }
        slot.store(hwnd.0 as isize, Ordering::SeqCst);
        let mut bar = AppBar {
            hwnd,
            height_px: i32::try_from(height_px).unwrap_or(i32::MAX).max(1),
            rect: PhysicalRect::default(),
            on,
        };
        bar.reposition()?;
        tracing::info!(height_px, rect = ?bar.rect, "AppBar registered");
        Ok(bar)
    }

    /// The window that owns this AppBar.
    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    /// The strip currently reserved, in physical pixels.
    pub fn rect(&self) -> PhysicalRect {
        self.rect
    }

    /// Changes the reserved height (e.g. icon size changed) and negotiates again.
    pub fn set_height(&mut self, height_px: u32) -> PlatformResult<PhysicalRect> {
        self.height_px = i32::try_from(height_px).unwrap_or(i32::MAX).max(1);
        self.reposition()
    }

    /// `ABM_QUERYPOS` + `ABM_SETPOS` on the monitor's bottom edge (monitor bounds, not the
    /// work area: the work area already excludes our own strip).
    pub fn reposition(&mut self) -> PlatformResult<PhysicalRect> {
        let monitor = monitor_rect(self.on)?;
        let mut data = appbar_data(self.hwnd);
        data.uEdge = ABE_BOTTOM;
        data.rc = RECT {
            top: monitor.bottom - self.height_px,
            ..monitor
        };
        // SAFETY: valid APPBARDATA; the shell may shrink `rc` to avoid other bars.
        unsafe { SHAppBarMessage(ABM_QUERYPOS, &mut data) };
        data.rc.top = data.rc.bottom - self.height_px;
        let wanted = to_physical(data.rc);
        // An unchanged strip is not set again: SETPOS notifies the bars, which would call
        // back here (ABN_POSCHANGED) in a loop.
        if wanted == self.rect {
            return Ok(self.rect);
        }
        // SAFETY: as above; `rc` now holds the strip we take.
        unsafe { SHAppBarMessage(ABM_SETPOS, &mut data) };
        self.rect = to_physical(data.rc);
        Ok(self.rect)
    }

    /// Handles a message whose id is [`callback_message`].
    pub fn on_callback(&mut self, wparam: WPARAM, lparam: LPARAM) -> AppBarNotice {
        match wparam.0 as u32 {
            ABN_POSCHANGED => match self.reposition() {
                Ok(rect) => AppBarNotice::Moved(rect),
                Err(e) => {
                    tracing::warn!(error = %e, "AppBar reposition failed");
                    AppBarNotice::None
                }
            },
            ABN_FULLSCREENAPP => AppBarNotice::FullScreen(lparam.0 != 0),
            _ => AppBarNotice::None,
        }
    }

    /// Call on `WM_WINDOWPOSCHANGED` of the AppBar window.
    pub fn window_pos_changed(&self) {
        let mut data = appbar_data(self.hwnd);
        // SAFETY: valid APPBARDATA for our registered window.
        unsafe { SHAppBarMessage(ABM_WINDOWPOSCHANGED, &mut data) };
    }
}

impl Drop for AppBar {
    fn drop(&mut self) {
        let raw = self.hwnd.0 as isize;
        if let Some(slot) = REGISTERED.iter().find(|s| s.load(Ordering::SeqCst) == raw) {
            remove_slot(slot);
        }
    }
}

/// Releases every reserved strip. Idempotent, lock-free, never panics: safe for
/// `diagnostics::register_crash_cleanup` and `WM_ENDSESSION`.
pub fn remove_appbar_now() {
    REGISTERED.iter().for_each(remove_slot);
}

/// `remove_appbar_now` for the crash filter: no logging, since the crashed thread may hold the
/// logger's lock.
pub(super) fn remove_appbar_in_crash() {
    for slot in &REGISTERED {
        release_slot(slot);
    }
}

fn remove_slot(slot: &AtomicIsize) {
    if release_slot(slot) {
        tracing::info!("AppBar removed");
    }
}

fn release_slot(slot: &AtomicIsize) -> bool {
    let raw = slot.swap(0, Ordering::SeqCst);
    if raw == 0 {
        return false;
    }
    let mut data = appbar_data(HWND(raw as *mut _));
    // SAFETY: valid APPBARDATA; removing an unknown or dead window is a no-op for the shell.
    unsafe { SHAppBarMessage(ABM_REMOVE, &mut data) };
    true
}

fn appbar_data(hwnd: HWND) -> APPBARDATA {
    APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: hwnd,
        ..Default::default()
    }
}

/// Bounds of the monitor containing `on` (nearest one if it was unplugged), or the primary.
fn monitor_rect(on: Option<POINT>) -> PlatformResult<RECT> {
    // SAFETY: plain value arguments; both flags always yield a monitor.
    let monitor = unsafe {
        match on {
            Some(p) => MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST),
            None => MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY),
        }
    };
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info.cbSize` is set; the handle came from MonitorFromPoint.
    if unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
        Ok(info.rcMonitor)
    } else {
        Err(PlatformError::Os {
            api: "GetMonitorInfoW",
            code: 0,
        })
    }
}

fn to_physical(rc: RECT) -> PhysicalRect {
    PhysicalRect {
        x: rc.left,
        y: rc.top,
        width: (rc.right - rc.left).max(0) as u32,
        height: (rc.bottom - rc.top).max(0) as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remove_without_register_is_a_noop() {
        remove_appbar_now();
        remove_appbar_now();
    }

    #[test]
    fn rect_conversion_clamps_inverted() {
        let r = to_physical(RECT {
            left: 1920,
            top: 1016,
            right: 3840,
            bottom: 1080,
        });
        assert_eq!((r.x, r.y, r.width, r.height), (1920, 1016, 1920, 64));
        let r = to_physical(RECT {
            left: 5,
            top: 5,
            right: 0,
            bottom: 0,
        });
        assert_eq!((r.width, r.height), (0, 0));
    }
}
