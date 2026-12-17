//! Aparência: preset, theme, background swatch, opacity and corners.

use super::super::mapping::{idx, pick};
use super::super::ui::Settings;
use crate::config::{Config, CornerRadiusMode, Preset, Rgba, Theme};

pub(crate) const GRAPHITE: Rgba = Rgba {
    r: 0x20,
    g: 0x24,
    b: 0x2A,
    a: 0xFF,
};
pub(crate) const SILVER: Rgba = Rgba {
    r: 0xD8,
    g: 0xDF,
    b: 0xE7,
    a: 0xFF,
};
pub(crate) const BRAND_BLUE: Rgba = Rgba {
    r: 0x00,
    g: 0x88,
    b: 0xF5,
    a: 0xFF,
};

/// Swatch index for `background`: 0 theme default, 1..=3 presets, -1 custom (kept as is).
const BACKGROUND_PRESETS: [Rgba; 3] = [GRAPHITE, SILVER, BRAND_BLUE];

pub(crate) const THEMES: [Theme; 3] = [Theme::Dark, Theme::Light, Theme::System];
pub(crate) const PRESETS: [Preset; 4] = [
    Preset::ModernGlass,
    Preset::ClassicFrosted,
    Preset::Minimal,
    Preset::Solid,
];
pub(crate) const RADIUS_MODES: [CornerRadiusMode; 2] =
    [CornerRadiusMode::Capsule, CornerRadiusMode::Fixed];

#[derive(Debug, Clone, PartialEq)]
pub struct AppearancePage {
    pub theme: i32,
    pub preset: i32,
    pub background: i32,
    /// Percent, 0..=100.
    pub opacity: f32,
    pub radius_mode: i32,
    pub corner_radius: f32,
}

impl AppearancePage {
    pub fn from_config(c: &Config) -> Self {
        let background = match c.appearance.background {
            None => 0,
            Some(rgba) => BACKGROUND_PRESETS
                .iter()
                .position(|p| *p == rgba)
                .map_or(-1, |i| i as i32 + 1),
        };
        Self {
            theme: idx(&THEMES, c.appearance.theme),
            preset: idx(&PRESETS, c.appearance.preset),
            background,
            opacity: c.appearance.opacity * 100.0,
            radius_mode: idx(&RADIUS_MODES, c.appearance.corner_radius_mode),
            corner_radius: c.appearance.corner_radius,
        }
    }

    pub fn apply(&self, c: &mut Config) {
        c.appearance.theme = pick(&THEMES, self.theme, c.appearance.theme);
        c.appearance.preset = pick(&PRESETS, self.preset, c.appearance.preset);
        c.appearance.background = match self.background {
            0 => None,
            i @ 1..=3 => Some(BACKGROUND_PRESETS[i as usize - 1]),
            _ => c.appearance.background,
        };
        c.appearance.opacity = self.opacity / 100.0;
        c.appearance.corner_radius_mode = pick(
            &RADIUS_MODES,
            self.radius_mode,
            c.appearance.corner_radius_mode,
        );
        c.appearance.corner_radius = self.corner_radius;
    }

    pub(crate) fn read(s: &Settings) -> Self {
        Self {
            theme: s.get_theme(),
            preset: s.get_preset(),
            background: s.get_background(),
            opacity: s.get_opacity(),
            radius_mode: s.get_radius_mode(),
            corner_radius: s.get_corner_radius(),
        }
    }

    pub(crate) fn write(&self, s: &Settings) {
        s.set_theme(self.theme);
        s.set_preset(self.preset);
        s.set_background(self.background);
        s.set_opacity(self.opacity);
        s.set_radius_mode(self.radius_mode);
        s.set_corner_radius(self.corner_radius);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::UiState;
    use super::*;

    #[test]
    fn custom_background_is_preserved() {
        let mut c = Config::default();
        let custom = Rgba {
            r: 1,
            g: 2,
            b: 3,
            a: 4,
        };
        c.appearance.background = Some(custom);
        let s = UiState::from_config(&c);
        assert_eq!(s.appearance.background, -1);
        assert_eq!(s.apply(&c).appearance.background, Some(custom));
    }
}
