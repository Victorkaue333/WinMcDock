//! Click-through overlay for the minimize effect and the minimized-windows section (PoC-22):
//! a fully transparent layered popup (`WS_EX_TRANSPARENT`, alpha 0) that only hosts DWM
//! thumbnails, so it never takes a click or the foreground.
//!
//! Unlike the preview popup it registers minimized windows too: DWM keeps drawing the last
//! frame of an iconic window (PoC-22).

use std::sync::OnceLock;

use windows::Win32::Foundation::{
    COLORREF, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DWM_THUMBNAIL_PROPERTIES, DWM_TNP_OPACITY, DWM_TNP_RECTDESTINATION, DWM_TNP_VISIBLE,
    DwmQueryThumbnailSourceSize, DwmRegisterThumbnail, DwmUnregisterThumbnail,
    DwmUpdateThumbnailProperties,
};
use windows::Win32::Graphics::Gdi::{AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, HTTRANSPARENT, HWND_TOPMOST, IsWindow,
    MA_NOACTIVATE, RegisterClassExW, SW_HIDE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_SHOWWINDOW, SetWindowPos, ShowWindow, ULW_ALPHA, UpdateLayeredWindow, WM_MOUSEACTIVATE,
    WM_NCHITTEST, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{PCWSTR, w};

use super::{Surface, hwnd_of, os_error};
use crate::core::WindowId;
use crate::platform::{PhysicalRect, PlatformError, PlatformResult};

const CLASS_NAME: PCWSTR = w!("WinMcDock.ThumbOverlay");

struct Thumb {
    window: WindowId,
    handle: isize,
    size: Option<(u32, u32)>,
}

/// Live thumbnails drawn into one of our own windows (`dest`), keyed by source window.
/// The minimized section uses the Dock window itself, so its thumbnails hide, move and
/// stack with the Dock for free. Not `Send`: UI thread only.
pub struct Thumbnails {
    dest: HWND,
    thumbs: Vec<Thumb>,
}

/// Not `Send`: create, use and drop it on the UI thread.
pub struct ThumbOverlay {
    hwnd: HWND,
    surface: Option<Surface>,
    bounds: PhysicalRect,
    shown: bool,
    thumbs: Thumbnails,
}

impl ThumbOverlay {
    pub fn create() -> PlatformResult<ThumbOverlay> {
        // SAFETY: a null module name returns the handle of the current executable.
        let module =
            unsafe { GetModuleHandleW(None) }.map_err(|e| os_error("GetModuleHandleW", &e))?;
        let hinstance: HINSTANCE = module.into();
        register_class(hinstance)?;
        // SAFETY: the class is registered with `wndproc`; all pointers are static or null.
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE,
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
        Ok(ThumbOverlay {
            hwnd,
            surface: None,
            bounds: PhysicalRect::default(),
            shown: false,
            thumbs: Thumbnails::new(hwnd),
        })
    }

    /// Covers `bounds` (screen px) and raises the overlay to the top of the topmost band,
    /// above the Dock. A new size gets a fresh, fully transparent surface.
    pub fn show(&mut self, bounds: PhysicalRect) -> PlatformResult<()> {
        let size = (
            i32::try_from(bounds.width.max(1)).unwrap_or(i32::MAX),
            i32::try_from(bounds.height.max(1)).unwrap_or(i32::MAX),
        );
        if bounds != self.bounds || self.surface.is_none() {
            let surface = match self.surface.take() {
                Some(s) if s.size == size => s,
                old => {
                    drop(old);
                    // A new DIB section is zero-filled: alpha 0 everywhere.
                    Surface::new(size)?
                }
            };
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
            self.surface = Some(surface);
            self.bounds = bounds;
        }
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
        .map_err(|e| os_error("SetWindowPos", &e))?;
        self.shown = true;
        Ok(())
    }

    /// Hides the overlay and unregisters every thumbnail (no DWM work while hidden).
    pub fn hide(&mut self) {
        self.thumbs.sync(&[]);
        if self.shown {
            self.shown = false;
            // SAFETY: our live window. The return value is the previous visibility.
            let _ = unsafe { ShowWindow(self.hwnd, SW_HIDE) };
        }
        // The surface of a full-screen flight is a few MB: drop it while hidden.
        self.surface = None;
        self.bounds = PhysicalRect::default();
    }

    pub fn is_shown(&self) -> bool {
        self.shown
    }

    /// Registers exactly `windows`; see [`Thumbnails::sync`].
    pub fn sync(&mut self, windows: &[WindowId]) -> Vec<Option<(u32, u32)>> {
        self.thumbs.sync(windows)
    }

    /// Places `window`'s thumbnail at `rect` in screen px; `None` hides it.
    pub fn place(&self, window: WindowId, rect: Option<PhysicalRect>, opacity: u8) {
        let local = rect.map(|r| PhysicalRect {
            x: r.x - self.bounds.x,
            y: r.y - self.bounds.y,
            ..r
        });
        self.thumbs.place(window, local, opacity);
    }
}

impl Thumbnails {
    /// `dest` must be a top-level window of this process that outlives the value.
    pub fn new(dest: HWND) -> Thumbnails {
        Thumbnails {
            dest,
            thumbs: Vec::new(),
        }
    }

    /// Keeps exactly `windows` registered, minimized ones included. Returns each source's
    /// size in physical px, in order; `None` when DWM refused it (the caller's fallback).
    pub fn sync(&mut self, windows: &[WindowId]) -> Vec<Option<(u32, u32)>> {
        self.thumbs.retain(|t| {
            let keep = windows.contains(&t.window);
            if !keep {
                unregister(t.handle);
            }
            keep
        });
        windows
            .iter()
            .map(|&w| {
                if let Some(t) = self.thumbs.iter().find(|t| t.window == w) {
                    return t.size;
                }
                let (handle, size) = self.register(w)?;
                self.thumbs.push(Thumb {
                    window: w,
                    handle,
                    size,
                });
                size
            })
            .collect()
    }

    fn register(&self, window: WindowId) -> Option<(isize, Option<(u32, u32)>)> {
        let source = hwnd_of(window);
        // SAFETY: read-only query that accepts any handle value.
        if !unsafe { IsWindow(Some(source)) }.as_bool() {
            return None;
        }
        // SAFETY: destination is our own live top-level window, source a live window.
        let handle = match unsafe { DwmRegisterThumbnail(self.dest, source) } {
            Ok(h) => h,
            Err(e) => {
                tracing::debug!(error = %e, "DwmRegisterThumbnail refused");
                return None;
            }
        };
        // SAFETY: `handle` was just registered and is not yet unregistered.
        let size = match unsafe { DwmQueryThumbnailSourceSize(handle) } {
            Ok(s) if s.cx > 0 && s.cy > 0 => Some((s.cx as u32, s.cy as u32)),
            other => {
                if let Err(e) = other {
                    tracing::debug!(error = %e, "DwmQueryThumbnailSourceSize failed");
                }
                None
            }
        };
        Some((handle, size))
    }

    /// Places `window`'s thumbnail at `rect` (client px of `dest`) with `opacity`; `None` hides it.
    pub fn place(&self, window: WindowId, rect: Option<PhysicalRect>, opacity: u8) {
        let Some(t) = self.thumbs.iter().find(|t| t.window == window) else {
            return;
        };
        let r = rect.unwrap_or_default();
        let (x, y) = (r.x, r.y);
        let props = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE | DWM_TNP_OPACITY,
            rcDestination: RECT {
                left: x,
                top: y,
                right: x + r.width as i32,
                bottom: y + r.height as i32,
            },
            opacity,
            fVisible: rect.is_some().into(),
            ..Default::default()
        };
        // SAFETY: `handle` is registered to our window; `props` outlives the call.
        if let Err(e) = unsafe { DwmUpdateThumbnailProperties(t.handle, &props) } {
            tracing::debug!(error = %e, "DwmUpdateThumbnailProperties failed");
        }
    }
}

fn unregister(handle: isize) {
    // SAFETY: each handle comes from `register` and is unregistered exactly once.
    if let Err(e) = unsafe { DwmUnregisterThumbnail(handle) } {
        tracing::debug!(error = %e, "DwmUnregisterThumbnail failed");
    }
}

impl Drop for Thumbnails {
    fn drop(&mut self) {
        for t in self.thumbs.drain(..) {
            unregister(t.handle);
        }
    }
}

impl Drop for ThumbOverlay {
    fn drop(&mut self) {
        self.thumbs.sync(&[]);
        // SAFETY: `hwnd` is ours and this type is `!Send`, so this is the creating thread.
        if let Err(e) = unsafe { DestroyWindow(self.hwnd) } {
            tracing::warn!(error = %e, "DestroyWindow failed for the thumbnail overlay");
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        // SAFETY: default handling with the exact arguments we received.
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

static CLASS: OnceLock<Result<(), i32>> = OnceLock::new();

fn register_class(hinstance: HINSTANCE) -> PlatformResult<()> {
    let registered = CLASS.get_or_init(|| {
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: hinstance,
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
