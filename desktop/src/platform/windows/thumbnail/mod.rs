//! Window previews (RF-019, PoC-13): a per-pixel-alpha layered popup (the same technique as
//! `island_window.rs`) that hosts live DWM thumbnails of other apps' windows.
//!
//! DWM draws each thumbnail over our own pixels, so the chrome (titles, buttons) is painted
//! around the thumbnail rectangles, never under them. The card under a thumbnail is painted
//! opaque: alpha 0 would click through. Thumbnails exist only while the popup is visible;
//! `hide` unregisters all of them.

use std::cell::Cell;
use std::ffi::c_void;
use std::rc::Rc;
use std::sync::OnceLock;

use windows::Win32::Foundation::{
    COLORREF, E_INVALIDARG, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE,
    WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DWM_THUMBNAIL_PROPERTIES, DWM_TNP_OPACITY, DWM_TNP_RECTDESTINATION, DWM_TNP_VISIBLE,
    DwmQueryThumbnailSourceSize, DwmRegisterThumbnail, DwmUnregisterThumbnail,
    DwmUpdateThumbnailProperties,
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
    IDC_ARROW, IsWindow, LoadCursorW, MA_NOACTIVATE, RegisterClassExW, SW_HIDE, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SetWindowLongPtrW, SetWindowPos, ShowWindow, ULW_ALPHA,
    UpdateLayeredWindow, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WNDCLASSEXW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{PCWSTR, w};

use super::window_manager::{hwnd_of, last_os_error, os_error};
use crate::core::{BgraFrame, WindowId};
use crate::platform::{PhysicalRect, PlatformError, PlatformResult, PointerButton, SurfaceInput};

mod overlay;
pub use overlay::{ThumbOverlay, Thumbnails};

const CLASS_NAME: PCWSTR = w!("WinMcDock.Preview");

struct Shared {
    on_input: Box<dyn Fn(SurfaceInput)>,
    tracking_leave: Cell<bool>,
}

/// Not `Send`: create, use and drop it on the UI thread.
pub struct PreviewWindow {
    hwnd: HWND,
    surface: Option<Surface>,
    bounds: PhysicalRect,
    shown: bool,
    /// Registered thumbnails, by card; `None` = no live thumbnail (fallback card).
    thumbs: Vec<Option<isize>>,
}

impl PreviewWindow {
    /// Creates the popup hidden. `on_input` gets physical pixels relative to the popup.
    pub fn create(on_input: impl Fn(SurfaceInput) + 'static) -> PlatformResult<PreviewWindow> {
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
            tracking_leave: Cell::new(false),
        });
        // SAFETY: `hwnd` is ours. The slot holds one strong `Rc`, taken back in `Drop` after
        // the slot is cleared; `wndproc` only borrows it through its own clone.
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, Rc::into_raw(shared) as isize) };
        Ok(PreviewWindow {
            hwnd,
            surface: None,
            bounds: PhysicalRect::default(),
            shown: false,
            thumbs: Vec::new(),
        })
    }

    /// Replaces the registered thumbnails with one per window, in order. Returns each
    /// source's size in physical px, or `None` when it has no live thumbnail (gone or
    /// refused): the caller draws the fallback card for those. A minimized window keeps its
    /// last frame in DWM, at its restored size, like the taskbar's previews (measured).
    pub fn register(&mut self, windows: &[WindowId]) -> Vec<Option<(u32, u32)>> {
        self.unregister_all();
        let mut sizes = Vec::with_capacity(windows.len());
        for &id in windows {
            let (thumb, size) = self.register_one(id);
            self.thumbs.push(thumb);
            sizes.push(size);
        }
        sizes
    }

    fn register_one(&self, id: WindowId) -> (Option<isize>, Option<(u32, u32)>) {
        let source = hwnd_of(id);
        // SAFETY: read-only query that accepts any handle value.
        if !unsafe { IsWindow(Some(source)) }.as_bool() {
            return (None, None);
        }
        // SAFETY: destination is our live top-level window, source a live window checked above.
        let thumb = match unsafe { DwmRegisterThumbnail(self.hwnd, source) } {
            Ok(t) => t,
            Err(e) => {
                tracing::debug!(error = %e, "DwmRegisterThumbnail refused");
                return (None, None);
            }
        };
        // SAFETY: `thumb` was just registered and is not yet unregistered.
        match unsafe { DwmQueryThumbnailSourceSize(thumb) } {
            Ok(s) if s.cx > 0 && s.cy > 0 => (Some(thumb), Some((s.cx as u32, s.cy as u32))),
            other => {
                if let Err(e) = other {
                    tracing::debug!(error = %e, "DwmQueryThumbnailSourceSize failed");
                }
                // SAFETY: unregisters the handle registered above, exactly once.
                let _ = unsafe { DwmUnregisterThumbnail(thumb) };
                (None, None)
            }
        }
    }

    /// Places each registered thumbnail at its rectangle (popup-relative physical px) with
    /// `opacity`. `rects[i]` belongs to the i-th registered window; `None` hides it.
    pub fn place(&self, rects: &[Option<PhysicalRect>], opacity: u8) {
        for (thumb, rect) in self.thumbs.iter().zip(rects) {
            let Some(thumb) = *thumb else { continue };
            let r = rect.unwrap_or_default();
            let props = DWM_THUMBNAIL_PROPERTIES {
                dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE | DWM_TNP_OPACITY,
                rcDestination: RECT {
                    left: r.x,
                    top: r.y,
                    right: r.x + r.width as i32,
                    bottom: r.y + r.height as i32,
                },
                opacity,
                fVisible: rect.is_some().into(),
                ..Default::default()
            };
            // SAFETY: `thumb` is registered to our window; `props` outlives the call.
            if let Err(e) = unsafe { DwmUpdateThumbnailProperties(thumb, &props) } {
                tracing::debug!(error = %e, "DwmUpdateThumbnailProperties failed");
            }
        }
    }

    /// Replaces the popup's pixels and screen rectangle with `alpha` (0..=255) over the
    /// whole popup, and shows it without activation.
    pub fn present(
        &mut self,
        frame: &BgraFrame,
        bounds: PhysicalRect,
        alpha: u8,
    ) -> PlatformResult<()> {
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
                    api: "PreviewWindow::present",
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
        self.bounds = bounds;
        self.update_layer(alpha)?;
        if !self.shown {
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
        }
        Ok(())
    }

    /// Fade step: same pixels and place, new constant alpha.
    pub fn set_alpha(&mut self, alpha: u8) -> PlatformResult<()> {
        self.update_layer(alpha)
    }

    fn update_layer(&self, alpha: u8) -> PlatformResult<()> {
        let Some(surface) = &self.surface else {
            return Ok(());
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: alpha,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        // SAFETY: `dc` has the 32bpp DIB selected and outlives the call; pointers are locals.
        unsafe {
            UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&POINT {
                    x: self.bounds.x,
                    y: self.bounds.y,
                }),
                Some(&SIZE {
                    cx: surface.size.0,
                    cy: surface.size.1,
                }),
                Some(surface.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        }
        .map_err(|e| os_error("UpdateLayeredWindow", &e))
    }

    /// Hides the popup and unregisters every thumbnail (no DWM work while hidden).
    pub fn hide(&mut self) {
        self.unregister_all();
        if self.shown {
            self.shown = false;
            // SAFETY: our live window. The return value is the previous visibility.
            let _ = unsafe { ShowWindow(self.hwnd, SW_HIDE) };
        }
    }

    pub fn is_shown(&self) -> bool {
        self.shown
    }

    fn unregister_all(&mut self) {
        for thumb in self.thumbs.drain(..).flatten() {
            // SAFETY: each handle was registered by `register_one` and is dropped here once.
            if let Err(e) = unsafe { DwmUnregisterThumbnail(thumb) } {
                tracing::debug!(error = %e, "DwmUnregisterThumbnail failed");
            }
        }
    }
}

impl Drop for PreviewWindow {
    fn drop(&mut self) {
        self.unregister_all();
        // SAFETY: clearing the slot first keeps destruction messages away from the callback.
        let raw = unsafe { SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0) } as *const Shared;
        // SAFETY: `hwnd` is ours and this type is `!Send`, so this is the creating thread.
        if let Err(e) = unsafe { DestroyWindow(self.hwnd) } {
            tracing::warn!(error = %e, "DestroyWindow failed for the preview window");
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
    let input = shared.as_ref().and_then(|s| translate(hwnd, s, msg, lp));
    if let (Some(s), Some(i)) = (&shared, input) {
        (s.on_input)(i);
    }
    // SAFETY: default handling with the exact arguments we received.
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

fn translate(hwnd: HWND, s: &Shared, msg: u32, lp: LPARAM) -> Option<SurfaceInput> {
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
    use crate::platform::WindowManager;
    use crate::platform::windows::WindowsPlatform;
    use std::time::{Duration, Instant};
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetForegroundWindow, MSG, PM_REMOVE, PeekMessageW, TranslateMessage,
    };

    /// Window class of `hwnd` (never its title: titles are user data).
    fn class_of(hwnd: HWND) -> String {
        use windows::Win32::UI::WindowsAndMessaging::GetClassNameW;
        let mut buf = [0u16; 128];
        // SAFETY: `buf` outlives the call; any handle value is accepted.
        let n = unsafe { GetClassNameW(hwnd, &mut buf) };
        String::from_utf16_lossy(&buf[..n.max(0) as usize])
    }

    /// Process CPU time (user + kernel).
    fn cpu_time() -> Duration {
        use windows::Win32::Foundation::FILETIME;
        use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
        let (mut c, mut e, mut k, mut u) = Default::default();
        // SAFETY: pseudo-handle of this process; out-params are valid locals.
        unsafe { GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u) }.unwrap();
        let t = |f: FILETIME| (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime);
        Duration::from_nanos((t(k) + t(u)) * 100)
    }

    /// Working set in KiB.
    fn working_set_kib() -> usize {
        use windows::Win32::System::ProcessStatus::{
            GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
        };
        use windows::Win32::System::Threading::GetCurrentProcess;
        let mut m = PROCESS_MEMORY_COUNTERS::default();
        // SAFETY: cb matches the struct passed; pseudo-handle of this process.
        unsafe {
            GetProcessMemoryInfo(
                GetCurrentProcess(),
                &mut m,
                size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
            )
        }
        .unwrap();
        m.WorkingSetSize / 1024
    }

    fn unix_ms() -> u128 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis())
    }

    fn pump_for(d: Duration) {
        let end = Instant::now() + d;
        let mut msg = MSG::default();
        while Instant::now() < end {
            // SAFETY: standard message pump on this thread; `msg` outlives each call.
            unsafe {
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            std::thread::sleep(Duration::from_millis(15));
        }
    }

    /// Opaque dark frame with a lighter band where the thumbnail goes, so a missing
    /// thumbnail is visible in the screenshot.
    fn frame(w: u32, h: u32, hole: PhysicalRect) -> BgraFrame {
        let mut px = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let inside = x >= hole.x
                    && x < hole.x + hole.width as i32
                    && y >= hole.y
                    && y < hole.y + hole.height as i32;
                let v = if inside { 90 } else { 24 };
                px.extend_from_slice(&[v, v, v, 255]);
            }
        }
        BgraFrame::new(w, h, px).expect("frame size")
    }

    /// Which tracked windows get a live thumbnail, on the hidden popup (nothing is shown).
    /// Prints class, exe and the result; never titles.
    #[test]
    #[ignore = "reads this PC's windows; run with --ignored"]
    fn register_every_tracked_window() {
        let mut win = PreviewWindow::create(|_| {}).expect("popup");
        for w in WindowsPlatform.windows().expect("window list") {
            let size = win.register(&[w.id])[0];
            // SAFETY: our hidden popup and a live window; unregistered right after the query.
            let raw = unsafe {
                DwmRegisterThumbnail(win.hwnd, hwnd_of(w.id)).map(|t| {
                    let s = DwmQueryThumbnailSourceSize(t).map(|s| (s.cx, s.cy));
                    let _ = DwmUnregisterThumbnail(t);
                    s
                })
            };
            println!(
                "{:<40} min={} exe={:?} -> {size:?} raw={raw:?}",
                class_of(hwnd_of(w.id)),
                w.is_minimized,
                w.exe
                    .as_ref()
                    .map(|e| e.as_str().rsplit('\\').next().unwrap_or(""))
            );
        }
        win.hide();
    }

    /// Does DWM draw a minimized window's last frame? Our popup shows its thumbnail for well
    /// under a second; only the share of non-background pixels is printed, no image is kept.
    #[test]
    #[ignore = "opens a real popup on the desktop"]
    fn minimized_window_thumbnail_has_content() {
        let mut win = PreviewWindow::create(|_| {}).expect("popup");
        for source in WindowsPlatform.windows().expect("window list") {
            if source.is_minimized {
                let size = win.register(&[source.id])[0];
                println!(
                    "minimized {} {size:?}: {}",
                    class_of(hwnd_of(source.id)),
                    measure_box(&mut win)
                );
            }
        }
    }

    /// Shows `win` with its first registered thumbnail at a fixed spot and returns the share
    /// of the thumbnail box that is content, black or background, and its colour count.
    fn measure_box(win: &mut PreviewWindow) -> String {
        let hole = PhysicalRect {
            x: 12,
            y: 12,
            width: 336,
            height: 174,
        };
        let bounds = PhysicalRect {
            x: 40,
            y: 40,
            width: 360,
            height: 200,
        };
        win.present(&frame(360, 200, hole), bounds, 255)
            .expect("present");
        win.place(&[Some(hole)], 255);
        pump_for(Duration::from_millis(250));
        let script = format!(
            "Add-Type -AssemblyName System.Drawing; $b=New-Object System.Drawing.Bitmap {w},{h}; \
             $g=[System.Drawing.Graphics]::FromImage($b); $g.CopyFromScreen({x},{y},0,0,$b.Size); \
             $n=0; $k=0; $c=@{{}}; for($i=0;$i -lt {w};$i+=2){{for($j=0;$j -lt {h};$j+=2){{ \
             $p=$b.GetPixel($i,$j); $c[[int]($p.R/16)*256+[int]($p.G/16)*16+[int]($p.B/16)]=1; \
             if($p.R+$p.G+$p.B -lt 30){{$k++}} \
             elseif([Math]::Abs($p.R-90)+[Math]::Abs($p.G-90)+[Math]::Abs($p.B-90) -gt 12){{$n++}}}}}}; \
             $t=({w}/2)*({h}/2); 'content ' + [Math]::Round(100*$n/$t,1) + '% black ' + \
             [Math]::Round(100*$k/$t,1) + '% colours ' + $c.Count",
            w = hole.width,
            h = hole.height,
            x = bounds.x + hole.x,
            y = bounds.y + hole.y
        );
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: no console window may appear on the maintainer's desktop.
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .creation_flags(0x0800_0000)
            .output()
            .expect("powershell");
        win.hide();
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    }

    /// PoC-13: a live thumbnail of a visible window in our layered popup, shown ~2 s without
    /// taking focus. Screenshot goes to `WINMCDOCK_SHOT_DIR` when set.
    /// Run: `cargo test --lib thumbnail -- --ignored --nocapture`.
    #[test]
    #[ignore = "opens a real popup on the desktop"]
    fn live_thumbnail_in_layered_popup() {
        let source = WindowsPlatform
            .windows()
            .expect("window list")
            .into_iter()
            .find(|w| !w.is_minimized)
            .expect("one visible app window");
        // SAFETY: plain query.
        let fg_before = unsafe { GetForegroundWindow() };
        let ws_start = working_set_kib();
        let mut win = PreviewWindow::create(|_| {}).expect("popup");
        let sizes = win.register(&[source.id]);
        let (sw, sh) = sizes[0].expect("live thumbnail registered");
        let (w, h) = (360u32, 240u32);
        let k = (336.0 / sw as f32).min(216.0 / sh as f32);
        let (tw, th) = ((sw as f32 * k) as u32, (sh as f32 * k) as u32);
        let hole = PhysicalRect {
            x: 12 + (336 - tw as i32) / 2,
            y: 12 + (216 - th as i32) / 2,
            width: tw,
            height: th,
        };
        let bounds = PhysicalRect {
            x: 40,
            y: 40,
            width: w,
            height: h,
        };
        win.present(&frame(w, h, hole), bounds, 255)
            .expect("present");
        win.place(&[Some(hole)], 255);
        println!("popup {bounds:?} thumbnail {hole:?} source {sw}x{sh}");
        pump_for(Duration::from_millis(200));
        // SAFETY: plain query.
        let fg_shown = unsafe { GetForegroundWindow() };
        assert_eq!(
            fg_before, fg_shown,
            "showing the popup must not move the foreground"
        );
        pump_for(Duration::from_millis(700));
        if let Ok(dir) = std::env::var("WINMCDOCK_SHOT_DIR") {
            let file = format!("{dir}\\layered.png");
            let script = format!(
                "Add-Type -AssemblyName System.Drawing; $b=New-Object System.Drawing.Bitmap {w},{h}; \
                 $g=[System.Drawing.Graphics]::FromImage($b); $g.CopyFromScreen({x},{y},0,0,$b.Size); \
                 $b.Save('{file}')",
                x = bounds.x,
                y = bounds.y
            );
            use std::os::windows::process::CommandExt;
            // CREATE_NO_WINDOW: no console window may appear on the maintainer's desktop.
            let out = std::process::Command::new("powershell")
                .args(["-NoProfile", "-Command", &script])
                .creation_flags(0x0800_0000)
                .output()
                .expect("powershell");
            println!("screenshot {file}: {}", out.status);
        }
        pump_for(Duration::from_millis(1100));
        // SAFETY: plain query.
        let fg_after = unsafe { GetForegroundWindow() };
        // The user keeps working meanwhile: only the popup itself must never be in front.
        assert_ne!(
            fg_after, win.hwnd,
            "the popup must never take the foreground"
        );
        println!(
            "foreground unchanged over 2 s: {} (before {:?}, after {:?})",
            fg_before == fg_after,
            class_of(fg_before),
            class_of(fg_after)
        );
        let ws_shown = working_set_kib();
        if std::env::var_os("WINMCDOCK_PREVIEW_MEASURE").is_some() {
            // 10 s visible, then 10 s hidden; dwm.exe is sampled outside by timestamp.
            let (c0, t0) = (cpu_time(), unix_ms());
            pump_for(Duration::from_secs(10));
            let (c1, t1) = (cpu_time(), unix_ms());
            win.hide();
            pump_for(Duration::from_secs(10));
            let (c2, t2) = (cpu_time(), unix_ms());
            let pct = |c: Duration| c.as_secs_f64() / 10.0 * 100.0;
            println!(
                "visible {t0}..{t1} ms: cpu {:.3}% of one core; hidden {t1}..{t2} ms: cpu {:.3}%",
                pct(c1 - c0),
                pct(c2 - c1)
            );
        }
        win.hide();
        assert!(!win.is_shown());
        println!(
            "working set KiB: before {ws_start}, shown {ws_shown}, hidden {}",
            working_set_kib()
        );
    }
}
