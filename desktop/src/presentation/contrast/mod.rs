//! Dock foregrounds that stay legible over any wallpaper (WCAG 1.4.3 text 4.5:1, 1.4.11 glyphs
//! 3:1).
//!
//! The Dock is a layered window without backdrop blur, so the wallpaper shows through the
//! translucent material. Every wallpaper composites to a color between "material over black" and
//! "material over white" (compositing is monotonic per channel), so those two ends bound the real
//! background. When no foreground reaches the target on that range, a backing ("scrim") of the
//! opposite ink is drawn behind the content, with the lowest alpha that reaches it. Deterministic
//! from the tokens: no pixel of the screen is read.

use super::tokens::{Palette, contrast, luminance, over};
use crate::config::Rgba;

pub const TEXT_RATIO: f32 = 4.5;
pub const GLYPH_RATIO: f32 = 3.0;
/// Headroom for 8-bit rounding of the real composite (a 2.995 was seen without it).
const ROUNDING: f32 = 0.05;

const fn c(r: u8, g: u8, b: u8, a: u8) -> Rgba {
    Rgba { r, g, b, a }
}

const BLACK: Rgba = c(0, 0, 0, 255);
const WHITE: Rgba = c(255, 255, 255, 255);

/// Darkest and brightest opaque color the content can sit on, over any wallpaper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Backdrop {
    pub dark: Rgba,
    pub light: Rgba,
}

impl Backdrop {
    /// Range of the capsule material. Both gradient stops count; the content sits between them.
    pub fn of(p: &Palette) -> Self {
        let pick =
            |f: fn(u8, u8) -> u8, a: Rgba, b: Rgba| c(f(a.r, b.r), f(a.g, b.g), f(a.b, b.b), 255);
        let (t, b) = (p.capsule_top, p.capsule_bottom);
        Self {
            dark: pick(u8::min, over(t, BLACK), over(b, BLACK)),
            light: pick(u8::max, over(t, WHITE), over(b, WHITE)),
        }
    }

    /// The range with `layer` drawn on top.
    pub fn under(self, layer: Rgba) -> Self {
        Self {
            dark: over(layer, self.dark),
            light: over(layer, self.light),
        }
    }

    /// Lowest contrast of `fg` (with its alpha) against any color of the range: 1.0 when the
    /// range crosses the foreground's own luminance.
    pub fn worst(self, fg: Rgba) -> f32 {
        let l = luminance(Rgba { a: 255, ..fg });
        if luminance(self.dark) <= l && l <= luminance(self.light) {
            return 1.0;
        }
        contrast(over(fg, self.dark), self.dark).min(contrast(over(fg, self.light), self.light))
    }

    /// Worst case with and without a hover/pressed `veil` between backing and content.
    fn worst_veiled(self, fg: Rgba, veil: Rgba) -> f32 {
        self.worst(fg).min(self.under(veil).worst(fg))
    }
}

/// Lowest-alpha backing of `ink` under which `fg` reaches `ratio`; alpha 0 when the material
/// alone is enough. Opaque ink always reaches it (it is the extreme opposite of `fg`).
fn scrim(range: Backdrop, ink: Rgba, fg: Rgba, veil: Rgba, ratio: f32) -> Rgba {
    let a = (0..=255u8)
        .find(|&a| range.under(Rgba { a, ..ink }).worst_veiled(fg, veil) >= ratio + ROUNDING)
        .unwrap_or(255);
    Rgba { a, ..ink }
}

/// Lowest alpha (from `start`) at which `fg` reaches `ratio` on the whole range.
fn alpha_for(fg: Rgba, range: Backdrop, start: u8, ratio: f32) -> u8 {
    (start..=255)
        .find(|&a| range.worst(Rgba { a, ..fg }) >= ratio + ROUNDING)
        .unwrap_or(255)
}

/// Same ink, the two alphas stacked (`top` drawn over `bottom`).
fn stack(bottom: Rgba, top: Rgba) -> Rgba {
    let a = 255 - (255 - bottom.a as u16) * (255 - top.a as u16) / 255;
    Rgba { a: a as u8, ..top }
}

/// Foregrounds and backings for the material actually drawn: call after opacity is applied.
pub fn adapt(p: &mut Palette, tiles: bool) {
    let range = Backdrop::of(p);
    let (light_text, dark_text) = (c(245, 245, 245, 255), c(20, 20, 20, 255));
    // Ties (both 1.0 at low opacity) go to the foreground that suits the material's own color.
    let own = Rgba {
        a: 255,
        ..p.capsule_top
    };
    let light = (range.worst(light_text), contrast(light_text, own))
        >= (range.worst(dark_text), contrast(dark_text, own));
    let (primary, secondary, ink) = if light {
        (light_text, c(200, 200, 200, 255), BLACK)
    } else {
        (dark_text, c(70, 70, 70, 255), WHITE)
    };
    let veil = |a: u8| Rgba {
        a,
        ..if light { WHITE } else { BLACK }
    };
    p.hover_fill = veil(if light { 30 } else { 24 });
    p.pressed_fill = veil(if light { 50 } else { 40 });
    if tiles {
        p.tile_fill = veil(if light { 24 } else { 14 });
        p.tile_border = veil(if light { 34 } else { 26 });
    }
    p.hud_track = veil(if light { 60 } else { 44 });

    // Lasting states only: hover (and a tile under tile glyphs). The pressed flash is momentary.
    let glyph_veil = stack(p.tile_fill, p.hover_fill);
    p.text_scrim = scrim(range, ink, primary, p.hover_fill, TEXT_RATIO);
    p.glyph_scrim = scrim(range, ink, primary, glyph_veil, GLYPH_RATIO);
    let (text_bg, glyph_bg) = (range.under(p.text_scrim), range.under(p.glyph_scrim));

    p.text_primary = primary;
    p.text_secondary = if text_bg.worst_veiled(secondary, p.hover_fill) >= TEXT_RATIO {
        secondary
    } else {
        primary
    };
    p.glyph = primary;
    p.indicator_dot = Rgba {
        a: alpha_for(primary, glyph_bg, 200, GLYPH_RATIO),
        ..primary
    };
    let line = if glyph_bg.worst(secondary) >= GLYPH_RATIO {
        secondary
    } else {
        primary
    };
    p.divider = Rgba {
        a: alpha_for(line, glyph_bg, 60, GLYPH_RATIO),
        ..line
    };
    p.accent_outline = (glyph_bg.worst(p.accent) < GLYPH_RATIO).then_some(primary);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Appearance, DockTheme, Preset, Theme};
    use crate::presentation::tokens::DockTokens;

    const SWATCHES: [Option<Rgba>; 6] = [
        None,
        Some(c(0x20, 0x24, 0x2A, 0xFF)), // Grafite
        Some(c(0xD8, 0xDF, 0xE7, 0xFF)), // Prata
        Some(c(0x00, 0x88, 0xF5, 0xFF)), // Azul
        Some(c(0xF0, 0xC0, 0x40, 0xFF)), // custom yellow
        Some(c(0x80, 0x80, 0x80, 0xFF)), // custom mid grey
    ];
    const PRESETS: [Preset; 4] = [
        Preset::ModernGlass,
        Preset::ClassicFrosted,
        Preset::Minimal,
        Preset::Solid,
    ];
    const OPACITIES: [f32; 5] = [0.2, 0.4, 0.6, 0.8, 1.0];

    fn palette(theme: Theme, preset: Preset, background: Option<Rgba>, opacity: f32) -> Palette {
        themed(
            DockTheme::Standard,
            theme,
            preset,
            background,
            opacity,
            None,
        )
    }

    fn themed(
        dock_theme: DockTheme,
        theme: Theme,
        preset: Preset,
        background: Option<Rgba>,
        opacity: f32,
        accent: Option<Rgba>,
    ) -> Palette {
        let a = Appearance {
            dock_theme,
            background,
            opacity,
            accent,
            ..Appearance::default()
        };
        DockTokens::for_theme(theme, preset, &a).palette
    }

    /// Every Dock theme: Standard with each preset in dark and light, then the named ones.
    fn all_themes() -> Vec<(DockTheme, Theme, Preset)> {
        let mut v: Vec<_> = [Theme::Dark, Theme::Light]
            .into_iter()
            .flat_map(|t| PRESETS.map(|p| (DockTheme::Standard, t, p)))
            .collect();
        v.extend(
            DockTheme::ALL[1..]
                .iter()
                .map(|&d| (d, Theme::Dark, Preset::default())),
        );
        v
    }

    /// Accent overrides: theme default, a dark one and a light one (the accent check must fall
    /// back to the outline when the colour fades into the material).
    const ACCENTS: [Option<Rgba>; 3] = [
        None,
        Some(c(0x8B, 0x5C, 0xF6, 0xFF)),
        Some(c(0xF9, 0x73, 0x16, 0xFF)),
    ];

    /// Wallpapers on a 0/64/128/192/255 RGB grid: an independent check of the range argument.
    fn wallpapers() -> impl Iterator<Item = Rgba> {
        let v = [0u8, 64, 128, 192, 255];
        v.into_iter().flat_map(move |r| {
            v.into_iter()
                .flat_map(move |g| v.into_iter().map(move |b| c(r, g, b, 255)))
        })
    }

    /// Lowest contrast of `fg` over the real layer stack: wallpaper, material stop, `layers`.
    fn brute(p: &Palette, layers: &[Rgba], fg: Rgba) -> f32 {
        let mut worst = f32::MAX;
        for w in wallpapers() {
            for stop in [p.capsule_top, p.capsule_bottom] {
                let bg = layers.iter().fold(over(stop, w), |bg, l| over(*l, bg));
                worst = worst.min(contrast(over(fg, bg), bg));
            }
        }
        worst
    }

    #[test]
    fn contrast_holds_over_any_wallpaper_at_every_opacity() {
        for (dock, theme, preset) in all_themes() {
            for background in SWATCHES {
                for opacity in OPACITIES {
                    for accent in ACCENTS {
                        let p = themed(dock, theme, preset, background, opacity, accent);
                        let tag = format!(
                            "{dock:?} {theme:?} {preset:?} {background:?} {opacity} {accent:?}"
                        );
                        let ts = [p.text_scrim, p.hover_fill];
                        let gs = [p.glyph_scrim, p.tile_fill, p.hover_fill];
                        for layers in [&ts[..1], &ts[..]] {
                            let clock = brute(&p, layers, p.text_primary);
                            let date = brute(&p, layers, p.text_secondary);
                            let tray = brute(&p, layers, p.glyph);
                            assert!(clock >= TEXT_RATIO, "clock {clock} {tag}");
                            assert!(date >= TEXT_RATIO, "date {date} {tag}");
                            assert!(tray >= GLYPH_RATIO, "tray glyph {tray} {tag}");
                        }
                        for layers in [&gs[..1], &gs[..]] {
                            let glyph = brute(&p, layers, p.glyph);
                            assert!(glyph >= GLYPH_RATIO, "glyph {glyph} {tag}");
                        }
                        let on = [p.glyph_scrim];
                        assert!(brute(&p, &on, p.divider) >= GLYPH_RATIO, "divider {tag}");
                        assert!(brute(&p, &on, p.indicator_dot) >= GLYPH_RATIO, "dot {tag}");
                        let accent = brute(&p, &on, p.accent) >= GLYPH_RATIO;
                        let outline = p
                            .accent_outline
                            .is_some_and(|o| brute(&p, &on, o) >= GLYPH_RATIO);
                        assert!(accent || outline, "accent {tag}");
                    }
                }
            }
        }
    }

    /// Opaque named themes read on their own: no backing pill behind the clock or the glyphs.
    #[test]
    fn opaque_themes_need_no_backing() {
        for dock in [
            DockTheme::Slate,
            DockTheme::Halo,
            DockTheme::Amber,
            DockTheme::Linen,
            DockTheme::Dusk,
            DockTheme::Solstice,
        ] {
            let p = themed(dock, Theme::Dark, Preset::default(), None, 1.0, None);
            assert_eq!((p.text_scrim.a, p.glyph_scrim.a), (0, 0), "{dock:?}");
        }
    }

    #[test]
    fn silver_in_the_dark_theme_gets_dark_content() {
        let p = palette(Theme::Dark, Preset::ModernGlass, SWATCHES[2], 1.0);
        assert!(luminance(p.text_primary) < 0.1);
    }

    #[test]
    fn opaque_material_needs_no_backing() {
        let p = palette(Theme::Dark, Preset::Solid, None, 1.0);
        assert_eq!((p.text_scrim.a, p.glyph_scrim.a), (0, 0));
    }

    /// Before/after table for the report: worst clock and date contrast over any wallpaper,
    /// without (as drawn before) and with the backing.
    #[test]
    #[ignore = "prints the contrast table; run with -- --ignored --nocapture"]
    fn print_contrast_table() {
        for theme in [Theme::Dark, Theme::Light] {
            for preset in PRESETS {
                for (bi, background) in SWATCHES.iter().take(4).enumerate() {
                    for opacity in OPACITIES {
                        let p = palette(theme, preset, *background, opacity);
                        let bare_old = |fg: Rgba| brute(&p, &[], fg);
                        println!(
                            "{theme:?} {preset:?} bg{bi} {:>3}%: no backing, best fg: clock {:.2} date {:.2} \
                             after clock {:.2} date {:.2} glyph {:.2} start-logo {:.2} | scrim text a={} glyph a={}",
                            (opacity * 100.0) as u32,
                            bare_old(c(245, 245, 245, 255)).max(bare_old(c(20, 20, 20, 255))),
                            bare_old(c(200, 200, 200, 255)).max(bare_old(c(70, 70, 70, 255))),
                            brute(&p, &[p.text_scrim], p.text_primary),
                            brute(&p, &[p.text_scrim], p.text_secondary),
                            brute(&p, &[p.glyph_scrim], p.glyph),
                            brute(&p, &[p.glyph_scrim], p.start_top).min(brute(
                                &p,
                                &[p.glyph_scrim],
                                p.start_bottom
                            )),
                            p.text_scrim.a,
                            p.glyph_scrim.a,
                        );
                    }
                }
            }
        }
    }
}
