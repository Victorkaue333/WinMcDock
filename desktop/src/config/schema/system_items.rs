//! `system_items`: Start, Search, Task View, Lixeira, chevron and gear on the Dock.

use serde::{Deserialize, Serialize};

/// System items shown on the Dock (Task View off by default: maintainer asked for it optional).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SystemItems {
    pub start: bool,
    pub search: bool,
    pub task_view: bool,
    /// Lixeira (Recycle Bin).
    pub trash: bool,
    /// "^" chevron left of the volume chip: opens the Windows hidden-icons flyout.
    pub tray_overflow: bool,
    /// Gear after the Lixeira that opens the Control Center.
    pub settings: bool,
}

impl Default for SystemItems {
    fn default() -> Self {
        Self {
            start: true,
            search: true,
            task_view: false,
            trash: true,
            tray_overflow: true,
            settings: true,
        }
    }
}
