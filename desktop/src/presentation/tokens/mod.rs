//! Dock design tokens (DESIGN.md sections 4, 5, 6, 10 and 14).
//!
//! PRELIMINARY: every value below is a working value inside the briefing's range, not an
//! approved size. They are all configurable and expressed in DIP; [`DockTokens::scaled`] turns
//! them into physical pixels. No other module hard-codes a size or a color.
//!
//! The glass is a tinted fallback: real backdrop blur does not exist yet (PoC-04), so the
//! material is only a translucent vertical gradient and is never presented as real glass.

mod themes;

pub use themes::{CARD_DOCK_BOTTOM, CARD_DOCK_HEIGHT, CARD_ICONS, CARD_SIZE, ThemeSpec};

use crate::config::{Appearance, CornerRadiusMode, Layout, Preset, Rgba, Theme};

/// Lengths in DIP (or physical px after [`DockTokens::scaled`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    pub dock_height: f32,
    pub icon_size: f32,
    pub icon_spacing: f32,
    pub padding: f32,
    pub border_width: f32,
    pub indicator_size: f32,
    pub indicator_active_width: f32,
    /// Distance from the capsule bottom to the indicator center.
    pub indicator_bottom_inset: f32,
    pub system_icon_size: f32,
    pub system_slot: f32,
    pub clock_width: f32,
    pub show_desktop_width: f32,
    pub divider_width: f32,
    /// Vertical inset of a divider from the capsule edges.
    pub divider_inset: f32,
    /// How far icons sit above the vertical center, leaving room for the indicator.
    pub icon_lift: f32,
    /// Blur-less shadow reach beyond the capsule. At most 6 DIP in total (with the offset).
    pub shadow_extent: f32,
    pub shadow_offset_y: f32,
    pub tooltip_font_size: f32,
    pub tooltip_pad_x: f32,
    pub tooltip_pad_y: f32,
    pub tooltip_gap: f32,
    pub clock_font_size: f32,
    pub focus_ring_width: f32,
    pub focus_ring_gap: f32,
    /// Volume HUD (RF-011): level bar length and thickness, symbol size.
    pub hud_bar_width: f32,
    pub hud_bar_height: f32,
    pub hud_icon_size: f32,
}

/// Space above the hovered icon for its name tooltip and the window-preview popup (one
/// token, so both sit at the same distance).
pub const TOOLTIP_GAP: f32 = 10.0;

impl Metrics {
    /// The 44 DIP icon / 68 DIP bar design every other size derives from.
    const DEFAULT: Self = Self {
        dock_height: 68.0,
        icon_size: 44.0,
        icon_spacing: 8.0,
        padding: 12.0,
        border_width: 1.0,
        indicator_size: 4.0,
        indicator_active_width: 12.0,
        indicator_bottom_inset: 7.0,
        system_icon_size: 16.0,
        system_slot: 28.0,
        clock_width: 84.0,
        show_desktop_width: 12.0,
        divider_width: 1.0,
        divider_inset: 16.0,
        icon_lift: 2.0,
        shadow_extent: 5.0,
        shadow_offset_y: 1.0,
        tooltip_font_size: 12.0,
        tooltip_pad_x: 10.0,
        tooltip_pad_y: 6.0,
        tooltip_gap: TOOLTIP_GAP,
        clock_font_size: 14.0,
        focus_ring_width: 2.0,
        focus_ring_gap: 2.0,
        hud_bar_width: 72.0,
        hud_bar_height: 4.0,
        hud_icon_size: 16.0,
    };

    fn scaled(&self, s: f32) -> Self {
        Self {
            dock_height: self.dock_height * s,
            icon_size: self.icon_size * s,
            icon_spacing: self.icon_spacing * s,
            padding: self.padding * s,
            border_width: self.border_width * s,
            indicator_size: self.indicator_size * s,
            indicator_active_width: self.indicator_active_width * s,
            indicator_bottom_inset: self.indicator_bottom_inset * s,
            system_icon_size: self.system_icon_size * s,
            system_slot: self.system_slot * s,
            clock_width: self.clock_width * s,
            show_desktop_width: self.show_desktop_width * s,
            divider_width: self.divider_width * s,
            divider_inset: self.divider_inset * s,
            icon_lift: self.icon_lift * s,
            shadow_extent: self.shadow_extent * s,
            shadow_offset_y: self.shadow_offset_y * s,
            tooltip_font_size: self.tooltip_font_size * s,
            tooltip_pad_x: self.tooltip_pad_x * s,
            tooltip_pad_y: self.tooltip_pad_y * s,
            tooltip_gap: self.tooltip_gap * s,
            clock_font_size: self.clock_font_size * s,
            focus_ring_width: self.focus_ring_width * s,
            focus_ring_gap: self.focus_ring_gap * s,
            hud_bar_width: self.hud_bar_width * s,
            hud_bar_height: self.hud_bar_height * s,
            hud_icon_size: self.hud_icon_size * s,
        }
    }
}

/// Colors (straight alpha), already resolved for theme, preset and user overrides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub capsule_top: Rgba,
    pub capsule_bottom: Rgba,
    /// Top highlight of the 1 DIP outline.
    pub border_top: Rgba,
    pub border_bottom: Rgba,
    pub shadow: Rgba,
    pub tile_fill: Rgba,
    pub tile_border: Rgba,
    pub hover_fill: Rgba,
    pub pressed_fill: Rgba,
    pub divider: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub glyph: Rgba,
    pub indicator_dot: Rgba,
    pub accent: Rgba,
    pub tooltip_bg: Rgba,
    pub tooltip_border: Rgba,
    pub tooltip_text: Rgba,
    pub focus_ring: Rgba,
    /// Start mark gradient (the system Start button's own blue), top to bottom.
    pub start_top: Rgba,
    pub start_bottom: Rgba,
    /// Empty part of the HUD level bar; the filled part uses `accent`.
    pub hud_track: Rgba,
    /// Outline of the focused-app pill when `accent` has < 3:1 contrast with the material.
    pub accent_outline: Option<Rgba>,
    /// Backing behind the system controls and the clock/date so text reaches 4.5:1 over any
    /// wallpaper (`presentation::contrast`); alpha 0 when the material alone is enough.
    pub text_scrim: Rgba,
    /// Backing behind glyphs, dividers and indicators for 3:1 over any wallpaper.
    pub glyph_scrim: Rgba,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DockTokens {
    pub metrics: Metrics,
    pub palette: Palette,
    pub preset: Preset,
    pub dark: bool,
    /// Theme draws a tile behind painter-drawn items (Start, Search, system controls).
    /// App icons arrive already styled (Native or Rounded) from the `icons` layer.
    pub tiles: bool,
    /// Material gradient runs left to right instead of top to bottom.
    pub fill_across: bool,
    /// `palette.shadow` is an outer glow: centred (no drop offset) instead of a shadow.
    pub glow: bool,
    pub radius_mode: CornerRadiusMode,
    /// DIP/px; used when `radius_mode` is `Fixed`.
    pub fixed_radius: f32,
    pub tile_radius_ratio: f32,
    /// Scale of an item while pressed (DESIGN section 6).
    pub pressed_scale: f32,
    /// Magnification ceiling used only to reserve headroom (1.0 = magnification off).
    pub max_scale: f32,
    /// Multiplier already applied to `scale`d lengths (1.0 in DIP).
    pub scale: f32,
}

const fn c(r: u8, g: u8, b: u8, a: u8) -> Rgba {
    Rgba { r, g, b, a }
}

fn with_alpha_factor(col: Rgba, k: f32) -> Rgba {
    Rgba {
        a: (col.a as f32 * k).round().clamp(0.0, 255.0) as u8,
        ..col
    }
}

impl DockTokens {
    /// `theme` must be resolved by the caller: `Theme::System` is treated as Dark here
    /// (Dark Glass is the priority theme). A named `appearance.dock_theme` brings its own
    /// backing and ignores `theme` and `preset`.
    pub fn for_theme(theme: Theme, preset: Preset, appearance: &Appearance) -> Self {
        let spec = ThemeSpec::of(
            appearance.dock_theme,
            preset,
            !matches!(theme, Theme::Light),
        );
        let mut metrics = Metrics::DEFAULT;
        metrics.border_width = spec.border_width;

        let mut p = palette(&spec);
        if !appearance.border.unwrap_or(spec.border_on) {
            p.border_top.a = 0;
            p.border_bottom.a = 0;
        }
        let glow = appearance.glow.unwrap_or(spec.glow_on);
        if glow {
            // The halo takes the user's accent when one is chosen, at the theme's strength.
            p.shadow = appearance.accent.map_or(spec.glow, |acc| Rgba {
                a: spec.glow.a,
                ..acc
            });
        }
        if let Some(bg) = appearance.background {
            p.capsule_top = bg;
            p.capsule_bottom = bg;
        }
        if let Some(acc) = appearance.accent {
            p.accent = acc;
            p.focus_ring = acc;
        }
        // Whole-dock opacity multiplier: material, outline and shadow only; content stays legible.
        let k = appearance.opacity.clamp(0.0, 1.0);
        for col in [
            &mut p.capsule_top,
            &mut p.capsule_bottom,
            &mut p.border_top,
            &mut p.border_bottom,
            &mut p.shadow,
        ] {
            *col = with_alpha_factor(*col, k);
        }
        // After opacity: foregrounds and backings follow the real, translucent material.
        super::contrast::adapt(&mut p, spec.tiles);

        Self {
            metrics,
            palette: p,
            preset,
            dark: spec.dark,
            tiles: spec.tiles,
            fill_across: spec.fill_across && appearance.background.is_none(),
            glow,
            radius_mode: appearance.corner_radius_mode,
            fixed_radius: appearance.corner_radius.clamp(0.0, 200.0),
            tile_radius_ratio: 0.22,
            pressed_scale: 0.94,
            max_scale: 1.6,
            scale: 1.0,
        }
    }

    /// Takes sizes from the user's layout config (DIP). Everything drawn around the icons
    /// (system controls and their chip, clock, indicators, dividers) follows the icon size and
    /// bar height from the 44/68 DIP design, so a 24 DIP bar does not clip and a 64 DIP one
    /// does not look sparse.
    pub fn with_layout(mut self, l: &Layout) -> Self {
        let base = Metrics::DEFAULT;
        let k = l.icon_size / base.icon_size;
        let kh = l.dock_height / base.dock_height;
        let m = &mut self.metrics;
        m.dock_height = l.dock_height;
        m.icon_size = l.icon_size;
        m.icon_spacing = l.icon_spacing;
        m.padding = l.padding;
        // The control chip must fit inside the bar with a little room above and below.
        m.system_slot = (base.system_slot * k).min(l.dock_height - 4.0).max(18.0);
        m.system_icon_size = (base.system_icon_size * k)
            .min(m.system_slot * 0.7)
            .max(12.0);
        // Readable floor; the painter drops the date line when two lines do not fit.
        m.clock_font_size = (base.clock_font_size * k).max(9.0);
        m.clock_width = base.clock_width * m.clock_font_size / base.clock_font_size;
        m.show_desktop_width = base.show_desktop_width * k;
        m.indicator_size = (base.indicator_size * k).max(3.0);
        m.indicator_active_width = (base.indicator_active_width * k).max(8.0);
        m.indicator_bottom_inset = base.indicator_bottom_inset * kh;
        m.divider_inset = base.divider_inset * kh;
        m.icon_lift = base.icon_lift * kh;
        self
    }

    /// `enabled == false` removes the magnification headroom.
    pub fn with_magnification(mut self, enabled: bool, max_scale: f32) -> Self {
        self.max_scale = if enabled { max_scale.max(1.0) } else { 1.0 };
        self
    }

    /// Same tokens in physical pixels for a monitor scale (1.0 = 96 dpi).
    pub fn scaled(&self, scale: f32) -> Self {
        let mut t = self.clone();
        t.metrics = self.metrics.scaled(scale);
        t.fixed_radius = self.fixed_radius * scale;
        t.scale = self.scale * scale;
        t
    }

    pub fn capsule_radius(&self) -> f32 {
        match self.radius_mode {
            CornerRadiusMode::Capsule => self.metrics.dock_height / 2.0,
            CornerRadiusMode::Fixed => self.fixed_radius.min(self.metrics.dock_height / 2.0),
        }
    }

    pub fn tile_radius(&self, size: f32) -> f32 {
        size * self.tile_radius_ratio
    }

    pub fn tooltip_height(&self) -> f32 {
        self.metrics.tooltip_font_size * 1.35 + 2.0 * self.metrics.tooltip_pad_y
    }

    /// Extra height above the capsule: magnification growth plus tooltip.
    pub fn headroom(&self) -> f32 {
        let m = &self.metrics;
        m.icon_size * (self.max_scale - 1.0)
            + self.tooltip_height()
            + m.tooltip_gap
            + 4.0 * self.scale
    }

    /// Volume HUD pill height: same as a tooltip, so the tooltip headroom already holds it.
    pub fn hud_height(&self) -> f32 {
        self.tooltip_height()
    }

    /// Extra width reserved for the capsule to grow while icons magnify.
    pub fn magnify_room(&self) -> f32 {
        self.metrics.icon_size * (self.max_scale - 1.0) * 3.0
    }
}

/// WCAG relative luminance of an opaque sRGB color.
pub(super) fn luminance(col: Rgba) -> f32 {
    let ch = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * ch(col.r) + 0.7152 * ch(col.g) + 0.0722 * ch(col.b)
}

/// WCAG contrast ratio between two colors, alpha ignored.
pub fn contrast(a: Rgba, b: Rgba) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// `fg` composited over an opaque `bg`.
pub fn over(fg: Rgba, bg: Rgba) -> Rgba {
    let k = fg.a as f32 / 255.0;
    let mix = |f: u8, b: u8| (f as f32 * k + b as f32 * (1.0 - k)).round() as u8;
    c(mix(fg.r, bg.r), mix(fg.g, bg.g), mix(fg.b, bg.b), 255)
}

/// Theme colours before overrides; foregrounds are placeholders until `contrast::adapt`.
fn palette(spec: &ThemeSpec) -> Palette {
    let dark = spec.dark;
    // Shared by all themes: text, glyph, indicator, tooltip, divider.
    let (text_primary, text_secondary) = if dark {
        (c(245, 245, 245, 255), c(168, 168, 168, 255))
    } else {
        (c(25, 25, 25, 255), c(89, 89, 89, 255))
    };
    let accent = spec.accent;
    let mut p = Palette {
        capsule_top: spec.fill[0],
        capsule_bottom: spec.fill[1],
        border_top: spec.border[0],
        border_bottom: spec.border[1],
        // Four stacked layers: light stays faint so it never reads as a dirty edge.
        shadow: if dark { c(0, 0, 0, 22) } else { c(0, 0, 0, 7) },
        tile_fill: if dark {
            c(255, 255, 255, 22)
        } else {
            c(0, 0, 0, 12)
        },
        tile_border: if dark {
            c(255, 255, 255, 30)
        } else {
            c(0, 0, 0, 22)
        },
        hover_fill: if dark {
            c(255, 255, 255, 26)
        } else {
            c(0, 0, 0, 20)
        },
        pressed_fill: if dark {
            c(255, 255, 255, 44)
        } else {
            c(0, 0, 0, 36)
        },
        divider: if dark {
            c(255, 255, 255, 70)
        } else {
            c(0, 0, 0, 50)
        },
        text_primary,
        text_secondary,
        glyph: text_primary,
        indicator_dot: if dark {
            c(235, 235, 235, 230)
        } else {
            c(60, 60, 60, 230)
        },
        accent,
        tooltip_bg: if dark {
            c(36, 36, 40, 238)
        } else {
            c(250, 250, 250, 242)
        },
        tooltip_border: if dark {
            c(255, 255, 255, 36)
        } else {
            c(0, 0, 0, 30)
        },
        tooltip_text: text_primary,
        focus_ring: accent,
        start_top: c(31, 156, 240, 255),
        start_bottom: c(0, 120, 212, 255),
        hud_track: if dark {
            c(255, 255, 255, 56)
        } else {
            c(0, 0, 0, 40)
        },
        accent_outline: None,
        text_scrim: c(0, 0, 0, 0),
        glyph_scrim: c(0, 0, 0, 0),
    };
    if !spec.tiles {
        p.tile_fill = c(0, 0, 0, 0);
        p.tile_border = c(0, 0, 0, 0);
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaling_multiplies_lengths_only() {
        let t = DockTokens::for_theme(Theme::Dark, Preset::ModernGlass, &Appearance::default());
        let s = t.scaled(1.5);
        assert_eq!(s.metrics.icon_size, 66.0);
        assert_eq!(s.pressed_scale, t.pressed_scale);
        assert_eq!(s.palette, t.palette);
    }

    #[test]
    fn themes_and_overrides() {
        let a = Appearance::default();
        let d = DockTokens::for_theme(Theme::Dark, Preset::ModernGlass, &a);
        let l = DockTokens::for_theme(Theme::Light, Preset::ModernGlass, &a);
        assert_ne!(d.palette, l.palette);
        let half = Appearance {
            opacity: 0.5,
            ..Appearance::default()
        };
        let h = DockTokens::for_theme(Theme::Dark, Preset::ModernGlass, &half);
        assert_eq!(h.palette.capsule_top.a, 75);
        assert!(!DockTokens::for_theme(Theme::Dark, Preset::Minimal, &a).tiles);
    }

    #[test]
    fn named_theme_fixes_its_look_and_overrides_apply() {
        use crate::config::DockTheme;
        let dusk = Appearance {
            dock_theme: DockTheme::Dusk,
            ..Appearance::default()
        };
        let a = DockTokens::for_theme(Theme::Light, Preset::ModernGlass, &dusk);
        let b = DockTokens::for_theme(Theme::Dark, Preset::Solid, &dusk);
        assert_eq!(a.palette, b.palette);
        assert!(a.dark && a.glow && a.fill_across);
        assert_eq!(a.metrics.border_width, 1.5);

        let off = Appearance {
            glow: Some(false),
            border: Some(false),
            ..dusk.clone()
        };
        let t = DockTokens::for_theme(Theme::Dark, Preset::ModernGlass, &off);
        assert!(!t.glow);
        assert_eq!((t.palette.border_top.a, t.palette.border_bottom.a), (0, 0));
        assert_ne!(t.palette.shadow, a.palette.shadow);

        let teal = Rgba {
            r: 0x14,
            g: 0xB8,
            b: 0xA6,
            a: 0xFF,
        };
        let lit = Appearance {
            dock_theme: DockTheme::Slate,
            glow: Some(true),
            border: Some(true),
            accent: Some(teal),
            ..Appearance::default()
        };
        let t = DockTokens::for_theme(Theme::Dark, Preset::ModernGlass, &lit);
        assert!(t.glow && t.palette.border_top.a > 0);
        assert_eq!((t.palette.shadow.r, t.palette.shadow.g), (teal.r, teal.g));
        assert_eq!(t.palette.accent, teal);
        // A background swatch is flat, so it also drops the across gradient.
        let flat = Appearance {
            background: Some(teal),
            ..dusk
        };
        assert!(!DockTokens::for_theme(Theme::Dark, Preset::ModernGlass, &flat).fill_across);
    }

    #[test]
    fn standard_theme_is_the_preset_as_before() {
        let a = Appearance::default();
        for preset in [
            Preset::ModernGlass,
            Preset::ClassicFrosted,
            Preset::Minimal,
            Preset::Solid,
        ] {
            for (theme, dark) in [(Theme::Dark, true), (Theme::Light, false)] {
                let t = DockTokens::for_theme(theme, preset, &a);
                let spec = ThemeSpec::preset(preset, dark);
                assert_eq!(t.dark, dark);
                assert_eq!(t.palette.capsule_top, spec.fill[0]);
                assert_eq!(t.palette.border_bottom, spec.border[1]);
                assert!(!t.glow && !t.fill_across);
                assert_eq!(t.tiles, preset != Preset::Minimal);
            }
        }
    }

    #[test]
    fn hud_fits_in_the_headroom_without_magnification() {
        let t = DockTokens::for_theme(Theme::Dark, Preset::ModernGlass, &Appearance::default())
            .with_magnification(false, 1.0);
        assert!(t.hud_height() + t.metrics.tooltip_gap <= t.headroom());
    }

    #[test]
    fn shadow_reach_is_within_six_dip() {
        let t = DockTokens::for_theme(Theme::Dark, Preset::Solid, &Appearance::default());
        assert!(t.metrics.shadow_extent + t.metrics.shadow_offset_y <= 6.0);
    }
}
