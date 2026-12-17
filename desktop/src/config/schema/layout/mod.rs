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

/// Allowed ranges `(min, max)` in DIP, applied by `Config::sanitize` and mirrored by the Layout
/// page sliders. Wide on purpose: the bar can be made much smaller or larger (maintainer, 17/dez/2026).
impl Layout {
    pub const ICON_SIZE: (f32, f32) = (24.0, 64.0);
    pub const ICON_SPACING: (f32, f32) = (2.0, 16.0);
    /// Room above and below the icons, `(dock_height - icon_size) / 2`.
    pub const BAR_PADDING: (f32, f32) = (2.0, 16.0);
    pub const BOTTOM_MARGIN: (f32, f32) = (0.0, 24.0);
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
        c.layout.dock_height = 41.0;
        assert_eq!(c.sanitize(), ["layout.dock_height"]);
        assert_eq!(c.layout.dock_height, 44.0);
        c.layout.dock_height = 200.0;
        c.sanitize();
        assert_eq!(c.layout.dock_height, 72.0);
    }

    #[test]
    fn small_and_large_bars_are_kept() {
        for (icon, spacing, margin, height) in [(24.0, 2.0, 0.0, 28.0), (64.0, 16.0, 24.0, 96.0)] {
            let mut c = Config::default();
            c.layout.icon_size = icon;
            c.layout.icon_spacing = spacing;
            c.layout.bottom_margin = margin;
            c.layout.dock_height = height;
            assert!(c.sanitize().is_empty(), "{icon}");
        }
        let mut c = Config::default();
        c.layout.icon_size = 10.0;
        c.layout.icon_spacing = 40.0;
        c.layout.bottom_margin = -5.0;
        c.sanitize();
        assert_eq!(c.layout.icon_size, 24.0);
        assert_eq!(c.layout.icon_spacing, 16.0);
        assert_eq!(c.layout.bottom_margin, 0.0);
        // The default height (68) is above 24 + 2 x 16, so it lands on the padding ceiling.
        assert_eq!(c.layout.dock_height, 56.0);
    }
}
