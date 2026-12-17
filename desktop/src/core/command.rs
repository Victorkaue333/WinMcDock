//! User intents (UI → core) and observed platform facts (platform → core).

use super::app::{AppId, PinnedApp, RunningApp, WindowId, WindowInfo};
use super::dock::SystemControlKind;

/// A user intent. The core validates it and decides the platform effect.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    OpenStart,
    OpenSearch,
    /// Win+Tab (Task View).
    OpenTaskView,
    /// The Windows "Mostrar ícones ocultos" flyout (third-party tray icons).
    OpenTrayOverflow,
    OpenRecycleBin,
    /// Asks Windows to empty the Recycle Bin, with its own confirmation dialog.
    EmptyRecycleBin,
    /// Start the app; if it already has windows the core turns this into a focus.
    LaunchApp {
        app_id: AppId,
    },
    FocusApp {
        app_id: AppId,
    },
    /// Bring the next window of the app to the front.
    CycleWindows {
        app_id: AppId,
    },
    MinimizeWindow {
        window: WindowId,
    },
    RestoreWindow {
        window: WindowId,
    },
    /// Graceful close request, never a process kill (RF-008).
    CloseWindow {
        window: WindowId,
    },
    Pin(PinnedApp),
    /// Pins at `index` of the pinned list (drop from Explorer); past the end means last.
    PinAt {
        app: PinnedApp,
        index: usize,
    },
    Unpin {
        app_id: AppId,
    },
    /// Move a pinned app; indices into the pinned list.
    Reorder {
        from: usize,
        to: usize,
    },
    OpenControlCenter {
        control: Option<SystemControlKind>,
    },
    ToggleDockVisibility,
    /// Master volume in 0.0..=1.0.
    SetVolume(f32),
    ToggleMute,
    /// Show the desktop, or restore the windows on the second press (RF-025).
    ToggleDesktop,
    Quit,
}

/// A fact observed by the platform adapter.
#[derive(Debug, Clone, PartialEq)]
pub enum PlatformEvent {
    WindowCreated(WindowInfo),
    WindowDestroyed(WindowId),
    /// Title, minimized state or owner app changed.
    WindowChanged(WindowInfo),
    ForegroundChanged(Option<WindowId>),
    /// Full enumeration used at startup and after `ExplorerRestarted` to reconcile.
    RunningSnapshot(Vec<RunningApp>),
    MonitorsChanged,
    /// Effective DPI of the dock's monitor (96 = 100%).
    DpiChanged {
        dpi: u32,
    },
    /// Theme, accent, reduced-motion or other system setting changed.
    SettingsChanged,
    /// The shell was restarted (`TaskbarCreated`); state must be reconciled.
    ExplorerRestarted,
    PowerResumed,
    /// Master volume in 0.0..=1.0.
    VolumeChanged {
        level: f32,
        muted: bool,
    },
    /// Recycle Bin became empty or non-empty (also its first reading).
    RecycleBinChanged {
        full: bool,
    },
    /// Wall-clock minute boundary or system time/zone change; drives the clock without
    /// a high-frequency timer (RNF-017).
    ClockTick,
}
