//! Windows high contrast over the Dock tokens: system colours, opaque, no scrims (DESIGN §12).

use crate::config::Rgba;
use crate::platform::windows::uia::{SystemColors, high_contrast_colors};
use crate::presentation::tokens::{DockTokens, Palette};

/// Replaces the palette with the system's high-contrast colours while that mode is on.
/// Makes the focus ring reach 3:1 like the focused-app pill (the accent outline when the
/// accent is too faint), then applies the system high-contrast colours while that mode is on.
pub(in crate::application::shell) fn a11y_tokens(tokens: &mut DockTokens) {
    ring_contrast(&mut tokens.palette);
    if let Some(c) = high_contrast_colors() {
        apply(&mut tokens.palette, &c);
    }
}

fn ring_contrast(p: &mut Palette) {
    if p.focus_ring == p.accent
        && let Some(outline) = p.accent_outline
    {
        p.focus_ring = outline;
    }
}

fn apply(p: &mut Palette, c: &SystemColors) {
    let opaque = |[r, g, b]: [u8; 3]| Rgba { r, g, b, a: 255 };
    let clear = Rgba {
        r: 0,
        g: 0,
        b: 0,
        a: 0,
    };
    let (bg, fg, hi) = (opaque(c.window), opaque(c.window_text), opaque(c.highlight));
    p.capsule_top = bg;
    p.capsule_bottom = bg;
    p.border_top = fg;
    p.border_bottom = fg;
    p.shadow = clear;
    p.tile_fill = opaque(c.button_face);
    p.tile_border = opaque(c.button_text);
    // Hover/press stay the material: a highlight fill would sit under window-text glyphs.
    p.hover_fill = bg;
    p.pressed_fill = bg;
    p.divider = fg;
    p.text_primary = fg;
    p.text_secondary = fg;
    p.glyph = fg;
    p.indicator_dot = fg;
    p.accent = hi;
    p.accent_outline = Some(fg);
    p.tooltip_bg = bg;
    p.tooltip_border = fg;
    p.tooltip_text = fg;
    p.focus_ring = hi;
    p.hud_track = fg;
    p.text_scrim = clear;
    p.glyph_scrim = clear;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Appearance, Preset, Theme};

    #[test]
    fn faint_accent_ring_uses_the_contrast_outline() {
        let mut t = DockTokens::for_theme(Theme::Dark, Preset::default(), &Appearance::default());
        let outline = Rgba {
            r: 250,
            g: 250,
            b: 250,
            a: 255,
        };
        t.palette.accent_outline = Some(outline);
        t.palette.focus_ring = t.palette.accent;
        ring_contrast(&mut t.palette);
        assert_eq!(t.palette.focus_ring, outline);
        t.palette.accent_outline = None;
        t.palette.focus_ring = t.palette.accent;
        ring_contrast(&mut t.palette);
        assert_eq!(t.palette.focus_ring, t.palette.accent);
    }

    #[test]
    fn high_contrast_palette_is_system_colours_and_opaque() {
        let mut t = DockTokens::for_theme(Theme::Dark, Preset::default(), &Appearance::default());
        let c = SystemColors {
            window: [0, 0, 0],
            window_text: [255, 255, 255],
            button_face: [0, 0, 0],
            button_text: [255, 255, 255],
            highlight: [26, 235, 255],
            highlight_text: [0, 0, 0],
        };
        apply(&mut t.palette, &c);
        let p = t.palette;
        assert_eq!(
            p.capsule_top,
            Rgba {
                r: 0,
                g: 0,
                b: 0,
                a: 255
            }
        );
        assert_eq!(
            p.glyph,
            Rgba {
                r: 255,
                g: 255,
                b: 255,
                a: 255
            }
        );
        assert_eq!(
            p.focus_ring,
            Rgba {
                r: 26,
                g: 235,
                b: 255,
                a: 255
            }
        );
        assert_eq!(p.text_scrim.a, 0);
        assert_eq!(p.shadow.a, 0);
    }
}
