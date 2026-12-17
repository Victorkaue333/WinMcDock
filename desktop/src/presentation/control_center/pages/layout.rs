//! Layout: icon size, spacing, bottom margin and "Folga da barra".

use super::super::ui::Settings;
use crate::config::Config;

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutPage {
    pub icon_size: f32,
    pub icon_spacing: f32,
    pub bottom_margin: f32,
    /// "Folga da barra", DIP above and below the icons: `(dock_height - icon_size) / 2`.
    pub bar_padding: f32,
}

impl LayoutPage {
    pub fn from_config(c: &Config) -> Self {
        Self {
            icon_size: c.layout.icon_size,
            icon_spacing: c.layout.icon_spacing,
            bottom_margin: c.layout.bottom_margin,
            bar_padding: (c.layout.dock_height - c.layout.icon_size) / 2.0,
        }
    }

    pub fn apply(&self, c: &mut Config) {
        c.layout.icon_size = self.icon_size;
        c.layout.icon_spacing = self.icon_spacing;
        c.layout.bottom_margin = self.bottom_margin;
        // `sanitize` keeps the padding inside `Layout::BAR_PADDING` for the clamped icon size.
        c.layout.dock_height = self.icon_size + 2.0 * self.bar_padding;
    }

    pub(crate) fn read(s: &Settings) -> Self {
        Self {
            icon_size: s.get_icon_size(),
            icon_spacing: s.get_icon_spacing(),
            bottom_margin: s.get_bottom_margin(),
            bar_padding: s.get_bar_padding(),
        }
    }

    pub(crate) fn write(&self, s: &Settings) {
        s.set_icon_size(self.icon_size);
        s.set_icon_spacing(self.icon_spacing);
        s.set_bottom_margin(self.bottom_margin);
        s.set_bar_padding(self.bar_padding);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::UiState;
    use crate::config::Config;

    #[test]
    fn bar_padding_sets_the_dock_height_and_is_clamped() {
        let base = Config::default();
        let mut s = UiState::from_config(&base);
        s.layout.bar_padding = 4.0;
        assert_eq!(s.apply(&base).layout.dock_height, 52.0);
        s.layout.icon_size = 40.0;
        s.layout.bar_padding = 16.0;
        assert_eq!(s.apply(&base).layout.dock_height, 72.0);
        s.layout.bar_padding = 1.0;
        assert_eq!(s.apply(&base).layout.dock_height, 48.0);
        s.layout.bar_padding = f32::NAN;
        assert_eq!(s.apply(&base).layout.dock_height, base.layout.dock_height);
    }
}
