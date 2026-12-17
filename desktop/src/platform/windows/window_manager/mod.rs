//! `WindowManager`: enumeration of app windows (filters tool, cloaked, owned) and focus/minimize/restore/close.
//!
//! The same filter decides what `events` reports, so the startup snapshot and the live
//! events agree on which windows are "app windows".

use std::ffi::c_void;

use tracing::debug;
use windows::Win32::Foundation::RECT;
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, HWND, LPARAM, PROPERTYKEY, RPC_E_CHANGED_MODE, WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DWMWA_TRANSITIONS_FORCEDISABLED,
    DwmGetWindowAttribute, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromRect,
};
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GA_ROOTOWNER, GW_OWNER, GWL_EXSTYLE, GWL_STYLE, GetAncestor, GetForegroundWindow,
    GetWindow, GetWindowLongPtrW, GetWindowPlacement, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, PostMessageW, SC_MINIMIZE,
    SW_RESTORE, SetForegroundWindow, ShowWindowAsync, WINDOWPLACEMENT, WM_CLOSE, WM_SYSCOMMAND,
    WPF_RESTORETOMAXIMIZED, WS_CHILD, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, GUID, PWSTR};

use super::WindowsPlatform;
use crate::core::{AppId, WindowId, WindowInfo};
use crate::platform::{PhysicalRect, PlatformError, PlatformResult, WindowManager};

// Defined here to avoid the `Win32_Storage_EnhancedStorage` feature for one constant (propkey.h).
pub(super) const PKEY_APP_USER_MODEL_ID: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
    pid: 5,
};

/// COM apartment for the current thread (STA, as the Shell requires). Tolerates a thread
/// already in COM: only uninitializes what it initialized.
pub(super) struct ComApartment {
    initialized: bool,
}

impl ComApartment {
    pub(super) fn enter() -> Self {
        // SAFETY: plain COM init on the calling thread; balanced by Drop when it succeeds.
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        if hr == RPC_E_CHANGED_MODE {
            debug!("thread already in an MTA; COM calls go through the existing apartment");
        }
        // S_OK and S_FALSE both take a reference that must be released.
        Self {
            initialized: hr.is_ok(),
        }
    }
}

impl Drop for ComApartment {
    fn drop(&mut self) {
        if self.initialized {
            // SAFETY: balances the successful CoInitializeEx of this same thread.
            unsafe { CoUninitialize() };
        }
    }
}

/// Maps a windows-rs error to the typed platform error.
pub(super) fn os_error(api: &'static str, e: &windows::core::Error) -> PlatformError {
    PlatformError::Os {
        api,
        code: e.code().0,
    }
}

/// Error from `GetLastError` after a Win32 call that returned a plain failure BOOL.
pub(super) fn last_os_error(api: &'static str) -> PlatformError {
    // SAFETY: reads the calling thread's last-error value.
    let code = unsafe { GetLastError() };
    PlatformError::Os {
        api,
        code: code.0 as i32,
    }
}

pub(super) fn window_id(hwnd: HWND) -> WindowId {
    WindowId(hwnd.0 as usize as u64)
}

pub(super) fn hwnd_of(id: WindowId) -> HWND {
    HWND(id.0 as usize as *mut c_void)
}

/// What the app-window filter looks at, read once per window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct WindowTraits {
    pub visible: bool,
    pub child: bool,
    pub ex_style: u32,
    pub has_owner: bool,
    pub cloaked: bool,
    pub has_title: bool,
    pub pid: u32,
}

/// Same rule as the native taskbar: visible, top-level, not a tool window, unowned unless it
/// opts in with `WS_EX_APPWINDOW`, not cloaked, titled, and not one of our own windows.
pub(super) fn is_app_window(t: &WindowTraits, exclude_pid: u32) -> bool {
    t.visible
        && !t.child
        && t.has_title
        && !t.cloaked
        && t.pid != exclude_pid
        && t.ex_style & WS_EX_TOOLWINDOW.0 == 0
        && (!t.has_owner || t.ex_style & WS_EX_APPWINDOW.0 != 0)
}

pub(super) fn traits_of(hwnd: HWND) -> Option<WindowTraits> {
    // SAFETY: all calls only read attributes of `hwnd`; a stale handle makes them fail,
    // which is handled (IsWindow first, then defaults).
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool() {
            return None;
        }
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        let has_owner = GetWindow(hwnd, GW_OWNER).is_ok_and(|h| !h.is_invalid());
        let mut cloaked = 0u32;
        let cloaked_ok = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast(),
            size_of::<u32>() as u32,
        )
        .is_ok();
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&raw mut pid));
        Some(WindowTraits {
            visible: IsWindowVisible(hwnd).as_bool(),
            child: style & WS_CHILD.0 != 0,
            ex_style,
            has_owner,
            cloaked: cloaked_ok && cloaked != 0,
            has_title: GetWindowTextLengthW(hwnd) > 0,
            pid,
        })
    }
}

/// AppUserModelID wins over the executable path: it is how the shell itself groups windows
/// (and the only identity of UWP windows hosted by ApplicationFrameHost.exe).
pub(super) fn app_id_from(aumid: Option<&str>, exe_path: Option<&str>) -> Option<AppId> {
    let non_empty = |s: &&str| !s.trim().is_empty();
    aumid
        .filter(non_empty)
        .map(AppId::from_app_user_model_id)
        .or_else(|| exe_path.filter(non_empty).map(AppId::from_executable_path))
}

/// Explicit AppUserModelID set on the window, if any. Needs COM on the calling thread.
fn window_aumid(hwnd: HWND) -> Option<String> {
    // SAFETY: `hwnd` is a window handle (stale handles make the call fail); the PROPVARIANT
    // is cleared and the allocated string freed with the allocator that produced them.
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(hwnd).ok()?;
        let mut value = store.GetValue(&PKEY_APP_USER_MODEL_ID).ok()?;
        let text = PropVariantToStringAlloc(&value);
        let _ = PropVariantClear(&mut value);
        let text = text.ok()?;
        let out = text.to_string().ok();
        CoTaskMemFree(Some(text.0 as *const c_void));
        out.filter(|s| !s.is_empty())
    }
}

// appmodel.h, kernel32; declared here to avoid the `Win32_Storage_Packaging_Appx` feature.
#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn GetApplicationUserModelId(
        process: windows::Win32::Foundation::HANDLE,
        length: *mut u32,
        id: PWSTR,
    ) -> i32;
}

/// AppUserModelID of a packaged process (Store/MSIX apps such as WhatsApp or Claude), which
/// the shell uses for windows that set none themselves. `None` for unpackaged processes.
fn process_aumid(pid: u32) -> Option<String> {
    // SAFETY: the process handle is closed before returning; `len` carries the buffer
    // capacity in and the written length (with the terminating null) out.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 256];
        let mut len = buf.len() as u32;
        let rc = GetApplicationUserModelId(process, &raw mut len, PWSTR(buf.as_mut_ptr()));
        let _ = CloseHandle(process);
        let len = (len as usize).min(buf.len()).saturating_sub(1);
        (rc == 0).then(|| String::from_utf16_lossy(&buf[..len]))
    }
}

fn process_image_path(pid: u32) -> Option<String> {
    // SAFETY: the process handle is closed before returning; the buffer outlives the call
    // and `len` carries its capacity in and the written length out.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &raw mut len,
        );
        let _ = CloseHandle(process);
        ok.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

fn window_title(hwnd: HWND) -> String {
    let mut buf = [0u16; 512];
    // SAFETY: the buffer is valid for its whole length during the call.
    let len = unsafe { GetWindowTextW(hwnd, &mut buf) };
    String::from_utf16_lossy(&buf[..len.max(0) as usize])
}

/// Full `WindowInfo` if `hwnd` is an app window under the filter, `None` otherwise.
/// Call on a thread with COM (see [`ComApartment`]).
pub(super) fn window_info(hwnd: HWND, exclude_pid: u32, foreground: HWND) -> Option<WindowInfo> {
    let traits = traits_of(hwnd)?;
    if !is_app_window(&traits, exclude_pid) {
        return None;
    }
    let aumid = window_aumid(hwnd).or_else(|| process_aumid(traits.pid));
    let exe = process_image_path(traits.pid);
    let Some(app_id) = app_id_from(aumid.as_deref(), exe.as_deref()) else {
        debug!(
            window = hwnd.0 as usize,
            "app window without identity skipped"
        );
        return None;
    };
    Some(WindowInfo {
        id: window_id(hwnd),
        app_id,
        title: window_title(hwnd),
        // SAFETY: read-only query on a window handle.
        is_minimized: unsafe { IsIconic(hwnd) }.as_bool(),
        is_foreground: hwnd == foreground,
        exe: exe.as_deref().map(AppId::from_executable_path),
    })
}

unsafe extern "system" fn collect_window(hwnd: HWND, lparam: LPARAM) -> BOOL {
    // SAFETY: `lparam` is the `&mut Vec<HWND>` passed by `top_level_windows`, alive for the
    // whole synchronous EnumWindows call.
    let list = unsafe { &mut *(lparam.0 as *mut Vec<HWND>) };
    list.push(hwnd);
    BOOL(1)
}

/// App windows in z-order, excluding windows of `exclude_pid`.
pub(super) fn app_windows(exclude_pid: u32) -> PlatformResult<Vec<WindowInfo>> {
    let _com = ComApartment::enter();
    let mut handles: Vec<HWND> = Vec::new();
    // SAFETY: the callback only pushes into `handles`, which outlives the call.
    unsafe { EnumWindows(Some(collect_window), LPARAM(&raw mut handles as isize)) }
        .map_err(|e| os_error("EnumWindows", &e))?;
    // SAFETY: read-only query.
    let foreground = unsafe { GetForegroundWindow() };
    Ok(handles
        .into_iter()
        .filter_map(|h| window_info(h, exclude_pid, foreground))
        .collect())
}

/// Which of `candidates` is in the foreground right now: the foreground window itself or the
/// root owner of it (an owned dialog of the app counts as the app). Read at click time, never
/// cached, because the Dock never takes the foreground.
pub fn foreground_among(candidates: &[WindowId]) -> Option<WindowId> {
    // SAFETY: read-only queries; a null or stale handle makes GetAncestor return null.
    let (fg, root) = unsafe {
        let fg = GetForegroundWindow();
        (fg, GetAncestor(fg, GA_ROOTOWNER))
    };
    let hit = [fg, root]
        .into_iter()
        .filter(|h| !h.is_invalid())
        .map(window_id)
        .find(|id| candidates.contains(id));
    debug!(
        foreground = fg.0 as usize,
        root_owner = root.0 as usize,
        candidates = candidates.len(),
        matched = ?hit,
        "foreground at click"
    );
    hit
}

/// Visible frame of a window on screen (without the invisible resize borders), physical px;
/// `None` while it is minimized or gone.
pub fn frame_bounds(window: WindowId) -> Option<PhysicalRect> {
    let hwnd = existing(window).ok()?;
    // SAFETY: read-only query on a live window.
    if unsafe { IsIconic(hwnd) }.as_bool() {
        return None;
    }
    let mut r = RECT::default();
    // SAFETY: `r` is a RECT, the size the attribute writes.
    unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&mut r as *mut RECT).cast(),
            size_of::<RECT>() as u32,
        )
    }
    .ok()?;
    physical(r)
}

/// Where a minimized window comes back on screen, physical px: its normal rectangle, or
/// the work area of its monitor when it restores maximized. Includes the invisible borders.
pub fn restore_bounds(window: WindowId) -> Option<PhysicalRect> {
    let hwnd = existing(window).ok()?;
    let mut p = WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        ..Default::default()
    };
    // SAFETY: `p` is sized and initialized as the API requires.
    unsafe { GetWindowPlacement(hwnd, &mut p) }.ok()?;
    let normal = p.rcNormalPosition;
    // SAFETY: plain monitor lookup; NEAREST never returns null.
    let monitor = unsafe { MonitorFromRect(&normal, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is sized as the API requires.
    unsafe { GetMonitorInfoW(monitor, &mut info) }.ok().ok()?;
    let (work, full) = (info.rcWork, info.rcMonitor);
    if p.flags.0 & WPF_RESTORETOMAXIMIZED.0 != 0 {
        return physical(work);
    }
    // rcNormalPosition is in workspace coordinates: offset by the work area's origin.
    let (dx, dy) = (work.left - full.left, work.top - full.top);
    physical(RECT {
        left: normal.left + dx,
        top: normal.top + dy,
        right: normal.right + dx,
        bottom: normal.bottom + dy,
    })
}

fn physical(r: RECT) -> Option<PhysicalRect> {
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    (w > 0 && h > 0).then_some(PhysicalRect {
        x: r.left,
        y: r.top,
        width: w as u32,
        height: h as u32,
    })
}

/// Turns Windows' own minimize/restore animation off (`true`) or back on for one window,
/// around a Dock-initiated minimize or restore that draws its own effect (PoC-22).
/// Documented DWM attribute; accepted for windows of other processes (S_OK in PoC-22).
pub fn set_transitions_disabled(window: WindowId, disabled: bool) -> PlatformResult<()> {
    let hwnd = existing(window)?;
    let value = BOOL::from(disabled);
    // SAFETY: `value` is a BOOL, the size the attribute reads, alive for the call.
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_TRANSITIONS_FORCEDISABLED,
            (&value as *const BOOL).cast(),
            size_of::<BOOL>() as u32,
        )
    }
    .map_err(|e| os_error("DwmSetWindowAttribute(TRANSITIONS_FORCEDISABLED)", &e))
}

pub(super) fn own_pid() -> u32 {
    // SAFETY: no preconditions.
    unsafe { GetCurrentProcessId() }
}

fn existing(window: WindowId) -> PlatformResult<HWND> {
    let hwnd = hwnd_of(window);
    // SAFETY: IsWindow accepts any value and only reports whether it names a window.
    if unsafe { IsWindow(Some(hwnd)) }.as_bool() {
        Ok(hwnd)
    } else {
        Err(PlatformError::NotFound)
    }
}

fn show_async(
    window: WindowId,
    cmd: windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD,
) -> PlatformResult<()> {
    let hwnd = existing(window)?;
    // SAFETY: posts a show request to a live window; it does not wait for the target thread.
    if unsafe { ShowWindowAsync(hwnd, cmd) }.as_bool() {
        Ok(())
    } else {
        Err(last_os_error("ShowWindowAsync"))
    }
}

impl WindowManager for WindowsPlatform {
    fn windows(&self) -> PlatformResult<Vec<WindowInfo>> {
        app_windows(own_pid())
    }

    fn focus(&self, window: WindowId) -> PlatformResult<()> {
        let hwnd = existing(window)?;
        // SAFETY: read-only query on a live window.
        if unsafe { IsIconic(hwnd) }.as_bool() {
            show_async(window, SW_RESTORE)?;
        }
        // No AttachThreadInput/SendInput tricks: the documented foreground rules decide (PoC-07).
        // SAFETY: plain foreground request on a live window.
        if unsafe { SetForegroundWindow(hwnd) }.as_bool() {
            Ok(())
        } else {
            Err(PlatformError::Denied { operation: "focus" })
        }
    }

    /// `SC_MINIMIZE` like the taskbar: some apps ignore `ShowWindow(SW_MINIMIZE)` from
    /// another process while they are in front.
    fn minimize(&self, window: WindowId) -> PlatformResult<()> {
        let hwnd = existing(window)?;
        // SAFETY: posts a system command (no pointers) to a live window.
        unsafe {
            PostMessageW(
                Some(hwnd),
                WM_SYSCOMMAND,
                WPARAM(SC_MINIMIZE as usize),
                LPARAM(0),
            )
        }
        .map_err(|e| os_error("PostMessageW(SC_MINIMIZE)", &e))
    }

    fn restore(&self, window: WindowId) -> PlatformResult<()> {
        show_async(window, SW_RESTORE)
    }

    fn request_close(&self, window: WindowId) -> PlatformResult<()> {
        let hwnd = existing(window)?;
        // SAFETY: posts WM_CLOSE (no pointers in the parameters) to a live window.
        unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) }
            .map_err(|e| os_error("PostMessageW(WM_CLOSE)", &e))
    }
}

#[cfg(test)]
pub(super) mod test_window {
    //! Throwaway top-level windows owned by the test process, shown without activation.

    use std::sync::mpsc;
    use std::thread::JoinHandle;

    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
        GetMessageW, MSG, PostQuitMessage, RegisterClassW, SW_SHOWNOACTIVATE, ShowWindow,
        TranslateMessage, WINDOW_EX_STYLE, WM_DESTROY, WNDCLASSW, WS_OVERLAPPEDWINDOW,
    };
    use windows::core::{HSTRING, w};

    unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        if msg == WM_DESTROY {
            // SAFETY: called on the window's own thread.
            unsafe { PostQuitMessage(0) };
            return LRESULT(0);
        }
        // SAFETY: default handling with the parameters we received.
        unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
    }

    pub struct TestWindow {
        pub hwnd: usize,
        pub thread: JoinHandle<()>,
    }

    impl TestWindow {
        /// Creates and shows (`SW_SHOWNOACTIVATE`) a titled window on its own message thread.
        /// Returns after `ShowWindow`, with the instant just before it.
        pub fn spawn(title: &str) -> (Self, std::time::Instant) {
            let (tx, rx) = mpsc::channel();
            let title = HSTRING::from(title);
            let thread = std::thread::spawn(move || unsafe {
                let inst = GetModuleHandleW(None).unwrap();
                let class = w!("WinMcDockTestWindow");
                let wc = WNDCLASSW {
                    lpfnWndProc: Some(proc),
                    hInstance: inst.into(),
                    lpszClassName: class,
                    ..Default::default()
                };
                RegisterClassW(&wc); // 0 when already registered by another test: fine
                let hwnd = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    class,
                    &title,
                    WS_OVERLAPPEDWINDOW,
                    CW_USEDEFAULT,
                    CW_USEDEFAULT,
                    320,
                    200,
                    None,
                    None,
                    Some(inst.into()),
                    None,
                )
                .unwrap();
                let before_show = std::time::Instant::now();
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                tx.send((hwnd.0 as usize, before_show)).unwrap();
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                let _ = DestroyWindow(hwnd);
            });
            let (hwnd, at) = rx.recv().unwrap();
            (Self { hwnd, thread }, at)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn unpackaged_process_has_no_app_user_model_id() {
        assert_eq!(process_aumid(own_pid()), None);
    }

    fn app_traits() -> WindowTraits {
        WindowTraits {
            visible: true,
            child: false,
            ex_style: 0,
            has_owner: false,
            cloaked: false,
            has_title: true,
            pid: 42,
        }
    }

    #[test]
    fn filter_accepts_plain_top_level_window() {
        assert!(is_app_window(&app_traits(), 7));
    }

    #[test]
    fn filter_rejects_each_non_app_trait() {
        let cases = [
            WindowTraits {
                visible: false,
                ..app_traits()
            },
            WindowTraits {
                child: true,
                ..app_traits()
            },
            WindowTraits {
                ex_style: WS_EX_TOOLWINDOW.0,
                ..app_traits()
            },
            WindowTraits {
                has_owner: true,
                ..app_traits()
            },
            WindowTraits {
                cloaked: true,
                ..app_traits()
            },
            WindowTraits {
                has_title: false,
                ..app_traits()
            },
        ];
        for t in cases {
            assert!(!is_app_window(&t, 7), "{t:?}");
        }
        assert!(
            !is_app_window(&app_traits(), 42),
            "own process must be excluded"
        );
    }

    #[test]
    fn owned_window_counts_only_with_appwindow() {
        let t = WindowTraits {
            has_owner: true,
            ex_style: WS_EX_APPWINDOW.0,
            ..app_traits()
        };
        assert!(is_app_window(&t, 7));
    }

    #[test]
    fn aumid_wins_over_executable_path() {
        let id = app_id_from(
            Some("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
            Some("C:\\Windows\\System32\\ApplicationFrameHost.exe"),
        );
        assert_eq!(
            id,
            Some(AppId::from_app_user_model_id(
                "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"
            ))
        );
    }

    #[test]
    fn empty_aumid_falls_back_to_path_and_none_without_both() {
        assert_eq!(
            app_id_from(Some("  "), Some("C:\\A\\B.EXE")),
            Some(AppId::from_executable_path("c:\\a\\b.exe"))
        );
        assert_eq!(app_id_from(None, None), None);
    }

    #[test]
    fn window_id_roundtrips_through_hwnd() {
        let id = WindowId(0x0012_34ab);
        assert_eq!(window_id(hwnd_of(id)), id);
    }

    fn wait_until(timeout: Duration, mut f: impl FnMut() -> bool) -> bool {
        let end = Instant::now() + timeout;
        while Instant::now() < end {
            if f() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    }

    /// Manual: `cargo test --lib window_manager -- --ignored`. Uses only a window it creates.
    #[test]
    #[ignore = "touches the real desktop"]
    fn integration_own_window_lifecycle() {
        let (win, _) = test_window::TestWindow::spawn("WinMcDock test window");
        let id = WindowId(win.hwnd as u64);
        let wm = WindowsPlatform;

        // Our own window is excluded with the real PID and included with a foreign one.
        let real = wm.windows().unwrap();
        assert!(real.iter().all(|w| w.id != id));
        let listed = app_windows(0).unwrap();
        let me = listed
            .iter()
            .find(|w| w.id == id)
            .expect("own window listed");
        assert_eq!(
            me.app_id,
            AppId::from_executable_path(&std::env::current_exe().unwrap().to_string_lossy())
        );

        wm.minimize(id).unwrap();
        assert!(wait_until(Duration::from_secs(2), || unsafe {
            IsIconic(hwnd_of(id))
        }
        .as_bool()));
        wm.restore(id).unwrap();
        assert!(wait_until(Duration::from_secs(2), || !unsafe {
            IsIconic(hwnd_of(id))
        }
        .as_bool()));
        let focus = wm.focus(id);
        eprintln!("focus on own window from test process: {focus:?}");
        assert!(matches!(focus, Ok(()) | Err(PlatformError::Denied { .. })));

        wm.request_close(id).unwrap();
        win.thread.join().unwrap();
        assert!(matches!(wm.request_close(id), Err(PlatformError::NotFound)));

        let apps: std::collections::BTreeSet<_> = real.iter().map(|w| w.app_id.clone()).collect();
        let by_aumid = real
            .iter()
            .filter(|w| !w.app_id.as_str().contains(":\\"))
            .count();
        let frame_host = real
            .iter()
            .filter(|w| w.app_id.as_str().ends_with("applicationframehost.exe"))
            .count();
        eprintln!(
            "windows() on real desktop: {} windows, {} distinct apps, {} by AUMID, {} left as ApplicationFrameHost",
            real.len(),
            apps.len(),
            by_aumid,
            frame_host
        );
    }
}
