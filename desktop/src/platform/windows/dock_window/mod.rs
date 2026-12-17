//! `DockSurface`: per-pixel-alpha layered window (WS_EX_LAYERED|TOPMOST|TOOLWINDOW|NOACTIVATE) fed by `UpdateLayeredWindow`.
//!
//! The window lives on the UI thread and its messages are dispatched by the Slint/winit loop;
//! there is no loop of our own. Hit-testing follows the frame's alpha: alpha 0 lets the click
//! through, **any** alpha > 0 (shadow included) captures it, so the painter keeps the shadow
//! narrow. The DWM system backdrop is never applied: on a layered window it turns opaque grey.
//!
//! Input callback guarantee: it runs only from loop-dispatched messages, never nested inside
//! a `DockWindow` method nor inside itself. Input produced while a `DockWindow` method is in an
//! OS call (e.g. `WM_DPICHANGED` sent synchronously by `UpdateLayeredWindow` crossing monitors)
//! is queued and delivered through a private posted message. Input that arrives while the
//! callback itself runs (a modal loop such as a context menu) is delivered after it returns.
//! A panic in the callback aborts the process (it unwinds into an `extern "system"` frame).

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::ffi::c_void;
use std::rc::Rc;
use std::sync::OnceLock;

use windows::Win32::Foundation::{
    COLORREF, E_INVALIDARG, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, HBITMAP, HDC,
    HGDIOBJ, ScreenToClient, SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GWLP_USERDATA, GetWindowLongPtrW, HWND_TOPMOST,
    IDC_ARROW, IsWindowVisible, LoadCursorW, LoadIconW, MA_NOACTIVATE, PostMessageW,
    RegisterClassExW, SET_WINDOW_POS_FLAGS, SW_HIDE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_SHOWWINDOW, SetWindowLongPtrW, SetWindowPos, ShowWindow, ULW_ALPHA, UpdateLayeredWindow,
    WM_APP, WM_CAPTURECHANGED, WM_DPICHANGED, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN,
    WM_MBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_RBUTTONDOWN, WM_RBUTTONUP,
    WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{PCWSTR, w};

use super::window_manager::{last_os_error, os_error};
use crate::core::BgraFrame;
use crate::platform::{
    DockSurface, PhysicalRect, PlatformError, PlatformResult, PointerButton, SurfaceInput,
};

const CLASS_NAME: PCWSTR = w!("WinMcDock.Dock");
/// `1 ICON` in `assets/windows/windock.rc`.
const APP_ICON_ID: usize = 1;
/// Private message: deliver input queued while a `DockWindow` method was in an OS call.
const WM_FLUSH_INPUT: u32 = WM_APP + 1;
/// MK_LBUTTON | MK_RBUTTON | MK_MBUTTON (wParam key state of mouse messages).
const MK_BUTTONS: usize = 0x0001 | 0x0002 | 0x0010;
const DEFAULT_DPI: u32 = 96;

/// The Dock's layered window. Not `Send`: create, use and drop it on the UI thread.
pub struct DockWindow {
    hwnd: HWND,
    shared: Rc<Shared>,
    surface: Option<Surface>,
    presented: bool,
    visible: bool,
    suppressed: bool,
    /// Explorer drops (RF-009); revoked before the window is destroyed.
    drop_target: Option<super::drop_target::Registration>,
}

impl DockWindow {
    /// Creates the window hidden; it appears on the first successful `present` (unless
    /// `set_visible(false)` was called). `on_input` receives physical pixels relative to the
    /// window's top-left corner.
    pub fn create(on_input: impl FnMut(SurfaceInput) + 'static) -> PlatformResult<DockWindow> {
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
        .map_err(|e| {
            tracing::error!(error = %e, "CreateWindowExW failed for the Dock window");
            os_error("CreateWindowExW", &e)
        })?;

        let shared = Rc::new(Shared::new(Box::new(on_input)));
        let raw = Rc::into_raw(Rc::clone(&shared));
        // SAFETY: `hwnd` is ours. The slot holds one strong `Rc` reference, taken back in
        // `Drop` after the slot is cleared; `shared_of` only borrows it through a fresh clone.
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw as isize) };
        Ok(DockWindow {
            hwnd,
            shared,
            surface: None,
            presented: false,
            visible: true,
            suppressed: false,
            drop_target: None,
        })
    }

    /// Accepts `.exe`, `.lnk` and Start menu apps dragged from Explorer, and files dropped on
    /// the Lixeira (`trash`); `on_drop` gets client pixels. Needs OLE on this (UI) thread;
    /// fails if the thread is in an MTA.
    pub fn enable_drop(
        &mut self,
        trash: super::drop_target::TrashZone,
        on_drop: impl FnMut(super::drop_target::DropInput) + Send + 'static,
    ) -> PlatformResult<()> {
        self.drop_target = Some(super::drop_target::Registration::register(
            self.hwnd, trash, on_drop,
        )?);
        Ok(())
    }

    /// Puts the window back on top of the topmost band, without activating, moving or resizing.
    /// Call after `ExplorerRestarted` or when a fullscreen app goes away.
    pub fn reassert_topmost(&self) {
        if let Err(e) = self.set_topmost(SWP_NOMOVE | SWP_NOSIZE) {
            tracing::warn!(error = %e, "could not reassert the Dock as topmost");
        }
    }

    /// Window handle, for UI Automation and the focus-mode hotkeys (ADR-022).
    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    /// Effective DPI of the monitor the window is on; 96 = 100%.
    pub fn monitor_dpi(&self) -> u32 {
        // SAFETY: `hwnd` is a live window owned by this thread.
        match unsafe { GetDpiForWindow(self.hwnd) } {
            0 => DEFAULT_DPI,
            dpi => dpi,
        }
    }

    /// Hides the window while a fullscreen app owns the monitor, without destroying it or
    /// losing `set_visible`. Detection lives elsewhere.
    pub fn set_fullscreen_suppressed(&mut self, on: bool) {
        self.suppressed = on;
        if let Err(e) = self.apply_visibility() {
            tracing::warn!(error = %e, suppressed = on, "could not apply fullscreen suppression");
        }
    }

    fn apply_visibility(&self) -> PlatformResult<()> {
        let want = self.visible && !self.suppressed && self.presented;
        // SAFETY: `hwnd` is a live window owned by this thread.
        if want == unsafe { IsWindowVisible(self.hwnd) }.as_bool() {
            return Ok(());
        }
        if want {
            self.set_topmost(SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW)
        } else {
            // SAFETY: as above. The return value is the previous visibility, not an error.
            let _ = self
                .shared
                .os_call(|| unsafe { ShowWindow(self.hwnd, SW_HIDE) });
            Ok(())
        }
    }

    fn set_topmost(&self, flags: SET_WINDOW_POS_FLAGS) -> PlatformResult<()> {
        // SAFETY: `hwnd` is a live window owned by this thread; NOACTIVATE keeps the user's
        // foreground untouched.
        self.shared
            .os_call(|| unsafe {
                SetWindowPos(
                    self.hwnd,
                    Some(HWND_TOPMOST),
                    0,
                    0,
                    0,
                    0,
                    flags | SWP_NOACTIVATE,
                )
            })
            .map_err(|e| os_error("SetWindowPos", &e))
    }
}

impl DockSurface for DockWindow {
    fn present(&mut self, frame: &BgraFrame, bounds: PhysicalRect) -> PlatformResult<()> {
        let size = validate_bounds(frame.width(), frame.height(), bounds)?;
        let surface = match self.surface.take() {
            Some(s) if s.size == size => s,
            old => {
                drop(old); // free the previous DIB before allocating the new one
                Surface::new(size)?
            }
        };
        let surface = self.surface.insert(surface);
        // Same layout on both sides (BGRA premultiplied, top-down, stride = width * 4), and
        // `BgraFrame` guarantees `pixels.len() == width * height * 4`.
        surface.pixels_mut().copy_from_slice(frame.pixels());

        let origin = POINT {
            x: bounds.x,
            y: bounds.y,
        };
        let extent = SIZE {
            cx: size.0,
            cy: size.1,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let (hwnd, dc) = (self.hwnd, surface.dc);
        // SAFETY: `dc` has the 32bpp DIB selected and stays alive for the call; every pointer
        // refers to a local that outlives it.
        self.shared
            .os_call(|| unsafe {
                UpdateLayeredWindow(
                    hwnd,
                    None,
                    Some(&origin),
                    Some(&extent),
                    Some(dc),
                    Some(&POINT::default()),
                    COLORREF(0),
                    Some(&blend),
                    ULW_ALPHA,
                )
            })
            .map_err(|e| {
                tracing::warn!(error = %e, ?bounds, "UpdateLayeredWindow failed");
                os_error("UpdateLayeredWindow", &e)
            })?;
        self.presented = true;
        self.apply_visibility()
    }

    fn set_visible(&mut self, visible: bool) -> PlatformResult<()> {
        self.visible = visible;
        self.apply_visibility()
    }
}

impl Drop for DockWindow {
    fn drop(&mut self) {
        self.drop_target = None;
        // SAFETY: clearing the slot first means no message sent during destruction reaches
        // the callback; the pointer taken back is the one stored by `create`.
        let raw = unsafe { SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0) } as *const Shared;
        // SAFETY: `hwnd` is ours and this type is `!Send`, so this is the creating thread.
        if let Err(e) = unsafe { DestroyWindow(self.hwnd) } {
            tracing::warn!(error = %e, "DestroyWindow failed for the Dock window");
        }
        if !raw.is_null() {
            // SAFETY: releases the strong reference created by `Rc::into_raw` in `create`.
            // A wndproc frame still on the stack holds its own clone, so this never frees
            // memory in use.
            drop(unsafe { Rc::from_raw(raw) });
        }
    }
}

// ---- state shared with the window procedure ----

/// Everything the window procedure touches. Only ever reached through `&Shared` (interior
/// mutability), never `&mut`, and no `RefCell` borrow is held across an OS call or the callback.
struct Shared {
    on_input: RefCell<Box<dyn FnMut(SurfaceInput)>>,
    pending: RefCell<VecDeque<SurfaceInput>>,
    /// > 0 while a `DockWindow` method is inside an OS call that may send messages back.
    busy: Cell<u32>,
    flush_posted: Cell<bool>,
    tracking_leave: Cell<bool>,
    /// Set around our own `ReleaseCapture`, whose `WM_CAPTURECHANGED` is not a capture loss.
    releasing_capture: Cell<bool>,
}

impl Shared {
    fn new(on_input: Box<dyn FnMut(SurfaceInput)>) -> Self {
        Self {
            on_input: RefCell::new(on_input),
            pending: RefCell::new(VecDeque::new()),
            busy: Cell::new(0),
            flush_posted: Cell::new(false),
            tracking_leave: Cell::new(false),
            releasing_capture: Cell::new(false),
        }
    }

    fn os_call<R>(&self, call: impl FnOnce() -> R) -> R {
        self.busy.set(self.busy.get() + 1);
        let result = call();
        self.busy.set(self.busy.get() - 1);
        result
    }

    /// Queues `input` and delivers it now when possible. Returns `true` when delivery was
    /// deferred and the caller must post `WM_FLUSH_INPUT` (at most one in flight).
    fn push(&self, input: SurfaceInput) -> bool {
        self.pending.borrow_mut().push_back(input);
        if self.busy.get() > 0 {
            return !self.flush_posted.replace(true);
        }
        self.drain();
        false
    }

    fn drain(&self) {
        // Already borrowed = we are nested inside the callback: its own `drain` loop below
        // picks this input up once the callback returns.
        let Ok(mut on_input) = self.on_input.try_borrow_mut() else {
            return;
        };
        loop {
            let next = self.pending.borrow_mut().pop_front();
            let Some(input) = next else { break };
            on_input(input);
        }
    }
}

/// Returns an owned handle to the window's `Shared`, or `None` before `create` stored it or
/// after `Drop` cleared it.
///
/// # Safety
/// Must run on the window's thread with a `hwnd` of our class.
unsafe fn shared_of(hwnd: HWND) -> Option<Rc<Shared>> {
    // SAFETY: GWLP_USERDATA of our class is either 0 or a pointer from `Rc::into_raw` whose
    // reference is released only in `Drop`, after the slot is zeroed, on this same thread.
    // Taking our own count keeps it alive even if the callback drops the `DockWindow`.
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Shared;
        if ptr.is_null() {
            return None;
        }
        Rc::increment_strong_count(ptr);
        Some(Rc::from_raw(ptr))
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // UIA root (WM_GETOBJECT) and keyboard focus mode (WM_HOTKEY), main Dock only (ADR-022).
    if let Some(r) = super::uia::on_message(hwnd, msg, wp, lp) {
        return r;
    }
    if msg == WM_MOUSEACTIVATE {
        return LRESULT(MA_NOACTIVATE as isize);
    }
    // SAFETY: called by the system on the window's thread for a window of our class.
    let Some(shared) = (unsafe { shared_of(hwnd) }) else {
        // SAFETY: default handling with the exact arguments we received.
        return unsafe { DefWindowProcW(hwnd, msg, wp, lp) };
    };
    if msg == WM_FLUSH_INPUT {
        shared.flush_posted.set(false);
        shared.drain();
        return LRESULT(0);
    }
    match translate(hwnd, &shared, msg, wp, lp) {
        Some(input) => {
            if shared.push(input) {
                // SAFETY: posting to our own live window.
                if let Err(e) =
                    unsafe { PostMessageW(Some(hwnd), WM_FLUSH_INPUT, WPARAM(0), LPARAM(0)) }
                {
                    shared.flush_posted.set(false);
                    tracing::warn!(error = %e, "could not post deferred Dock input; delivered on next input");
                }
            }
            LRESULT(0)
        }
        // SAFETY: default handling with the exact arguments we received.
        None => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

/// Maps a window message to surface input, performing the capture/tracking side effects.
/// `WM_DISPLAYCHANGE` and `WM_SETTINGCHANGE` fall through to `DefWindowProcW`: the platform
/// thread owns them.
fn translate(
    hwnd: HWND,
    shared: &Shared,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
) -> Option<SurfaceInput> {
    let (x, y) = lparam_point(lp);
    let button = || match msg {
        WM_LBUTTONDOWN | WM_LBUTTONUP => PointerButton::Left,
        WM_RBUTTONDOWN | WM_RBUTTONUP => PointerButton::Right,
        _ => PointerButton::Middle,
    };
    match msg {
        WM_MOUSEMOVE => {
            if !shared.tracking_leave.get() {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                // SAFETY: `tme` is a valid, correctly sized struct for our own window.
                match unsafe { TrackMouseEvent(&mut tme) } {
                    Ok(()) => shared.tracking_leave.set(true),
                    Err(e) => {
                        tracing::debug!(error = %e, "TrackMouseEvent failed; retried on next move")
                    }
                }
            }
            Some(SurfaceInput::Move { x, y })
        }
        WM_MOUSELEAVE => {
            shared.tracking_leave.set(false);
            Some(SurfaceInput::Leave)
        }
        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN => {
            // Keeps Move/Release flowing while dragging outside the window.
            // SAFETY: capturing to our own window; the return value is the previous owner.
            unsafe { SetCapture(hwnd) };
            Some(SurfaceInput::Press {
                button: button(),
                x,
                y,
            })
        }
        WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP => {
            if wp.0 & MK_BUTTONS == 0 {
                shared.releasing_capture.set(true);
                // SAFETY: releases a capture held by this thread (no-op error otherwise).
                if let Err(e) = unsafe { ReleaseCapture() } {
                    tracing::debug!(error = %e, "ReleaseCapture failed");
                }
                shared.releasing_capture.set(false);
            }
            Some(SurfaceInput::Release {
                button: button(),
                x,
                y,
            })
        }
        // Capture taken away mid-drag (Alt+Tab, another app): no Release will come.
        WM_CAPTURECHANGED if !shared.releasing_capture.get() && lp.0 != hwnd.0 as isize => {
            Some(SurfaceInput::Leave)
        }
        WM_MOUSEWHEEL => {
            let mut p = POINT { x, y };
            // SAFETY: valid window and point; on failure the screen point is a usable fallback.
            if !unsafe { ScreenToClient(hwnd, &mut p) }.as_bool() {
                tracing::debug!("ScreenToClient failed for a wheel event");
            }
            Some(SurfaceInput::Wheel {
                delta: wheel_delta(wp),
                x: p.x,
                y: p.y,
            })
        }
        // The suggested rect is ignored on purpose: the painter decides the size.
        WM_DPICHANGED => Some(SurfaceInput::DpiChanged {
            dpi: dpi_from_wparam(wp),
        }),
        _ => None,
    }
}

// ---- pure conversions ----

/// Signed client (or screen, for the wheel) coordinates packed in `lParam`. Values go negative
/// under capture and on monitors left of / above the primary.
fn lparam_point(lp: LPARAM) -> (i32, i32) {
    let x = (lp.0 & 0xFFFF) as u16 as i16;
    let y = ((lp.0 >> 16) & 0xFFFF) as u16 as i16;
    (i32::from(x), i32::from(y))
}

/// `GET_WHEEL_DELTA_WPARAM`: positive = away from the user, one notch = 120.
fn wheel_delta(wp: WPARAM) -> i32 {
    i32::from(((wp.0 >> 16) & 0xFFFF) as u16 as i16)
}

/// `WM_DPICHANGED` carries the new DPI in both words; X and Y are always equal on Windows.
fn dpi_from_wparam(wp: WPARAM) -> u32 {
    match (wp.0 & 0xFFFF) as u32 {
        0 => DEFAULT_DPI,
        dpi => dpi,
    }
}

/// `bounds` must match the frame size, which must be non-empty and fit GDI's `i32`.
fn validate_bounds(width: u32, height: u32, bounds: PhysicalRect) -> PlatformResult<(i32, i32)> {
    let size = (i32::try_from(width), i32::try_from(height));
    match size {
        (Ok(w), Ok(h)) if w > 0 && h > 0 && bounds.width == width && bounds.height == height => {
            Ok((w, h))
        }
        _ => {
            tracing::warn!(
                width,
                height,
                ?bounds,
                "rejected Dock frame: size mismatch or empty"
            );
            Err(PlatformError::Os {
                api: "DockSurface::present",
                code: E_INVALIDARG.0,
            })
        }
    }
}

// ---- GDI surface ----

/// Memory DC with a 32bpp top-down DIB section selected. Recreated only when the size changes.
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
                biHeight: -size.1, // negative = top row first, like `BgraFrame`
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
                let err = match other {
                    Err(e) => os_error("CreateDIBSection", &e),
                    Ok(b) => {
                        // SAFETY: deletes the bitmap we just created and never selected.
                        let _ = unsafe { DeleteObject(b.into()) };
                        last_os_error("CreateDIBSection")
                    }
                };
                // SAFETY: deletes the DC created above, which owns nothing yet.
                let _ = unsafe { DeleteDC(dc) };
                tracing::warn!(?size, "could not allocate the Dock DIB section");
                return Err(err);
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
        // SAFETY: a 32bpp DIB of `size` is `len` contiguous bytes (rows are already DWORD
        // aligned), valid until the bitmap is deleted in `Drop`; `&mut self` makes it unique.
        unsafe { std::slice::from_raw_parts_mut(self.bits, len) }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: deselect before deleting, so neither object is in use when freed.
        unsafe {
            SelectObject(self.dc, self.previous);
            if !DeleteObject(self.bitmap.into()).as_bool() {
                tracing::warn!("DeleteObject failed for the Dock DIB");
            }
            if !DeleteDC(self.dc).as_bool() {
                tracing::warn!("DeleteDC failed for the Dock surface");
            }
        }
    }
}

// ---- class registration ----

static CLASS: OnceLock<Result<(), i32>> = OnceLock::new();

fn register_class(hinstance: HINSTANCE) -> PlatformResult<()> {
    let registered = CLASS.get_or_init(|| {
        // Absent in test binaries (resources are linked into `windock.exe` only).
        // SAFETY: integer resource ID (MAKEINTRESOURCE) from our own module.
        let icon = unsafe { LoadIconW(Some(hinstance), PCWSTR(APP_ICON_ID as *const u16)) }
            .inspect_err(|e| tracing::debug!(error = %e, "app icon resource not found"))
            .unwrap_or_default();
        // SAFETY: system cursor, no module.
        let cursor = unsafe { LoadCursorW(None, IDC_ARROW) }.unwrap_or_default();
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: hinstance,
            hIcon: icon,
            hCursor: cursor,
            lpszClassName: CLASS_NAME,
            ..Default::default()
        };
        // SAFETY: `class` is fully initialized and its strings are static.
        if unsafe { RegisterClassExW(&class) } == 0 {
            // SAFETY: reads this thread's last-error value right after the failure.
            let code = unsafe { GetLastError() }.0 as i32;
            tracing::error!(code, "RegisterClassExW failed for the Dock window");
            Err(code)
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
    use std::cell::OnceCell;
    use std::rc::Weak;

    fn lp(x: i16, y: i16) -> LPARAM {
        LPARAM(((y as u16 as isize) << 16) | x as u16 as isize)
    }

    #[test]
    fn lparam_point_is_signed() {
        assert_eq!(lparam_point(lp(200, 40)), (200, 40));
        assert_eq!(lparam_point(lp(-5, -1920)), (-5, -1920));
    }

    #[test]
    fn wheel_delta_is_signed_high_word() {
        let wp = |d: i16, keys: usize| WPARAM(((d as u16 as usize) << 16) | keys);
        assert_eq!(wheel_delta(wp(120, 0)), 120);
        assert_eq!(wheel_delta(wp(-120, 0x0008)), -120);
        assert_eq!(wheel_delta(wp(-240, 0)), -240);
    }

    #[test]
    fn dpi_comes_from_low_word() {
        assert_eq!(dpi_from_wparam(WPARAM((144 << 16) | 144)), 144);
        assert_eq!(dpi_from_wparam(WPARAM(0)), DEFAULT_DPI);
    }

    #[test]
    fn bounds_must_match_frame() {
        let r = |width, height| PhysicalRect {
            x: -1920,
            y: 900,
            width,
            height,
        };
        assert_eq!(
            validate_bounds(930, 131, r(930, 131)).ok(),
            Some((930, 131))
        );
        assert!(validate_bounds(930, 131, r(931, 131)).is_err());
        assert!(validate_bounds(0, 0, r(0, 0)).is_err());
        let huge = i32::MAX as u32 + 1;
        assert!(validate_bounds(huge, 1, r(huge, 1)).is_err());
    }

    fn recording_shared() -> (Rc<Shared>, Rc<RefCell<Vec<SurfaceInput>>>) {
        let log = Rc::new(RefCell::new(Vec::new()));
        let me: Rc<OnceCell<Weak<Shared>>> = Rc::new(OnceCell::new());
        let (sink, weak) = (Rc::clone(&log), Rc::clone(&me));
        let shared = Rc::new(Shared::new(Box::new(move |input| {
            sink.borrow_mut().push(input);
            // Simulates a modal loop inside the callback delivering more input.
            if input == SurfaceInput::Leave
                && let Some(s) = weak.get().and_then(Weak::upgrade)
            {
                assert!(!s.push(SurfaceInput::Move { x: 1, y: 2 }));
            }
        })));
        let _ = me.set(Rc::downgrade(&shared));
        (shared, log)
    }

    #[test]
    fn input_inside_callback_is_delivered_after_it_in_order() {
        let (shared, log) = recording_shared();
        assert!(!shared.push(SurfaceInput::Leave));
        assert_eq!(
            *log.borrow(),
            vec![SurfaceInput::Leave, SurfaceInput::Move { x: 1, y: 2 }]
        );
    }

    #[test]
    fn input_during_os_call_is_deferred_with_one_flush() {
        let (shared, log) = recording_shared();
        let posts = shared.os_call(|| {
            [
                shared.push(SurfaceInput::DpiChanged { dpi: 144 }),
                shared.push(SurfaceInput::Leave),
            ]
        });
        assert_eq!(posts, [true, false]);
        assert!(log.borrow().is_empty());
        shared.flush_posted.set(false); // what WM_FLUSH_INPUT does
        shared.drain();
        assert_eq!(
            *log.borrow(),
            vec![
                SurfaceInput::DpiChanged { dpi: 144 },
                SurfaceInput::Leave,
                SurfaceInput::Move { x: 1, y: 2 }
            ]
        );
    }

    /// Manual check on the real desktop: `cargo test --lib dock_window -- --ignored --nocapture`.
    /// Shows a 400x80 then a 930x131 frame at the bottom of the primary work area for < 1 s.
    #[test]
    #[ignore = "manual: shows a real window on the desktop for about one second"]
    fn manual_layered_window_behaviour() {
        use std::time::{Duration, Instant};
        use windows::Win32::Foundation::RECT;
        use windows::Win32::System::Threading::{
            GR_GDIOBJECTS, GetCurrentProcess, GetGuiResources,
        };
        use windows::Win32::UI::HiDpi::{
            DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext,
        };
        use windows::Win32::UI::Input::KeyboardAndMouse::GetCapture;
        use windows::Win32::UI::WindowsAndMessaging::{
            DispatchMessageW, GetForegroundWindow, MSG, PM_REMOVE, PeekMessageW, SPI_GETWORKAREA,
            SystemParametersInfoW, TranslateMessage, WindowFromPoint,
        };

        fn pump(for_: Duration) {
            let end = Instant::now() + for_;
            let mut msg = MSG::default();
            loop {
                // SAFETY: standard message pump on the window's thread.
                unsafe {
                    while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
                if Instant::now() >= end {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        fn gdi() -> u32 {
            // SAFETY: pseudo-handle of the current process.
            unsafe { GetGuiResources(GetCurrentProcess(), GR_GDIOBJECTS) }
        }
        fn rounded(w: u32, h: u32, radius: f32) -> BgraFrame {
            let (a, rgb) = (170u32, [48u32, 36, 32]); // BGR
            let mut px = vec![0u8; (w * h * 4) as usize];
            for y in 0..h {
                for x in 0..w {
                    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                    let dx = fx - fx.clamp(radius, w as f32 - radius);
                    let dy = fy - fy.clamp(radius, h as f32 - radius);
                    if dx * dx + dy * dy <= radius * radius {
                        let i = ((y * w + x) * 4) as usize;
                        for c in 0..3 {
                            px[i + c] = (rgb[c] * a / 255) as u8;
                        }
                        px[i + 3] = a as u8;
                    }
                }
            }
            BgraFrame::new(w, h, px).expect("frame size")
        }

        // The test binary has no manifest; match windock.exe (PMv2) on this thread only.
        // SAFETY: thread-scoped setting on the test thread.
        unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let mut work = RECT::default();
        // SAFETY: SPI_GETWORKAREA writes one RECT.
        unsafe {
            SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                Some((&mut work as *mut RECT).cast()),
                Default::default(),
            )
        }
        .expect("work area");
        let at_bottom = |w: u32, h: u32| PhysicalRect {
            x: (work.left + work.right - w as i32) / 2,
            y: work.bottom - h as i32,
            width: w,
            height: h,
        };

        let events = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&events);
        let mut dock = DockWindow::create(move |i| sink.borrow_mut().push(i)).expect("create");
        let hwnd = dock.hwnd;
        let (small, small_rect) = (rounded(400, 80, 24.0), at_bottom(400, 80));
        let (big, big_rect) = (rounded(930, 131, 32.0), at_bottom(930, 131));

        let opened = Instant::now();
        dock.present(&small, small_rect).expect("first present");
        pump(Duration::from_millis(80));
        // SAFETY: plain queries.
        let (hit_inside, hit_corner) = unsafe {
            (
                WindowFromPoint(POINT {
                    x: small_rect.x + 200,
                    y: small_rect.y + 40,
                }),
                WindowFromPoint(POINT {
                    x: small_rect.x + 1,
                    y: small_rect.y + 1,
                }),
            )
        };

        // SAFETY: plain query.
        let fg_before = unsafe { GetForegroundWindow() };
        // SAFETY: posting synthetic mouse messages to our own window (no SendInput).
        unsafe {
            PostMessageW(Some(hwnd), WM_LBUTTONDOWN, WPARAM(0x0001), lp(200, 40))
                .expect("post down");
            PostMessageW(Some(hwnd), WM_LBUTTONUP, WPARAM(0), lp(200, 40)).expect("post up");
        }
        pump(Duration::from_millis(80));
        // SAFETY: plain queries.
        let (fg_after, capture_after) = unsafe { (GetForegroundWindow(), GetCapture()) };

        let dpi = dock.monitor_dpi();
        let mut times = Vec::with_capacity(120);
        for _ in 0..120 {
            let t = Instant::now();
            dock.present(&big, big_rect).expect("present 930x131");
            times.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        pump(Duration::from_millis(20));
        dock.set_visible(false).expect("hide");
        let visible_for = opened.elapsed();

        let gdi_before = gdi();
        let mut failures = 0;
        for i in 0..300 {
            let (f, r) = if i % 2 == 0 {
                (&small, small_rect)
            } else {
                (&big, big_rect)
            };
            failures += usize::from(dock.present(f, r).is_err());
        }
        let gdi_after = gdi();
        drop(dock);
        pump(Duration::from_millis(20));

        times.sort_by(f64::total_cmp);
        let mean = times.iter().sum::<f64>() / times.len() as f64;
        let p95 = times[times.len() * 95 / 100];
        let ev = events.borrow();
        let presses = ev
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    SurfaceInput::Press {
                        button: PointerButton::Left,
                        x: 200,
                        y: 40
                    }
                )
            })
            .count();
        let releases = ev
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    SurfaceInput::Release {
                        button: PointerButton::Left,
                        x: 200,
                        y: 40
                    }
                )
            })
            .count();
        println!(
            "DOCK_WINDOW dpi={dpi} profile={} visible_for={visible_for:?}\n\
             hit_inside_is_dock={} hit_alpha0_is_other={} (other={:?})\n\
             foreground_unchanged={} capture_released={} press={presses} release={releases} events={:?}\n\
             gdi_before={gdi_before} gdi_after={gdi_after} failures={failures}\n\
             present_930x131 n={} mean={mean:.3}ms p95={p95:.3}ms",
            if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            },
            hit_inside == hwnd,
            hit_corner != hwnd,
            hit_corner,
            fg_before == fg_after,
            capture_after != hwnd,
            *ev,
            times.len(),
        );
        assert_eq!(hit_inside, hwnd, "opaque pixel must hit the Dock");
        assert_ne!(hit_corner, hwnd, "alpha-0 pixel must click through");
        assert_eq!(
            fg_before, fg_after,
            "clicking the Dock must not change the foreground"
        );
        assert_ne!(
            capture_after, hwnd,
            "capture must be released after the button up"
        );
        assert_eq!((presses, releases), (1, 1));
        assert_eq!(gdi_before, gdi_after, "GDI objects leaked across resizes");
        assert_eq!(failures, 0);
    }
}
