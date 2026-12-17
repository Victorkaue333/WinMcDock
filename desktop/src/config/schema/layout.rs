//! `layout`: sizes and spacing in DIP (Layout page).

use serde::{Deserialize, Serialize};

/// All values in DIP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    pub dock_height: f32,
    pub icon_size: f32,
    pub icon_spacing: f32,
    pub padding: f32,
    pub bottom_margin: f32,
}

impl Layout {
    /// Range of the vertical room above and below the icons, `(dock_height - icon_size) / 2`.
    pub const BAR_PADDING: (f32, f32) = (4.0, 16.0);
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            dock_height: 68.0,
            icon_size: 44.0,
            icon_spacing: 8.0,
            padding: 12.0,
            bottom_margin: 10.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;

    #[test]
    fn bar_padding_follows_the_icon_size() {
        let mut c = Config::default();
        c.layout.icon_size = 40.0;
        c.layout.dock_height = 44.0;
        assert_eq!(c.sanitize(), ["layout.dock_height"]);
        assert_eq!(c.layout.dock_height, 48.0);
        c.layout.dock_height = 200.0;
        c.sanitize();
        assert_eq!(c.layout.dock_height, 72.0);
    }
}
