//! The tray panels' layered popup (ADR-016, ADR-021): per-pixel alpha like the island, but it
//! takes the foreground when shown, like the Windows flyouts, so Esc and the arrow keys reach
//! it and losing activation (a click outside, an app switch) closes it. No global hooks.
//!
//! The input callback is `Fn` and may be called re-entrantly (e.g. `WM_ACTIVATE` sent while
//! hiding); the receiver defers if it is busy.

use std::ffi::c_void;
use std::rc::Rc;
use std::sync::OnceLock;

use windows::Win32::Foundation::{
    COLORREF, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, HBITMAP, HDC,
    HGDIOBJ, SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_DOWN, VK_ESCAPE,
    VK_LEFT, VK_RETURN, VK_RIGHT, VK_SPACE, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GWLP_USERDATA, GetCursorPos,
    GetForegroundWindow, GetWindowLongPtrW, HWND_TOPMOST, IDC_ARROW, IsWindowVisible, LoadCursorW,
    RegisterClassExW, SW_HIDE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SetForegroundWindow,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, ULW_ALPHA, UpdateLayeredWindow, WA_INACTIVE,
    WM_ACTIVATE, WM_CAPTURECHANGED, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
    WNDCLASSEXW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{PCWSTR, w};

use super::window_manager::{last_os_error, os_error};
use crate::core::BgraFrame;
use crate::platform::{PhysicalRect, PlatformError, PlatformResult};

const CLASS_NAME: PCWSTR = w!("WinMcDock.TrayPanel");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelKey {
    Escape,
    Up,
    Down,
    Left,
    Right,
    /// Enter or Space.
    Activate,
}

/// Input of the panel window; coordinates are physical px relative to the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelInput {
    Move {
        x: i32,
        y: i32,
    },
    Leave,
    Press {
        x: i32,
        y: i32,
    },
    Release {
        x: i32,
        y: i32,
    },
    Key(PanelKey),
    /// The panel lost the foreground (click outside, Alt+Tab, another app came forward).
    Deactivated,
    /// Mouse capture taken away mid-press (e.g. Alt+Tab during a slider drag).
    CaptureLost,
}

struct Shared {
    on_input: Box<dyn Fn(PanelInput)>,
    tracking_leave: std::cell::Cell<bool>,
}

/// Not `Send`: create, use and drop it on the UI thread.
pub struct TrayPanelWindow {
    hwnd: HWND,
    surface: Option<Surface>,
    shown: bool,
}

impl TrayPanelWindow {
    pub fn create(on_input: impl Fn(PanelInput) + 'static) -> PlatformResult<Self> {
        // SAFETY: a null module name returns the handle of the current executable.
        let module =
            unsafe { GetModuleHandleW(None) }.map_err(|e| os_error("GetModuleHandleW", &e))?;
        let hinstance: HINSTANCE = module.into();
        register_class(hinstance)?;
        // SAFETY: the class is registered with `wndproc`; all pointers are static or null.
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                CLASS_NAME,
                w!("WinMcDock"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(hinstance),
                None,
            )
        }
        .map_err(|e| os_error("CreateWindowExW", &e))?;
        let shared = Rc::new(Shared {
            on_input: Box::new(on_input),
            tracking_leave: std::cell::Cell::new(false),
        });
        // SAFETY: `hwnd` is ours. The slot holds one strong `Rc`, taken back in `Drop` after
        // the slot is cleared; `wndproc` only borrows it through its own clone.
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, Rc::into_raw(shared) as isize) };
        Ok(Self {
            hwnd,
            surface: None,
            shown: false,
        })
    }

    pub fn is_shown(&self) -> bool {
        self.shown
    }

    /// Draws `frame` at `bounds`; the first call after `hide` shows the window and takes the
    /// foreground (allowed: the user just clicked our Dock).
    pub fn present(&mut self, frame: &BgraFrame, bounds: PhysicalRect) -> PlatformResult<()> {
        let (Ok(w), Ok(h)) = (i32::try_from(frame.width()), i32::try_from(frame.height())) else {
            return Err(PlatformError::Os {
                api: "TrayPanelWindow::present",
                code: 0,
            });
        };
        if w <= 0 || h <= 0 || bounds.width != frame.width() || bounds.height != frame.height() {
            return Err(PlatformError::Os {
                api: "TrayPanelWindow::present",
                code: 0,
            });
        }
        let size = (w, h);
        let surface = match self.surface.take() {
            Some(s) if s.size == size => s,
            old => {
                drop(old);
                Surface::new(size)?
            }
        };
        let surface = self.surface.insert(surface);
        surface.pixels_mut().copy_from_slice(frame.pixels());
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        // SAFETY: `dc` has the 32bpp DIB selected and outlives the call; pointers are locals.
        unsafe {
            UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&POINT {
                    x: bounds.x,
                    y: bounds.y,
                }),
                Some(&SIZE { cx: w, cy: h }),
                Some(surface.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        }
        .map_err(|e| os_error("UpdateLayeredWindow", &e))?;
        if !self.shown {
            self.shown = true;
            // SAFETY: our live window, shown topmost.
            unsafe {
                SetWindowPos(
                    self.hwnd,
                    Some(HWND_TOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
                )
            }
            .map_err(|e| os_error("SetWindowPos", &e))?;
            // SAFETY: our window. Refused only by the foreground lock; then the panel still
            // works by mouse and closes on the next click on the Dock or app switch.
            let taken = unsafe { SetForegroundWindow(self.hwnd) }.as_bool();
            tracing::debug!(taken, "tray panel SetForegroundWindow");
        }
        Ok(())
    }

    pub fn hide(&mut self) {
        if !self.shown {
            return;
        }
        self.shown = false;
        // SAFETY: our live window. The return value is the previous visibility.
        let _ = unsafe { ShowWindow(self.hwnd, SW_HIDE) };
    }

    /// True while the panel itself is the foreground window.
    pub fn is_foreground(&self) -> bool {
        // SAFETY: plain query.
        (unsafe { GetForegroundWindow() }) == self.hwnd
    }
}

impl Drop for TrayPanelWindow {
    fn drop(&mut self) {
        // SAFETY: clearing the slot first keeps destruction messages away from the callback.
        let raw = unsafe { SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0) } as *const Shared;
        // SAFETY: `hwnd` is ours and this type is `!Send`, so this is the creating thread.
        if let Err(e) = unsafe { DestroyWindow(self.hwnd) } {
            tracing::warn!(error = %e, "DestroyWindow failed for the tray panel");
        }
        if !raw.is_null() {
            // SAFETY: releases the reference from `Rc::into_raw` in `create`.
            drop(unsafe { Rc::from_raw(raw) });
        }
    }
}

/// The current foreground window (raw handle value; 0 = none).
pub fn foreground_window() -> isize {
    // SAFETY: plain query.
    unsafe { GetForegroundWindow() }.0 as isize
}

/// Gives the foreground back to `hwnd` (the window that had it before the panel opened).
/// Never to a hidden window: focusing the hidden taskbar (it keeps the foreground after its
/// flyout closes) makes Explorer show it again under the "barra principal" mode.
/// False when `hwnd` is hidden or gone, so the caller can pick another window.
pub fn restore_foreground(hwnd: isize) -> bool {
    // SAFETY: read-only query; a stale handle reads as not visible.
    if hwnd == 0 || !unsafe { IsWindowVisible(HWND(hwnd as *mut c_void)) }.as_bool() {
        return false;
    }
    // SAFETY: a stale handle just fails; we are the foreground process, so it is allowed.
    if !unsafe { SetForegroundWindow(HWND(hwnd as *mut c_void)) }.as_bool() {
        tracing::debug!("foreground not restored after the tray panel");
    }
    true
}

/// Mouse position in physical screen px.
pub fn cursor_pos() -> Option<(i32, i32)> {
    let mut p = POINT::default();
    // SAFETY: valid out struct.
    unsafe { GetCursorPos(&mut p) }.ok().map(|()| (p.x, p.y))
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: GWLP_USERDATA of our class is 0 or a pointer from `Rc::into_raw`, released only
    // in `Drop` after the slot is zeroed, on this thread; our own count keeps it alive here.
    let shared = unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Shared;
        if ptr.is_null() {
            None
        } else {
            Rc::increment_strong_count(ptr);
            Some(Rc::from_raw(ptr))
        }
    };
    let input = shared
        .as_ref()
        .and_then(|s| translate(hwnd, s, msg, wp, lp));
    if let (Some(s), Some(i)) = (&shared, input) {
        (s.on_input)(i);
    }
    // After the release is delivered: the WM_CAPTURECHANGED this sends must not overtake it.
    if msg == WM_LBUTTONUP {
        // SAFETY: releases our own capture; harmless without one.
        if let Err(e) = unsafe { ReleaseCapture() } {
            tracing::debug!(error = %e, "ReleaseCapture failed");
        }
    }
    // SAFETY: default handling with the exact arguments we received.
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

fn translate(hwnd: HWND, s: &Shared, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<PanelInput> {
    let x = i32::from((lp.0 & 0xFFFF) as u16 as i16);
    let y = i32::from(((lp.0 >> 16) & 0xFFFF) as u16 as i16);
    match msg {
        WM_MOUSEMOVE => {
            if !s.tracking_leave.get() {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                // SAFETY: valid, correctly sized struct for our own window.
                match unsafe { TrackMouseEvent(&mut tme) } {
                    Ok(()) => s.tracking_leave.set(true),
                    Err(e) => tracing::debug!(error = %e, "TrackMouseEvent failed"),
                }
            }
            Some(PanelInput::Move { x, y })
        }
        WM_MOUSELEAVE => {
            s.tracking_leave.set(false);
            Some(PanelInput::Leave)
        }
        WM_LBUTTONDOWN => {
            // A slider drag keeps reporting moves and the release outside the panel.
            // SAFETY: our own window, on its thread.
            unsafe { SetCapture(hwnd) };
            Some(PanelInput::Press { x, y })
        }
        WM_CAPTURECHANGED if lp.0 != hwnd.0 as isize => Some(PanelInput::CaptureLost),
        WM_LBUTTONUP => Some(PanelInput::Release { x, y }),
        WM_ACTIVATE if (wp.0 & 0xFFFF) as u32 == WA_INACTIVE => Some(PanelInput::Deactivated),
        WM_KEYDOWN => {
            let vk = wp.0 as u16;
            let key = match vk {
                k if k == VK_ESCAPE.0 => PanelKey::Escape,
                k if k == VK_UP.0 => PanelKey::Up,
                k if k == VK_DOWN.0 => PanelKey::Down,
                k if k == VK_LEFT.0 => PanelKey::Left,
                k if k == VK_RIGHT.0 => PanelKey::Right,
                k if k == VK_RETURN.0 || k == VK_SPACE.0 => PanelKey::Activate,
                _ => return None,
            };
            Some(PanelInput::Key(key))
        }
        _ => None,
    }
}

/// Memory DC with a 32bpp top-down DIB section selected (same as the island's).
struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    previous: HGDIOBJ,
    bits: *mut u8,
    size: (i32, i32),
}

impl Surface {
    fn new(size: (i32, i32)) -> PlatformResult<Surface> {
        // SAFETY: a null reference DC yields a DC compatible with the screen.
        let dc = unsafe { CreateCompatibleDC(None) };
        if dc.is_invalid() {
            return Err(last_os_error("CreateCompatibleDC"));
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size.0,
                biHeight: -size.1,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        // SAFETY: `info` describes a valid 32bpp DIB; `bits` receives its pixel pointer.
        let bitmap = match unsafe {
            CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0)
        } {
            Ok(b) if !bits.is_null() => b,
            other => {
                if let Ok(b) = other {
                    // SAFETY: the bitmap we just created, never selected.
                    let _ = unsafe { DeleteObject(b.into()) };
                }
                // SAFETY: the DC created above, owning nothing yet.
                let _ = unsafe { DeleteDC(dc) };
                return Err(last_os_error("CreateDIBSection"));
            }
        };
        // SAFETY: both handles are valid; the previous object is restored in `Drop`.
        let previous = unsafe { SelectObject(dc, bitmap.into()) };
        Ok(Surface {
            dc,
            bitmap,
            previous,
            bits: bits.cast(),
            size,
        })
    }

    fn pixels_mut(&mut self) -> &mut [u8] {
        let len = self.size.0 as usize * self.size.1 as usize * 4;
        // SAFETY: a 32bpp DIB of `size` is `len` contiguous bytes, valid until `Drop`.
        unsafe { std::slice::from_raw_parts_mut(self.bits, len) }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: deselect before deleting, so neither object is in use when freed.
        unsafe {
            SelectObject(self.dc, self.previous);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

static CLASS: OnceLock<Result<(), i32>> = OnceLock::new();

fn register_class(hinstance: HINSTANCE) -> PlatformResult<()> {
    let registered = CLASS.get_or_init(|| {
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: hinstance,
            // SAFETY: system cursor, no module.
            hCursor: unsafe { LoadCursorW(None, IDC_ARROW) }.unwrap_or_default(),
            lpszClassName: CLASS_NAME,
            ..Default::default()
        };
        // SAFETY: `class` is fully initialized and its strings are static.
        if unsafe { RegisterClassExW(&class) } == 0 {
            // SAFETY: reads this thread's last-error value right after the failure.
            Err(unsafe { GetLastError() }.0 as i32)
        } else {
            Ok(())
        }
    });
    match registered {
        Ok(()) => Ok(()),
        Err(code) => Err(PlatformError::Os {
            api: "RegisterClassExW",
            code: *code,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::time::{Duration, Instant};

    use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
    use windows::Win32::UI::HiDpi::{
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, IsWindowVisible, MSG, PM_REMOVE, PeekMessageW, PostMessageW,
        TranslateMessage,
    };

    use crate::config::Rgba;
    use crate::presentation::tray_panel_painter::{
        DockFonts, PanelPalette, PanelScene, TrayPanelPainter, language_rows,
    };

    fn pump_for(d: Duration) {
        let start = Instant::now();
        while start.elapsed() < d {
            let mut msg = MSG::default();
            // SAFETY: standard message pump on the window's thread.
            unsafe {
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            std::thread::sleep(Duration::from_millis(15));
        }
    }

    /// One window cycle: shows a language panel at the top-left of the primary monitor for
    /// ~1 s, reads a screen pixel inside the card, sends Esc, hides. From a test process the
    /// foreground request is normally refused (no user click): reported, not asserted.
    #[test]
    #[ignore = "manual: shows a window for ~1 s"]
    fn manual_present_key_and_hide() {
        // SAFETY: thread-scoped setting on the test thread.
        unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let font = |n: &str| std::fs::read(format!("C:/Windows/Fonts/{n}")).ok();
        let mut painter = TrayPanelPainter::new(DockFonts {
            text: font("segoeui.ttf").expect("font"),
            symbols: font("SegoeIcons.ttf"),
        })
        .expect("painter");
        let got: Rc<RefCell<Vec<PanelInput>>> = Rc::default();
        let sink = got.clone();
        let mut window = TrayPanelWindow::create(move |i| sink.borrow_mut().push(i)).expect("w");
        let rows = language_rows(&[], 0);
        let scene = PanelScene {
            rows: &rows,
            hover: None,
            pressed: None,
            palette: PanelPalette::new(
                true,
                Rgba {
                    r: 0,
                    g: 136,
                    b: 245,
                    a: 255,
                },
            ),
            scale: 1.0,
        };
        let mut buf = Vec::new();
        let (w, h) = painter.paint_into(&scene, &mut buf);
        let frame = BgraFrame::new(w, h, buf).expect("frame");
        let bounds = PhysicalRect {
            x: 40,
            y: 40,
            width: w,
            height: h,
        };
        window.present(&frame, bounds).expect("present");
        pump_for(Duration::from_millis(600));
        // SAFETY: plain queries; the screen DC is released right away.
        let (visible, px) = unsafe {
            let visible = IsWindowVisible(window.hwnd).as_bool();
            let dc = GetDC(None);
            let px = GetPixel(dc, 40 + w as i32 / 2, 40 + 40);
            ReleaseDC(None, dc);
            (visible, px.0)
        };
        let foreground = window.is_foreground();
        // SAFETY: posting to our own window.
        unsafe {
            PostMessageW(
                Some(window.hwnd),
                WM_KEYDOWN,
                WPARAM(VK_ESCAPE.0 as usize),
                LPARAM(0),
            )
        }
        .expect("post");
        pump_for(Duration::from_millis(200));
        window.hide();
        pump_for(Duration::from_millis(100));
        let inputs = got.borrow().clone();
        let (r, g, b) = (px & 0xFF, (px >> 8) & 0xFF, (px >> 16) & 0xFF);
        println!(
            "TRAY_PANEL visible={visible} foreground={foreground} pixel=({r},{g},{b}) inputs={inputs:?}"
        );
        assert!(visible);
        assert!(inputs.contains(&PanelInput::Key(PanelKey::Escape)));
        // The dark card is #242428 (alpha 250 over whatever is behind).
        assert!(r.abs_diff(36) < 12 && g.abs_diff(36) < 12 && b.abs_diff(40) < 12);
    }
}
