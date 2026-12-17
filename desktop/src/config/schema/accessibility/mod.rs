//! `accessibility`: keyboard access to the Dock (ADR-022).

use serde::{Deserialize, Serialize};

/// Global shortcut that puts the keyboard focus on the Dock. Win+Alt+D is not offered:
/// Windows 11 uses it to show the date and time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DockHotkey {
    Off,
    #[default]
    WinShiftD,
    CtrlAltD,
    CtrlF3,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Accessibility {
    pub dock_hotkey: DockHotkey,
}
