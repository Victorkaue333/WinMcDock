//! `DisplayProvider`: monitors, work areas and per-monitor DPI.
//!
//! The process is Per-Monitor V2 via its manifest, so rects are physical pixels and
//! `GetDpiForMonitor` reports the real effective DPI.

use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    DISPLAY_DEVICEW, EnumDisplayDevicesW, EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR,
    MONITORINFO, MONITORINFOEXW,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE, GetForegroundWindow, GetShellWindow, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, IsZoomed, WS_CAPTION,
};
use windows::core::{BOOL, PCWSTR};

use super::WindowsPlatform;
use crate::platform::{
    DisplayProvider, MonitorId, MonitorInfo, PhysicalRect, PlatformError, PlatformResult,
};

/// A top-level window that could own a monitor in full screen: another process's, visible,
/// not minimized, not from the shell process (desktop, taskbar, Task View).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowProbe {
    pub hwnd: isize,
    pub rect: PhysicalRect,
    /// Maximized with a title bar: an ordinary maximized window, never full screen.
    pub framed_maximized: bool,
}

/// The foreground window, if it is a [`WindowProbe`] candidate.
pub fn foreground_probe() -> Option<WindowProbe> {
    // SAFETY: no arguments; a null handle is handled by `probe_window`.
    probe_window(unsafe { GetForegroundWindow() }.0 as isize)
}

/// `None` when `hwnd` is gone, hidden, minimized, ours, or the shell's.
pub fn probe_window(hwnd: isize) -> Option<WindowProbe> {
    let h = HWND(hwnd as *mut core::ffi::c_void);
    if h.is_invalid() {
        return None;
    }
    // SAFETY: plain queries on a window handle; a stale handle only makes them fail.
    unsafe {
        if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(h, Some(&mut pid));
        // The shell process also hosts Task View and Alt+Tab, which cover the monitor.
        let mut shell_pid = 0u32;
        GetWindowThreadProcessId(GetShellWindow(), Some(&mut shell_pid));
        if pid == 0 || pid == GetCurrentProcessId() || pid == shell_pid {
            return None;
        }
        let mut r = RECT::default();
        GetWindowRect(h, &mut r).ok()?;
        let style = GetWindowLongPtrW(h, GWL_STYLE) as u32;
        Some(WindowProbe {
            hwnd,
            rect: to_rect(r),
            framed_maximized: IsZoomed(h).as_bool() && style & WS_CAPTION.0 == WS_CAPTION.0,
        })
    }
}

/// `MONITORINFOF_PRIMARY`.
const PRIMARY_FLAG: u32 = 1;
const DEFAULT_DPI: u32 = 96;

impl DisplayProvider for WindowsPlatform {
    fn monitors(&self) -> PlatformResult<Vec<MonitorInfo>> {
        Ok(handles()?.into_iter().filter_map(monitor_info).collect())
    }
}

/// Each connected monitor's description as Windows reports it (`EnumDisplayDevicesW`), by
/// id; often generic ("Monitor PnP genérico"). Monitors without one are left out.
pub fn monitor_names() -> PlatformResult<Vec<(MonitorId, String)>> {
    Ok(handles()?
        .into_iter()
        .filter_map(|m| {
            let info = monitor_info_ex(m)?;
            let mut dd = DISPLAY_DEVICEW {
                cb: size_of::<DISPLAY_DEVICEW>() as u32,
                ..Default::default()
            };
            // SAFETY: `szDevice` is NUL-terminated (from GetMonitorInfoW) and `dd.cb` is set.
            let ok = unsafe { EnumDisplayDevicesW(PCWSTR(info.szDevice.as_ptr()), 0, &mut dd, 0) };
            let name = ok.as_bool().then(|| from_wide(&dd.DeviceString))?;
            (!name.is_empty()).then(|| (monitor_id(&info.szDevice), name))
        })
        .collect())
}

fn handles() -> PlatformResult<Vec<HMONITOR>> {
    let mut handles: Vec<HMONITOR> = Vec::new();
    // SAFETY: the callback only runs during this call and `handles` outlives it.
    let ok = unsafe {
        EnumDisplayMonitors(
            None,
            None,
            Some(collect_monitor),
            LPARAM(&mut handles as *mut Vec<HMONITOR> as isize),
        )
    };
    if !ok.as_bool() {
        tracing::warn!("EnumDisplayMonitors failed");
        return Err(PlatformError::Os {
            api: "EnumDisplayMonitors",
            code: 0,
        });
    }
    Ok(handles)
}

unsafe extern "system" fn collect_monitor(m: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    // SAFETY: `data` is the `&mut Vec<HMONITOR>` passed by `monitors`, alive for the whole
    // enumeration, which runs synchronously on this thread.
    let handles = unsafe { &mut *(data.0 as *mut Vec<HMONITOR>) };
    handles.push(m);
    true.into()
}

fn monitor_info_ex(m: HMONITOR) -> Option<MONITORINFOEXW> {
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    // SAFETY: `cbSize` announces the EX struct, so the call may fill `szDevice` too.
    if !unsafe { GetMonitorInfoW(m, &mut info as *mut MONITORINFOEXW as *mut MONITORINFO) }
        .as_bool()
    {
        tracing::warn!("GetMonitorInfoW failed; monitor skipped (likely just disconnected)");
        return None;
    }
    Some(info)
}

fn monitor_info(m: HMONITOR) -> Option<MonitorInfo> {
    let info = monitor_info_ex(m)?;
    let (mut dx, mut dy) = (0u32, 0u32);
    // SAFETY: valid monitor handle and out pointers.
    let dpi = match unsafe { GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) } {
        Ok(()) if dx > 0 => dx,
        other => {
            tracing::warn!(?other, "GetDpiForMonitor failed; assuming 96 DPI");
            DEFAULT_DPI
        }
    };
    let mi = info.monitorInfo;
    Some(MonitorInfo {
        id: monitor_id(&info.szDevice),
        bounds: to_rect(mi.rcMonitor),
        work_area: to_rect(mi.rcWork),
        dpi,
        is_primary: mi.dwFlags & PRIMARY_FLAG != 0,
    })
}

fn to_rect(r: RECT) -> PhysicalRect {
    PhysicalRect {
        x: r.left,
        y: r.top,
        width: r.right.saturating_sub(r.left).max(0) as u32,
        height: r.bottom.saturating_sub(r.top).max(0) as u32,
    }
}

fn from_wide(s: &[u16]) -> String {
    let len = s.iter().position(|&c| c == 0).unwrap_or(s.len());
    String::from_utf16_lossy(&s[..len]).trim().to_owned()
}

/// FNV-1a over the device name (`\\.\DISPLAY1`): fixed across runs, unlike `DefaultHasher`.
fn monitor_id(device: &[u16]) -> MonitorId {
    let len = device.iter().position(|&c| c == 0).unwrap_or(device.len());
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &c in &device[..len] {
        for b in c.to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    MonitorId(h)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wide(s: &str) -> [u16; 32] {
        let mut out = [0u16; 32];
        for (o, c) in out.iter_mut().zip(s.encode_utf16()) {
            *o = c;
        }
        out
    }

    #[test]
    fn id_is_stable_and_ignores_padding() {
        assert_eq!(
            monitor_id(&wide(r"\\.\DISPLAY1")),
            monitor_id(&wide(r"\\.\DISPLAY1"))
        );
        assert_ne!(
            monitor_id(&wide(r"\\.\DISPLAY1")),
            monitor_id(&wide(r"\\.\DISPLAY2"))
        );
    }

    #[test]
    fn rect_conversion_handles_negative_origin() {
        let r = to_rect(RECT {
            left: -1920,
            top: -10,
            right: 0,
            bottom: 1070,
        });
        assert_eq!(
            r,
            PhysicalRect {
                x: -1920,
                y: -10,
                width: 1920,
                height: 1080
            }
        );
        assert_eq!(
            to_rect(RECT {
                left: 5,
                top: 5,
                right: 0,
                bottom: 0
            })
            .width,
            0
        );
    }

    #[test]
    #[ignore = "real monitors; run with --ignored"]
    fn real_monitors() {
        let ms = WindowsPlatform.monitors().unwrap();
        for m in &ms {
            println!("monitor {m:?} scale {}", m.scale());
        }
        println!("names {:?}", monitor_names().unwrap());
        println!("foreground {:?}", foreground_probe());
        assert!(ms.iter().filter(|m| m.is_primary).count() == 1);
    }
}
