//! Rounded tile colour derived from the icon itself (DESIGN §7): the outer edge colour of the
//! artwork when the logo still reads on it, otherwise a contrasting colour. Theme-independent.

#![allow(clippy::chunks_exact_to_as_chunks)] // pixel loops read clearer with chunks_exact(4)

use std::sync::LazyLock;

use crate::core::image::RgbaImage;

use super::normalize::{NormalizeParams, Rect};

/// Straight sRGB.
pub(super) type Rgb = [u8; 3];

/// A colour "owns" the edge (or the logo) when its bin holds this share of the samples.
const COHERENT: f32 = 0.4;
/// The logo reads on a tile when this share of its opaque pixels contrast with it.
const MIN_VISIBLE: f32 = 0.08;
/// Multicoloured logos get the light neutral when this share of them reads on it.
const LIGHT_NEUTRAL_VISIBLE: f32 = 0.5;
/// WCAG contrast for "reads against" (non-text graphics, 3:1).
const MIN_CONTRAST: f32 = 3.0;
/// `max - min` channel spread below which a colour counts as grey (no hue to keep).
const ACHROMATIC_SPREAD: u8 = 24;
/// Samples per side at most; keeps the analysis cheap for 256-1024 px sources.
const GRID: u32 = 64;

static SRGB_TO_LINEAR: LazyLock<[f32; 256]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let c = i as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    })
});

/// WCAG relative luminance.
pub(super) fn luminance([r, g, b]: Rgb) -> f32 {
    let l = &*SRGB_TO_LINEAR;
    0.2126 * l[r as usize] + 0.7152 * l[g as usize] + 0.0722 * l[b as usize]
}

fn ratio(la: f32, lb: f32) -> f32 {
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

pub(super) fn contrast(a: Rgb, b: Rgb) -> f32 {
    ratio(luminance(a), luminance(b))
}

/// Quantised colour histogram: 3 bits per channel, so anti-aliasing and gentle gradients fall
/// into the same bin; each bin keeps its mean colour.
struct Hist {
    bins: Vec<(u32, [u32; 3])>,
    total: u32,
}

impl Hist {
    fn new() -> Self {
        Self {
            bins: vec![(0, [0; 3]); 512],
            total: 0,
        }
    }

    fn add(&mut self, [r, g, b]: Rgb) {
        let i = (usize::from(r >> 5) << 6) | (usize::from(g >> 5) << 3) | usize::from(b >> 5);
        let (n, sum) = &mut self.bins[i];
        *n += 1;
        for (s, c) in sum.iter_mut().zip([r, g, b]) {
            *s += u32::from(c);
        }
        self.total += 1;
    }

    /// Mean colour and share of each non-empty bin, most frequent first.
    fn ranked(&self) -> Vec<(Rgb, f32)> {
        let mut out: Vec<_> = self
            .bins
            .iter()
            .filter(|(n, _)| *n > 0)
            .map(|&(n, s)| (s.map(|c| (c / n) as u8), n as f32 / self.total as f32))
            .collect();
        out.sort_by(|a, b| b.1.total_cmp(&a.1));
        out
    }
}

fn pixel(img: &RgbaImage, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * img.width() + x) * 4) as usize;
    let p = &img.pixels()[i..i + 4];
    [p[0], p[1], p[2], p[3]]
}

/// Background colour for a non-full Rounded tile of the visible box `r` of straight-alpha `img`.
pub(super) fn tile_color(img: &RgbaImage, r: Rect, p: &NormalizeParams) -> Rgb {
    let step = (r.w.max(r.h) / GRID).max(1);
    let solid = |px: [u8; 4]| px[3] >= p.opaque_alpha;

    // Whole logo: opaque pixels only, so fringes and soft shadows are ignored.
    let mut all = Hist::new();
    let mut lums = Vec::new();
    for y in (r.y..r.y + r.h).step_by(step as usize) {
        for x in (r.x..r.x + r.w).step_by(step as usize) {
            let px = pixel(img, x, y);
            if solid(px) {
                let c = [px[0], px[1], px[2]];
                all.add(c);
                lums.push(luminance(c));
            }
        }
    }

    // Outer edge: cast rays inward from the four sides; the first opaque pixel marks the
    // silhouette, and the sample is taken a little deeper to skip a darker outline.
    let mut edge = Hist::new();
    let depth = 2 * step;
    let mut ray = |pts: &mut dyn Iterator<Item = (u32, u32)>| {
        let mut pts = pts.skip_while(|&(x, y)| !solid(pixel(img, x, y)));
        let Some(first) = pts.next() else { return };
        let deeper = pts
            .nth(depth as usize - 1)
            .filter(|&(x, y)| solid(pixel(img, x, y)));
        let (x, y) = deeper.unwrap_or(first);
        let px = pixel(img, x, y);
        edge.add([px[0], px[1], px[2]]);
    };
    let (x0, y0, x1, y1) = (r.x, r.y, r.x + r.w, r.y + r.h);
    for y in (y0..y1).step_by(step as usize) {
        ray(&mut (x0..x1).map(|x| (x, y)));
        ray(&mut (x0..x1).rev().map(|x| (x, y)));
    }
    for x in (x0..x1).step_by(step as usize) {
        ray(&mut (y0..y1).map(|y| (x, y)));
        ray(&mut (y0..y1).rev().map(|y| (x, y)));
    }

    let ranked = all.ranked();
    let Some(&(dominant, dominant_share)) = ranked.first() else {
        return p.tile_colors.dark; // nothing opaque to learn from
    };
    let visible = |bg: Rgb| {
        let lb = luminance(bg);
        let n = lums
            .iter()
            .filter(|&&l| ratio(l, lb) >= MIN_CONTRAST)
            .count();
        n as f32 / lums.len() as f32
    };
    let base = match edge.ranked().first() {
        Some(&(c, share)) if share >= COHERENT => c,
        _ if dominant_share >= COHERENT => dominant,
        // Many colours and none leads (e.g. a multicoloured ring): a light tile, like polished
        // docks use for such logos, unless less than half of the logo reads on it.
        _ => {
            let [dark, light] = [p.tile_colors.dark, p.tile_colors.light];
            return if visible(light) >= LIGHT_NEUTRAL_VISIBLE {
                light
            } else {
                dark
            };
        }
    };
    if visible(base) >= MIN_VISIBLE {
        // Badge-like logo (a glyph inside a coloured shape, or a second colour big enough to
        // read): the shape blends into the tile.
        return base;
    }
    // The logo is (almost) one colour and would vanish into a tile of that colour.
    shade(base, p)
}

/// Greys go to the tile neutral that contrasts more with them. Colours keep their hue: mixed
/// toward black or white (whichever contrasts more) until the contrast reaches
/// `MIN_CONTRAST` (the smallest step keeps the most colour), or as far as it goes.
fn shade(base: Rgb, p: &NormalizeParams) -> Rgb {
    let further = |a: Rgb, b: Rgb| {
        if contrast(base, a) >= contrast(base, b) {
            a
        } else {
            b
        }
    };
    let spread = base.iter().max().unwrap_or(&0) - base.iter().min().unwrap_or(&0);
    if spread < ACHROMATIC_SPREAD {
        return further(p.tile_colors.dark, p.tile_colors.light);
    }
    let target = further([0; 3], [255; 3]);
    (1..=10)
        .map(|k| {
            let k = k as f32 / 10.0;
            std::array::from_fn(|i| {
                let (a, b) = (f32::from(base[i]), f32::from(target[i]));
                (a + (b - a) * k).round() as u8
            })
        })
        .find(|&c| contrast(c, base) >= MIN_CONTRAST)
        .unwrap_or(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgba(w: u32, h: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> RgbaImage {
        let mut px = Vec::new();
        for y in 0..h {
            for x in 0..w {
                px.extend(f(x, y));
            }
        }
        RgbaImage::new(w, h, px).unwrap()
    }

    fn disc(f: impl Fn(u32, u32) -> [u8; 4]) -> RgbaImage {
        rgba(128, 128, |x, y| {
            let (dx, dy) = (x as f32 - 63.5, y as f32 - 63.5);
            if dx * dx + dy * dy <= 60.0 * 60.0 {
                f(x, y)
            } else {
                [0; 4]
            }
        })
    }

    fn color_of(img: &RgbaImage) -> Rgb {
        let r = super::super::trim_transparent(img, 4).unwrap();
        tile_color(img, r, &NormalizeParams::default())
    }

    const GREEN: [u8; 4] = [30, 215, 96, 255];

    #[test]
    fn badge_logo_takes_its_edge_color() {
        // Green disc with dark stripes (a glyph inside a coloured badge).
        let img = disc(|_, y| {
            if (y / 12) % 3 == 1 {
                [10, 10, 10, 255]
            } else {
                GREEN
            }
        });
        let c = color_of(&img);
        assert!(c[1] > 180 && c[0] < 60 && c[2] < 130, "{c:?}");
    }

    #[test]
    fn solid_colored_logo_gets_a_contrasting_shade_of_itself() {
        let c = color_of(&disc(|_, _| GREEN));
        assert!(contrast(c, [30, 215, 96]) >= MIN_CONTRAST, "{c:?}");
        assert!(c[1] > c[0] + 10 && c[1] > c[2], "green family: {c:?}");
    }

    #[test]
    fn white_glyph_gets_a_contrasting_tile() {
        let img = rgba(64, 64, |x, y| {
            if (28..36).contains(&x) || (28..36).contains(&y) {
                [255, 255, 255, 255]
            } else {
                [0; 4]
            }
        });
        let c = color_of(&img);
        assert!(contrast(c, [255, 255, 255]) >= MIN_CONTRAST, "{c:?}");
    }

    #[test]
    fn multicolor_ring_falls_back_to_a_neutral() {
        let quad = [
            [219, 68, 55, 255],
            [244, 180, 0, 255],
            [15, 157, 88, 255],
            [66, 133, 244, 255],
        ];
        let img = disc(|x, y| quad[usize::from(x >= 64) + 2 * usize::from(y >= 64)]);
        let c = color_of(&img);
        let p = NormalizeParams::default();
        assert!(c == p.tile_colors.dark || c == p.tile_colors.light, "{c:?}");
    }

    #[test]
    fn contrast_matches_wcag() {
        assert!((contrast([255; 3], [0; 3]) - 21.0).abs() < 0.01);
        assert!((contrast([7; 3], [7; 3]) - 1.0).abs() < 1e-6);
    }
}
