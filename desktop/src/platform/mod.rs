//! Platform abstraction layer (ADR-004): one small trait per OS area plus [`capabilities`].
//!
//! Adapters implement these traits and are selected at compile time by `application`
//! (static dispatch through generics; no `dyn` unless heterogeneity is real).
//! Native types (HWND, HICON, ...) never cross this boundary.
//!
//! Coordinates: everything here is in **physical pixels** in virtual-desktop space
//! (may be negative on secondary monitors). Design tokens and config are in **DIP**;
//! convert with `physical = dip * MonitorInfo::scale()`.

use thiserror::Error;

use crate::core::{AppId, BgraFrame, Capabilities, LaunchTarget, RgbaImage, WindowId, WindowInfo};

#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "linux")]
pub mod linux;

/// Typed failure of a platform call. The core decides the policy (retry, attention, ignore).
#[derive(Debug, Error)]
pub enum PlatformError {
    #[error("{feature} is not available on this platform")]
    Unavailable { feature: &'static str },
    #[error("target not found")]
    NotFound,
    #[error("the system denied {operation}")]
    Denied { operation: &'static str },
    #[error("{api} failed with code {code:#x}")]
    Os { api: &'static str, code: i32 },
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub type PlatformResult<T> = Result<T, PlatformError>;

/// Third-party top-level windows.
pub trait WindowManager {
    /// One-off enumeration of application windows (startup and reconciliation only).
    fn windows(&self) -> PlatformResult<Vec<WindowInfo>>;
    /// May be refused by foreground restrictions; reported as `Denied`.
    fn focus(&self, window: WindowId) -> PlatformResult<()>;
    fn minimize(&self, window: WindowId) -> PlatformResult<()>;
    fn restore(&self, window: WindowId) -> PlatformResult<()>;
    /// Polite close request (the app may prompt or refuse); never kills the process.
    fn request_close(&self, window: WindowId) -> PlatformResult<()>;
}

/// Starts applications. Blocking; call from a worker thread.
pub trait AppLauncher {
    fn launch(&self, target: &LaunchTarget) -> PlatformResult<()>;
}

/// Extracts the largest raw icon available, without normalization (ADR-015).
/// Blocking; call from a worker thread. `size_px` is the desired physical size.
pub trait IconSource {
    fn icon_for_app(&self, app_id: &AppId, size_px: u32) -> PlatformResult<RgbaImage>;
    fn icon_for_target(&self, target: &LaunchTarget, size_px: u32) -> PlatformResult<RgbaImage>;
}

/// An installed application found by the catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogEntry {
    pub name: String,
    pub target: LaunchTarget,
    pub app_id: AppId,
}

/// Discovery of installed applications. Blocking; call from a worker thread.
pub trait AppCatalog {
    fn installed_apps(&self) -> PlatformResult<Vec<CatalogEntry>>;
}

/// Rectangle in physical pixels, virtual-desktop coordinates (origin may be negative).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PhysicalRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Opaque monitor identity, stable while the monitor stays connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MonitorId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonitorInfo {
    pub id: MonitorId,
    pub bounds: PhysicalRect,
    /// Bounds minus the native taskbar and other app bars.
    pub work_area: PhysicalRect,
    /// Effective DPI; 96 = 100%.
    pub dpi: u32,
    pub is_primary: bool,
}

impl MonitorInfo {
    /// Physical pixels per DIP.
    pub fn scale(&self) -> f32 {
        self.dpi as f32 / 96.0
    }
}

pub trait DisplayProvider {
    fn monitors(&self) -> PlatformResult<Vec<MonitorInfo>>;
}

/// Default output device master volume.
pub trait SystemAudio {
    /// 0.0..=1.0
    fn volume(&self) -> PlatformResult<f32>;
    /// Values outside 0.0..=1.0 are clamped by the adapter.
    fn set_volume(&self, level: f32) -> PlatformResult<()>;
    fn is_muted(&self) -> PlatformResult<bool>;
    fn set_muted(&self, muted: bool) -> PlatformResult<()>;
}

/// Per-user start at logon (RF-014): opt-in and fully removable.
pub trait Autostart {
    fn is_enabled(&self) -> PlatformResult<bool>;
    fn set_enabled(&self, enabled: bool) -> PlatformResult<()>;
}

/// Pointer button on the Dock surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerButton {
    Left,
    Right,
    Middle,
}

/// Input received by the Dock surface. Coordinates are physical pixels relative to the
/// surface's top-left corner. Pixels with alpha 0 never receive input (click-through).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SurfaceInput {
    Move {
        x: i32,
        y: i32,
    },
    /// Pointer left the visible (non-transparent) part of the surface.
    Leave,
    Press {
        button: PointerButton,
        x: i32,
        y: i32,
    },
    Release {
        button: PointerButton,
        x: i32,
        y: i32,
    },
    /// Positive = away from the user; one notch = 120 (WHEEL_DELTA).
    Wheel {
        delta: i32,
        x: i32,
        y: i32,
    },
    /// The surface's monitor DPI changed; re-layout with `dpi / 96` scale.
    DpiChanged {
        dpi: u32,
    },
}

/// The Dock's own top-level surface: borderless, topmost, out of Alt+Tab and the taskbar,
/// never activated by a click, per-pixel alpha (ADR-010). Created by the adapter on the
/// UI thread; input arrives through the callback given at creation.
pub trait DockSurface {
    /// Replaces pixels and screen rectangle in one atomic update. `bounds` size must equal
    /// the frame size.
    fn present(&mut self, frame: &BgraFrame, bounds: PhysicalRect) -> PlatformResult<()>;
    fn set_visible(&mut self, visible: bool) -> PlatformResult<()>;
}

/// Same effect as the native "Show desktop" button (RF-025): first call shows the desktop,
/// the next one restores the windows. Windows: `IShellDispatch4::ToggleDesktop`.
pub trait DesktopToggle {
    fn toggle_desktop(&self) -> PlatformResult<()>;
}

/// Capabilities of the compiled-in adapter.
/// Blocking (COM queries); call it once, off the UI thread.
pub fn capabilities() -> Capabilities {
    #[cfg(target_os = "windows")]
    {
        windows::probe::probe()
    }
    #[cfg(not(target_os = "windows"))]
    {
        Capabilities::none("platform adapter not wired")
    }
}
