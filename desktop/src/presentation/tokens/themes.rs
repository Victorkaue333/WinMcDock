//! Dock themes (DESIGN.md section 10): each one is a named set of material tokens. `Standard`
//! is the material `Preset` in the light or dark theme; the others fix their own colours and
//! backing. Foregrounds are not listed: `contrast::adapt` derives them from the fill.
//!
//! Opaque fills keep both stops on one side of the luminance gap (relative luminance at most
//! 0.15 or at least 0.22), so text reaches 4.5:1 with no backing pill behind the clock.

use crate::config::{DockTheme, Preset, Rgba};

const fn c(r: u8, g: u8, b: u8, a: u8) -> Rgba {
    Rgba { r, g, b, a }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeSpec {
    /// Dark backing: tooltips, panels and the window preview follow it.
    pub dark: bool,
    /// Material stops: top to bottom, or left to right when `fill_across`.
    pub fill: [Rgba; 2],
    pub fill_across: bool,
    /// Outline, top to bottom.
    pub border: [Rgba; 2],
    /// DIP.
    pub border_width: f32,
    pub border_on: bool,
    /// One layer of the outer halo (four are stacked, so the edge is about 3x stronger).
    pub glow: Rgba,
    pub glow_on: bool,
    pub accent: Rgba,
    /// Tile behind painter-drawn items (Start, Search, system controls).
    pub tiles: bool,
    /// Gallery card wallpaper, top-left to bottom-right.
    pub card_wall: [Rgba; 2],
}

const ACCENT_DARK: Rgba = c(0, 136, 245, 255);
const ACCENT_LIGHT: Rgba = c(0, 104, 200, 255);
const WALL_DARK: [Rgba; 2] = [c(36, 58, 110, 255), c(92, 70, 140, 255)];
const WALL_LIGHT: [Rgba; 2] = [c(196, 218, 240, 255), c(236, 214, 226, 255)];

impl ThemeSpec {
    /// `dark` is the resolved light/dark theme; only `Standard` uses it.
    pub fn of(theme: DockTheme, preset: Preset, dark: bool) -> Self {
        match theme {
            DockTheme::Standard => Self::preset(preset, dark),
            named => Self::named(named),
        }
    }

    /// The four material presets, as they were before named themes.
    pub fn preset(preset: Preset, dark: bool) -> Self {
        let (fill, border) = match (preset, dark) {
            // Modern Glass: tinted translucent gradient, outline with a lighter top highlight.
            (Preset::ModernGlass, true) => (
                [c(70, 72, 84, 150), c(28, 28, 34, 190)],
                [c(255, 255, 255, 140), c(255, 255, 255, 40)],
            ),
            (Preset::ModernGlass, false) => (
                [c(255, 255, 255, 150), c(240, 242, 246, 190)],
                [c(255, 255, 255, 235), c(0, 0, 0, 40)],
            ),
            // Classic Frosted: milkier tint, more opaque, continuous luminous edge.
            (Preset::ClassicFrosted, true) => (
                [c(96, 98, 110, 190), c(62, 64, 74, 210)],
                [c(255, 255, 255, 160), c(255, 255, 255, 70)],
            ),
            (Preset::ClassicFrosted, false) => (
                [c(255, 255, 255, 205), c(244, 246, 250, 228)],
                [c(255, 255, 255, 245), c(0, 0, 0, 50)],
            ),
            // Minimal: lighter material, discreet outline, no tiles.
            (Preset::Minimal, true) => (
                [c(24, 24, 28, 112), c(18, 18, 22, 140)],
                [c(255, 255, 255, 90), c(255, 255, 255, 28)],
            ),
            (Preset::Minimal, false) => (
                [c(255, 255, 255, 120), c(246, 246, 248, 150)],
                [c(255, 255, 255, 190), c(0, 0, 0, 30)],
            ),
            // Solid: opaque `color.surface`, no glass.
            (Preset::Solid, true) => (
                [c(42, 42, 42, 255), c(36, 36, 36, 255)],
                [c(255, 255, 255, 46), c(255, 255, 255, 26)],
            ),
            (Preset::Solid, false) => (
                [c(250, 250, 250, 255), c(245, 245, 245, 255)],
                [c(255, 255, 255, 255), c(0, 0, 0, 40)],
            ),
        };
        let accent = if dark { ACCENT_DARK } else { ACCENT_LIGHT };
        Self {
            dark,
            fill,
            fill_across: false,
            border,
            border_width: 1.0,
            border_on: true,
            glow: Rgba { a: 56, ..accent },
            glow_on: false,
            accent,
            tiles: !matches!(preset, Preset::Minimal),
            card_wall: if dark { WALL_DARK } else { WALL_LIGHT },
        }
    }

    fn named(theme: DockTheme) -> Self {
        let base = Self::preset(Preset::ModernGlass, true);
        match theme {
            DockTheme::Standard => base,
            // Orvalho: cool, milky light glass.
            DockTheme::Dew => Self {
                dark: false,
                fill: [c(250, 252, 255, 178), c(226, 236, 248, 206)],
                border: [c(255, 255, 255, 245), c(40, 70, 110, 44)],
                glow: c(150, 200, 255, 60),
                accent: ACCENT_LIGHT,
                card_wall: [c(92, 150, 210, 255), c(176, 214, 236, 255)],
                ..base
            },
            // Ardósia: deep navy, nearly opaque, no outline.
            DockTheme::Slate => Self {
                fill: [c(34, 44, 66, 244), c(20, 27, 43, 250)],
                border: [c(150, 175, 220, 110), c(255, 255, 255, 24)],
                border_on: false,
                glow: c(90, 150, 255, 56),
                accent: c(92, 170, 255, 255),
                card_wall: [c(24, 40, 82, 255), c(82, 112, 168, 255)],
                ..base
            },
            // Lume: graphite with a cyan-to-teal outline.
            DockTheme::Halo => Self {
                fill: [c(26, 27, 32, 238), c(15, 16, 20, 246)],
                border: [c(64, 224, 208, 255), c(56, 170, 248, 255)],
                border_width: 1.5,
                glow: c(50, 210, 210, 52),
                accent: c(64, 224, 208, 255),
                card_wall: [c(30, 34, 44, 255), c(18, 62, 74, 255)],
                ..base
            },
            // Âmbar: warm orange body with a white rim.
            DockTheme::Amber => Self {
                dark: false,
                fill: [c(255, 146, 58, 246), c(246, 112, 34, 250)],
                border: [c(255, 255, 255, 255), c(255, 246, 236, 255)],
                border_width: 2.0,
                glow: c(255, 170, 90, 64),
                accent: c(110, 36, 0, 255),
                card_wall: [c(54, 120, 140, 255), c(132, 196, 204, 255)],
                ..base
            },
            // Linho: cream paper with a soft warm edge.
            DockTheme::Linen => Self {
                dark: false,
                fill: [c(248, 242, 230, 242), c(236, 226, 208, 248)],
                border: [c(255, 255, 255, 230), c(120, 92, 56, 64)],
                glow: c(210, 170, 110, 56),
                accent: c(150, 88, 28, 255),
                card_wall: [c(150, 164, 132, 255), c(98, 116, 96, 255)],
                ..base
            },
            // Névoa: translucent smoke, faint edge, no tiles. Over a bright wallpaper the clock
            // still gets a faint backing (about 13%); less fill would make it a dark block.
            DockTheme::Mist => Self {
                fill: [c(40, 42, 48, 178), c(30, 32, 38, 190)],
                border: [c(255, 255, 255, 64), c(255, 255, 255, 18)],
                glow: c(255, 255, 255, 40),
                tiles: false,
                card_wall: [c(84, 118, 160, 255), c(206, 170, 140, 255)],
                ..base
            },
            // Crepúsculo (Especial): violet-to-magenta dusk, neon pink-to-orange rim and glow.
            DockTheme::Dusk => Self {
                fill: [c(56, 18, 96, 242), c(140, 26, 84, 246)],
                fill_across: true,
                border: [c(255, 84, 176, 255), c(255, 156, 64, 255)],
                border_width: 1.5,
                glow: c(255, 70, 160, 64),
                glow_on: true,
                accent: c(255, 128, 196, 255),
                card_wall: [c(255, 132, 84, 255), c(84, 28, 120, 255)],
                ..base
            },
            // Solstício (Especial): winter night blue with a gold rim and a warm halo.
            DockTheme::Solstice => Self {
                fill: [c(18, 30, 64, 244), c(8, 13, 32, 250)],
                border: [c(246, 210, 120, 255), c(196, 146, 52, 255)],
                border_width: 1.5,
                glow: c(240, 190, 90, 52),
                glow_on: true,
                accent: c(246, 202, 104, 255),
                card_wall: [c(14, 24, 60, 255), c(58, 88, 140, 255)],
                ..base
            },
        }
    }
}

/// Gallery card (DIP): a small wallpaper with the Dock drawn at `CARD_DOCK_HEIGHT`.
pub const CARD_SIZE: (f32, f32) = (112.0, 64.0);
pub const CARD_DOCK_HEIGHT: f32 = 26.0;
/// Space between the card bottom and the mini Dock.
pub const CARD_DOCK_BOTTOM: f32 = 9.0;
/// Stand-in app art of the card (no real icons): one colour per icon.
pub const CARD_ICONS: [Rgba; 4] = [
    c(0, 136, 245, 255),
    c(52, 199, 89, 255),
    c(255, 159, 10, 255),
    c(216, 223, 231, 255),
];
