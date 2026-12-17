//! Aparência: theme, Dock theme gallery, "Personalizar este tema" (accent, background,
//! opacity, border, glow, corners; the indicator row edits `windows`' fields) and the preset.

use std::rc::Rc;

use slint::{ComponentHandle, ModelRc, VecModel};

use super::super::mapping::{UiState, idx, pick};
use super::super::ui::{ControlCenterWindow, Settings, ThemeCard};
use super::super::{Shared, to_image};
use crate::config::{
    Appearance, Config, CornerRadiusMode, DockTheme, Indicators, Preset, Rgba, Theme,
};
use crate::presentation::dock_painter::paint_theme_card;
use crate::presentation::tokens::{DockTokens, ThemeSpec};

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

const fn rgb(r: u8, g: u8, b: u8) -> Rgba {
    Rgba { r, g, b, a: 0xFF }
}

/// Swatch index for `accent`: 0 the theme's, 1..=5 these (`Tokens.dock-blue`, `accent-*` in
/// tokens.slint), -1 custom (kept as is).
const ACCENT_SWATCHES: [Rgba; 5] = [
    BRAND_BLUE,
    rgb(0x14, 0xB8, 0xA6),
    rgb(0x8B, 0x5C, 0xF6),
    rgb(0xEC, 0x48, 0x99),
    rgb(0xF9, 0x73, 0x16),
];

fn swatch(all: &[Rgba], v: Option<Rgba>) -> i32 {
    match v {
        None => 0,
        Some(rgba) => all
            .iter()
            .position(|p| *p == rgba)
            .map_or(-1, |i| i as i32 + 1),
    }
}

fn unswatch(all: &[Rgba], i: i32, keep: Option<Rgba>) -> Option<Rgba> {
    match i {
        0 => None,
        i if i > 0 => all.get(i as usize - 1).copied().or(keep),
        _ => keep,
    }
}

/// -1 theme default, 0 off, 1 on.
fn tri(v: Option<bool>) -> i32 {
    v.map_or(-1, i32::from)
}

fn untri(i: i32) -> Option<bool> {
    (i >= 0).then_some(i == 1)
}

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
    pub dock_theme: i32,
    pub preset: i32,
    pub accent: i32,
    pub border: i32,
    pub glow: i32,
    pub background: i32,
    /// Percent, 0..=100.
    pub opacity: f32,
    pub radius_mode: i32,
    pub corner_radius: f32,
}

impl AppearancePage {
    pub fn from_config(c: &Config) -> Self {
        let a = &c.appearance;
        Self {
            theme: idx(&THEMES, a.theme),
            dock_theme: idx(&DockTheme::ALL, a.dock_theme),
            preset: idx(&PRESETS, a.preset),
            accent: swatch(&ACCENT_SWATCHES, a.accent),
            border: tri(a.border),
            glow: tri(a.glow),
            background: swatch(&BACKGROUND_PRESETS, a.background),
            opacity: c.appearance.opacity * 100.0,
            radius_mode: idx(&RADIUS_MODES, c.appearance.corner_radius_mode),
            corner_radius: c.appearance.corner_radius,
        }
    }

    pub fn apply(&self, c: &mut Config) {
        c.appearance.theme = pick(&THEMES, self.theme, c.appearance.theme);
        c.appearance.dock_theme = pick(&DockTheme::ALL, self.dock_theme, c.appearance.dock_theme);
        c.appearance.preset = pick(&PRESETS, self.preset, c.appearance.preset);
        c.appearance.accent = unswatch(&ACCENT_SWATCHES, self.accent, c.appearance.accent);
        c.appearance.border = untri(self.border);
        c.appearance.glow = untri(self.glow);
        c.appearance.background = unswatch(
            &BACKGROUND_PRESETS,
            self.background,
            c.appearance.background,
        );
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
            dock_theme: s.get_dock_theme(),
            preset: s.get_preset(),
            accent: s.get_accent(),
            border: s.get_border(),
            glow: s.get_glow(),
            background: s.get_background(),
            opacity: s.get_opacity(),
            radius_mode: s.get_radius_mode(),
            corner_radius: s.get_corner_radius(),
        }
    }

    pub(crate) fn write(&self, s: &Settings) {
        s.set_theme(self.theme);
        s.set_dock_theme(self.dock_theme);
        s.set_preset(self.preset);
        s.set_accent(self.accent);
        s.set_border(self.border);
        s.set_glow(self.glow);
        s.set_background(self.background);
        s.set_opacity(self.opacity);
        s.set_radius_mode(self.radius_mode);
        s.set_corner_radius(self.corner_radius);
    }
}

fn color(c: Rgba) -> slint::Color {
    slint::Color::from_argb_u8(c.a, c.r, c.g, c.b)
}

/// Gallery cards, drawn once per window: every named theme, and Padrão for each preset in
/// dark and light (Slint picks the one matching `Settings.preset` and the window theme).
/// Cards show the theme's own look; overrides only reach the live preview strip. Call after
/// `show()`, when the window knows its scale factor.
pub(crate) fn set_cards(window: &ControlCenterWindow) {
    let scale = window.window().scale_factor();
    let plain = Appearance::default();
    let image = |tokens: &DockTokens, wall| {
        paint_theme_card(tokens, wall, scale)
            .map(|img| to_image(&img))
            .unwrap_or_default()
    };
    let cards: Vec<ThemeCard> = DockTheme::ALL
        .iter()
        .map(|&t| {
            let spec = ThemeSpec::of(t, Preset::default(), true);
            let a = Appearance {
                dock_theme: t,
                ..plain.clone()
            };
            let tokens = DockTokens::for_theme(Theme::Dark, Preset::default(), &a);
            ThemeCard {
                image: match t {
                    DockTheme::Standard => slint::Image::default(),
                    _ => image(&tokens, spec.card_wall),
                },
                accent: color(spec.accent),
                border: spec.border_on,
                glow: spec.glow_on,
            }
        })
        .collect();
    let std: Vec<slint::Image> = PRESETS
        .iter()
        .flat_map(|&p| [Theme::Dark, Theme::Light].map(move |t| (p, t)))
        .map(|(p, t)| {
            let spec = ThemeSpec::preset(p, t == Theme::Dark);
            image(&DockTokens::for_theme(t, p, &plain), spec.card_wall)
        })
        .collect();
    let s = window.global::<Settings>();
    s.set_theme_cards(ModelRc::new(VecModel::from(cards)));
    s.set_std_cards(ModelRc::new(VecModel::from(std)));
}

pub(crate) fn connect(window: &ControlCenterWindow, shared: &Rc<Shared>) {
    let weak = window.as_weak();
    let s = shared.clone();
    window.global::<Settings>().on_restore_theme(move || {
        let Some(w) = weak.upgrade() else { return };
        let settings = w.global::<Settings>();
        let mut next = UiState::read(&settings).apply(&s.config.borrow());
        restore_overrides(&mut next);
        UiState::from_config(&next).write(&settings);
        s.emit_change(&w);
    });
}

/// "Restaurar este tema": every "Personalizar este tema" row back to its default.
fn restore_overrides(c: &mut Config) {
    c.appearance.reset_overrides();
    c.indicators = Indicators::default();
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

    #[test]
    fn theme_and_overrides_round_trip_and_restore() {
        let mut c = Config::default();
        c.appearance.dock_theme = DockTheme::Dusk;
        c.appearance.accent = Some(ACCENT_SWATCHES[2]);
        c.appearance.border = Some(false);
        c.appearance.glow = Some(true);
        c.appearance.opacity = 0.6;
        c.appearance.corner_radius_mode = CornerRadiusMode::Fixed;
        c.indicators.style = crate::config::IndicatorStyle::Line;
        let s = UiState::from_config(&c);
        assert_eq!(
            (s.appearance.dock_theme, s.appearance.accent),
            (DockTheme::ALL.len() as i32 - 2, 3)
        );
        assert_eq!((s.appearance.border, s.appearance.glow), (0, 1));
        let back = s.apply(&Config::default());
        assert_eq!(back.appearance, c.appearance);
        assert_eq!(back.indicators, c.indicators);

        let mut r = back.clone();
        restore_overrides(&mut r);
        assert_eq!(r.appearance.dock_theme, DockTheme::Dusk);
        assert_eq!(
            r.appearance,
            Appearance {
                dock_theme: DockTheme::Dusk,
                ..Appearance::default()
            }
        );
        assert_eq!(r.indicators, Indicators::default());
        // "Theme default" survives the UI trip as `None`, not a frozen copy of the default.
        let d = UiState::from_config(&r).apply(&back);
        assert_eq!((d.appearance.border, d.appearance.glow), (None, None));
    }
}
