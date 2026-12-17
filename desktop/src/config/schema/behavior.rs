//! `behavior`: autostart, visibility and the "barra principal" (Geral and Sistema pages).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Behavior {
    pub autostart: bool,
    pub show_dock: bool,
    /// Show Desktop button after the clock (RF-025).
    pub show_desktop_button: bool,
    /// "Barra principal": hide the native taskbar and reserve the Dock's strip (RF-016, ADR-020).
    pub hide_native_taskbar: bool,
}

impl Default for Behavior {
    fn default() -> Self {
        Self {
            autostart: false,
            show_dock: true,
            show_desktop_button: true,
            hide_native_taskbar: false,
        }
    }
}
