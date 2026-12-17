//! The island's per-pixel-alpha layered window (WS_EX_LAYERED|TOPMOST|TOOLWINDOW|NOACTIVATE),
//! the same technique as `dock_window.rs`: `UpdateLayeredWindow`, alpha 0 clicks through, a
//! click never activates it, the DIB is rebuilt only when the size changes.
//!
//! Simpler than the Dock: no capture, no wheel. The input callback is `Fn` and may be called
//! re-entrantly (e.g. from a message sent during `present`); the receiver defers if it is busy.
//! `DpiChanged` is also sent for display and work-area changes: it means "re-layout".

use std::ffi::c_void;
use std::rc::Rc;
use std::sync::OnceLock;

use windows::Win32::Foundation::{
    COLORREF, E_INVALIDARG, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, HBITMAP, HDC,
    HGDIOBJ, SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GWLP_USERDATA, GetWindowLongPtrW, HWND_TOPMOST,
    IDC_ARROW, LoadCursorW, MA_NOACTIVATE, RegisterClassExW, SPI_SETWORKAREA, SW_HIDE,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, ULW_ALPHA, UpdateLayeredWindow, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_SETTINGCHANGE, WNDCLASSEXW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{PCWSTR, w};

use super::window_manager::{last_os_error, os_error};
use crate::core::BgraFrame;
use crate::platform::{
    DockSurface, PhysicalRect, PlatformError, PlatformResult, PointerButton, SurfaceInput,
};

const CLASS_NAME: PCWSTR = w!("WinMcDock.Island");

struct Shared {
    on_input: Box<dyn Fn(SurfaceInput)>,
    tracking_leave: std::cell::Cell<bool>,
}

/// Not `Send`: create, use and drop it on the UI thread.
pub struct IslandWindow {
    hwnd: HWND,
    surface: Option<Surface>,
    shown: bool,
}

impl IslandWindow {
    /// Creates the window hidden. `on_input` gets physical pixels relative to the window.
    pub fn create(on_input: impl Fn(SurfaceInput) + 'static) -> PlatformResult<IslandWindow> {
        // SAFETY: a null module name returns the handle of the current executable.
        let module =
            unsafe { GetModuleHandleW(None) }.map_err(|e| os_error("GetModuleHandleW", &e))?;
        let hinstance: HINSTANCE = module.into();
        register_class(hinstance)?;
        // SAFETY: the class is registered with `wndproc`; all pointers are static or null.
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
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
        Ok(IslandWindow {
            hwnd,
            surface: None,
            shown: false,
        })
    }
}

impl DockSurface for IslandWindow {
    fn present(&mut self, frame: &BgraFrame, bounds: PhysicalRect) -> PlatformResult<()> {
        let size = match (i32::try_from(frame.width()), i32::try_from(frame.height())) {
            (Ok(w), Ok(h))
                if w > 0
                    && h > 0
                    && bounds.width == frame.width()
                    && bounds.height == frame.height() =>
            {
                (w, h)
            }
            _ => {
                return Err(PlatformError::Os {
                    api: "IslandWindow::present",
                    code: E_INVALIDARG.0,
                });
            }
        };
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
                Some(&SIZE {
                    cx: size.0,
                    cy: size.1,
                }),
                Some(surface.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        }
        .map_err(|e| os_error("UpdateLayeredWindow", &e))?;
        if !self.shown {
            self.set_visible(true)?;
        }
        Ok(())
    }

    fn set_visible(&mut self, visible: bool) -> PlatformResult<()> {
        if visible == self.shown || (visible && self.surface.is_none()) {
            return Ok(());
        }
        self.shown = visible;
        if visible {
            // SAFETY: our live window; NOACTIVATE keeps the user's foreground untouched.
            unsafe {
                SetWindowPos(
                    self.hwnd,
                    Some(HWND_TOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW | SWP_NOACTIVATE,
                )
            }
            .map_err(|e| os_error("SetWindowPos", &e))
        } else {
            // SAFETY: our live window. The return value is the previous visibility.
            let _ = unsafe { ShowWindow(self.hwnd, SW_HIDE) };
            Ok(())
        }
    }
}

impl Drop for IslandWindow {
    fn drop(&mut self) {
        // SAFETY: clearing the slot first keeps destruction messages away from the callback.
        let raw = unsafe { SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0) } as *const Shared;
        // SAFETY: `hwnd` is ours and this type is `!Send`, so this is the creating thread.
        if let Err(e) = unsafe { DestroyWindow(self.hwnd) } {
            tracing::warn!(error = %e, "DestroyWindow failed for the island window");
        }
        if !raw.is_null() {
            // SAFETY: releases the reference from `Rc::into_raw` in `create`.
            drop(unsafe { Rc::from_raw(raw) });
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_MOUSEACTIVATE {
        return LRESULT(MA_NOACTIVATE as isize);
    }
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
    // SAFETY: default handling with the exact arguments we received.
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

fn translate(hwnd: HWND, s: &Shared, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<SurfaceInput> {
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
            Some(SurfaceInput::Move { x, y })
        }
        WM_MOUSELEAVE => {
            s.tracking_leave.set(false);
            Some(SurfaceInput::Leave)
        }
        WM_LBUTTONDOWN => Some(SurfaceInput::Press {
            button: PointerButton::Left,
            x,
            y,
        }),
        WM_LBUTTONUP => Some(SurfaceInput::Release {
            button: PointerButton::Left,
            x,
            y,
        }),
        WM_DPICHANGED => Some(SurfaceInput::DpiChanged {
            dpi: (wp.0 & 0xFFFF) as u32,
        }),
        WM_DISPLAYCHANGE => Some(SurfaceInput::DpiChanged { dpi: 0 }),
        WM_SETTINGCHANGE if wp.0 == SPI_SETWORKAREA.0 as usize => {
            Some(SurfaceInput::DpiChanged { dpi: 0 })
        }
        _ => None,
    }
}

/// Memory DC with a 32bpp top-down DIB section selected.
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
    use std::time::{Duration, Instant};

    use windows::Win32::UI::HiDpi::{
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, TranslateMessage,
    };

    use crate::core::media::MediaSnapshot;
    use crate::presentation::island_painter::{
        IslandFonts, IslandPainter, IslandScene, LevelBars, frame_size,
    };

    fn pump() {
        let mut msg = MSG::default();
        // SAFETY: standard message pump on the window's thread.
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    /// Cost of the playing animation as the app runs it (15 fps: peak read + paint + present),
    /// then of the static pill (no timer). Sample this process's CPU from outside: phase 1 is
    /// seconds 1..11, phase 2 is 11..21. Shows a pill at the top-left corner for ~20 s.
    #[test]
    #[ignore = "manual: shows a window and reads the audio peak meter for ~21 s"]
    fn manual_level_bars_cost() {
        // SAFETY: thread-scoped setting on the test thread.
        unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let text = std::fs::read("C:/Windows/Fonts/segoeui.ttf").expect("font");
        let mut painter = IslandPainter::new(IslandFonts { text, bold: None }).expect("painter");
        let mut window = IslandWindow::create(|_| {}).expect("window");
        let meter = super::super::audio::PeakMeter::open().ok();
        let media = MediaSnapshot {
            app_id: "test".into(),
            title: "Level bars cost probe".into(),
            artist: String::new(),
            playing: true,
            position: Duration::ZERO,
            duration: Duration::ZERO,
            position_at: None,
            has_thumbnail: false,
        };
        let (w, h) = frame_size(1.0);
        let bounds = PhysicalRect {
            x: 0,
            y: 0,
            width: w,
            height: h,
        };
        let mut buf = Vec::new();
        let mut frame = |levels: Option<[f32; 5]>, buf: &mut Vec<u8>| {
            let scene = IslandScene {
                media: Some(&media),
                notices: None,
                toast: None,
                toast_mic: false,
                mic: None,
                position: Duration::ZERO,
                morph: 0.0,
                hover: None,
                pressed: None,
                levels,
                scale: 1.0,
            };
            let (fw, fh) = painter.paint_into(&scene, buf);
            let f = BgraFrame::new(fw, fh, std::mem::take(buf)).expect("frame");
            window.present(&f, bounds).expect("present");
            *buf = f.into_pixels();
        };
        frame(None, &mut buf);
        std::thread::sleep(Duration::from_secs(1));
        let (start, mut last, mut bars) = (Instant::now(), Instant::now(), LevelBars::default());
        let (mut frames, mut peaks) = (0u32, 0u32);
        while start.elapsed() < Duration::from_secs(10) {
            let now = Instant::now();
            let peak = meter.as_ref().and_then(|m| m.peak().ok());
            peaks += u32::from(peak.is_some_and(|p| p > 0.0));
            bars.update(
                peak,
                start.elapsed().as_secs_f32(),
                (now - last).as_secs_f32(),
            );
            last = now;
            frame(Some(bars.heights()), &mut buf);
            frames += 1;
            pump();
            std::thread::sleep(Duration::from_millis(66).saturating_sub(now.elapsed()));
        }
        frame(None, &mut buf);
        let idle = Instant::now();
        while idle.elapsed() < Duration::from_secs(10) {
            pump();
            std::thread::sleep(Duration::from_millis(250));
        }
        println!(
            "ISLAND_BARS meter={} frames={frames} nonzero_peaks={peaks}",
            meter.is_some()
        );
    }
}
