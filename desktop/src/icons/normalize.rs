//! Icon normalization to a square target for the Native and Rounded styles (DESIGN §7).
//! Shadow and gloss are not applied here: they belong to the renderer.

#![allow(clippy::chunks_exact_to_as_chunks)] // pixel loops read clearer with chunks_exact(4)

use crate::core::image::RgbaImage;

use super::resample::{PremulImage, resize, to_premultiplied, to_straight};
use super::tile::{luminance, tile_color};

/// Mirrors `config::IconStyle`; `icons` may only depend on `core`, so `application` maps it.
/// Glass is out of scope (DESIGN §7: under validation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconStyle {
    Native,
    Rounded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileTheme {
    Dark,
    Light,
}

/// Neutral tile colors (straight RGB): Rounded falls back to them when the icon's own colour
/// cannot make a readable tile (multicoloured or grey logos, shades of a one-colour logo).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileColors {
    pub dark: [u8; 3],
    pub light: [u8; 3],
}

/// Preliminary token: DESIGN §14 `color.elevated` (dark `#333333`, light `#EBEBEB`).
pub const DEFAULT_TILE_COLORS: TileColors = TileColors {
    dark: [0x33, 0x33, 0x33],
    light: [0xEB, 0xEB, 0xEB],
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TileShape {
    /// Squircle approximation: `|u|^n + |v|^n <= 1` on the unit square `[-1, 1]^2`.
    Superellipse { n: f32 },
    /// Rounded rectangle; `radius` as a fraction of the side.
    RoundedRect { radius: f32 },
}

/// All numbers are preliminary (DESIGN §4: dimensions only final with the maintainer's approval).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NormalizeParams {
    /// Pixels with alpha at or below this are "invisible" when trimming.
    pub trim_alpha: u8,
    /// Native: optical padding on each side, fraction of `target_px` (default 8%).
    pub native_padding: f32,
    /// Rounded, non-full icon: inset on each side inside the tile (default 10%: logo at ~80%).
    pub rounded_inset: f32,
    /// Rounded: an icon counts as "full" when more than this fraction of the trimmed box is
    /// opaque (default 85%).
    pub full_ratio: f32,
    /// Alpha at or above which a pixel counts as opaque for the "full" test.
    pub opaque_alpha: u8,
    /// Default: superellipse n = 5 (close to the macOS-style continuous corner); a 22% rounded
    /// rect is the alternative.
    pub shape: TileShape,
    pub tile_colors: TileColors,
    /// No longer read: the Rounded tile colour comes from the icon, not the theme.
    pub theme: TileTheme,
}

impl Default for NormalizeParams {
    fn default() -> Self {
        Self {
            trim_alpha: 4,
            native_padding: 0.08,
            rounded_inset: 0.10,
            full_ratio: 0.85,
            opaque_alpha: 250,
            shape: TileShape::Superellipse { n: 5.0 },
            tile_colors: DEFAULT_TILE_COLORS,
            theme: TileTheme::Dark,
        }
    }
}

/// Bounding box of pixels with alpha > `alpha_threshold`; `None` if nothing is visible.
pub fn trim_transparent(img: &RgbaImage, alpha_threshold: u8) -> Option<Rect> {
    let w = img.width() as usize;
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
    let mut any = false;
    for (i, px) in img.pixels().chunks_exact(4).enumerate() {
        if px[3] > alpha_threshold {
            let (x, y) = (i % w, i / w);
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
            any = true;
        }
    }
    any.then(|| Rect {
        x: x0 as u32,
        y: y0 as u32,
        w: (x1 - x0 + 1) as u32,
        h: (y1 - y0 + 1) as u32,
    })
}

fn crop(src: &PremulImage, r: Rect) -> PremulImage {
    let mut out = PremulImage::transparent(r.w, r.h);
    let sw = src.width() as usize;
    for y in 0..r.h as usize {
        let s = ((r.y as usize + y) * sw + r.x as usize) * 4;
        let o = y * r.w as usize * 4;
        let n = r.w as usize * 4;
        out.data_mut()[o..o + n].copy_from_slice(&src.data()[s..s + n]);
    }
    out
}

/// Source-over of `src` onto `dst` at `(ox, oy)`; both premultiplied. Clips to `dst`.
fn blit_over(dst: &mut PremulImage, src: &PremulImage, ox: u32, oy: u32) {
    let dw = dst.width() as usize;
    for y in 0..src.height() as usize {
        let dy = oy as usize + y;
        if dy >= dst.height() as usize {
            break;
        }
        for x in 0..src.width() as usize {
            let dx = ox as usize + x;
            if dx >= dw {
                break;
            }
            let s = (y * src.width() as usize + x) * 4;
            let d = (dy * dw + dx) * 4;
            let inv = 1.0 - src.data()[s + 3];
            for c in 0..4 {
                let v = src.data()[s + c] + dst.data()[d + c] * inv;
                dst.data_mut()[d + c] = v;
            }
        }
    }
}

/// Largest size with the aspect of `(w, h)` that fits a `bound` x `bound` square.
fn fit(w: u32, h: u32, bound: u32) -> (u32, u32) {
    let s = bound as f32 / w.max(h) as f32;
    (
        ((w as f32 * s).round() as u32).clamp(1, bound),
        ((h as f32 * s).round() as u32).clamp(1, bound),
    )
}

fn inside(shape: TileShape, u: f32, v: f32) -> bool {
    let (au, av) = (u.abs(), v.abs());
    if au > 1.0 || av > 1.0 {
        return false;
    }
    match shape {
        TileShape::Superellipse { n } => au.powf(n) + av.powf(n) <= 1.0,
        TileShape::RoundedRect { radius } => {
            let r = (radius * 2.0).clamp(0.0, 1.0);
            let (qx, qy) = ((au - (1.0 - r)).max(0.0), (av - (1.0 - r)).max(0.0));
            qx * qx + qy * qy <= r * r
        }
    }
}

/// Per-pixel coverage of the tile in `[0, 1]`. Fully inside/outside pixels are decided from the
/// corners and center (the shape is convex); edge pixels use 8x8 supersampling.
fn tile_mask(size: u32, shape: TileShape) -> Vec<f32> {
    const SS: u32 = 8;
    let s = size as f32;
    let to_uv = |px: f32| px / s * 2.0 - 1.0;
    let mut mask = vec![0.0; (size * size) as usize];
    for y in 0..size {
        for x in 0..size {
            let (fx, fy) = (x as f32, y as f32);
            let corners = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]
                .iter()
                .filter(|(dx, dy)| inside(shape, to_uv(fx + dx), to_uv(fy + dy)))
                .count();
            mask[(y * size + x) as usize] = if corners == 4 {
                1.0
            } else if corners == 0 && !inside(shape, to_uv(fx + 0.5), to_uv(fy + 0.5)) {
                0.0
            } else {
                let mut hits = 0;
                for sy in 0..SS {
                    for sx in 0..SS {
                        let (px, py) = (
                            fx + (sx as f32 + 0.5) / SS as f32,
                            fy + (sy as f32 + 0.5) / SS as f32,
                        );
                        hits += u32::from(inside(shape, to_uv(px), to_uv(py)));
                    }
                }
                hits as f32 / (SS * SS) as f32
            };
        }
    }
    mask
}

fn is_full(img: &RgbaImage, r: Rect, p: &NormalizeParams) -> bool {
    let w = img.width() as usize;
    let mut opaque = 0usize;
    for y in r.y as usize..(r.y + r.h) as usize {
        let row = &img.pixels()[(y * w + r.x as usize) * 4..][..r.w as usize * 4];
        opaque += row
            .chunks_exact(4)
            .filter(|px| px[3] >= p.opaque_alpha)
            .count();
    }
    opaque as f32 / (r.w as f32 * r.h as f32) > p.full_ratio
}

fn native(content: &PremulImage, t: u32, p: &NormalizeParams) -> PremulImage {
    let inner = ((t as f32 * (1.0 - 2.0 * p.native_padding)).round() as u32).clamp(1, t);
    place_centered(content, t, inner, PremulImage::transparent(t, t))
}

fn place_centered(
    content: &PremulImage,
    t: u32,
    bound: u32,
    mut canvas: PremulImage,
) -> PremulImage {
    let (w, h) = fit(content.width(), content.height(), bound);
    let scaled = resize(content, w, h);
    blit_over(&mut canvas, &scaled, (t - w) / 2, (t - h) / 2);
    canvas
}

/// Opaque tile in `c`. Flat on purpose: a gradient would outline round logos of the same colour.
fn filled_tile(c: [u8; 3], t: u32) -> PremulImage {
    let px = c.map(|v| f32::from(v) / 255.0);
    let mut tile = PremulImage::transparent(t, t);
    for out in tile.data_mut().chunks_exact_mut(4) {
        out.copy_from_slice(&[px[0], px[1], px[2], 1.0]);
    }
    tile
}

/// Inner hairline (10% alpha) along the tile edge, so filled tiles read on dark and light docks:
/// white on dark tiles, black on light ones (white cannot separate a light tile from a light
/// dock). About 1 px at rest: icons are rendered at the magnified size, so it scales with `t`.
fn add_hairline(canvas: &mut PremulImage, mask: &[f32], tile: [u8; 3]) {
    const ALPHA: f32 = 0.10;
    let ink = if luminance(tile) > 0.5 { 0.0 } else { 1.0 };
    let t = canvas.width() as usize;
    let w = ((t as f32 / 64.0).round() as usize).max(1);
    let at = |x: usize, y: usize| if x < t && y < t { mask[y * t + x] } else { 0.0 };
    for (i, px) in canvas.data_mut().chunks_exact_mut(4).enumerate() {
        let (x, y) = (i % t, i / t);
        // Erode the mask by `w` px; what erosion removes is the hairline band.
        let inner = at(x.wrapping_sub(w), y)
            .min(at(x + w, y))
            .min(at(x, y.wrapping_sub(w)))
            .min(at(x, y + w));
        let a = ALPHA * (mask[i] - inner).max(0.0);
        for c in &mut px[..3] {
            *c = *c * (1.0 - a) + ink * a;
        }
        px[3] = px[3] * (1.0 - a) + a;
    }
}

fn rounded(
    img: &RgbaImage,
    premul: &PremulImage,
    rect: Rect,
    t: u32,
    p: &NormalizeParams,
) -> PremulImage {
    let mask = tile_mask(t, p.shape);
    let mut canvas = if is_full(img, rect, p) {
        // Cover-crop to a centered square, then clip to the tile.
        let side = rect.w.min(rect.h);
        let sq = Rect {
            x: rect.x + (rect.w - side) / 2,
            y: rect.y + (rect.h - side) / 2,
            w: side,
            h: side,
        };
        resize(&crop(premul, sq), t, t)
    } else {
        let inner = ((t as f32 * (1.0 - 2.0 * p.rounded_inset)).round() as u32).clamp(1, t);
        let color = tile_color(img, rect, p);
        let mut canvas = place_centered(&crop(premul, rect), t, inner, filled_tile(color, t));
        add_hairline(&mut canvas, &mask, color);
        canvas
    };
    for (px, m) in canvas.data_mut().chunks_exact_mut(4).zip(&mask) {
        px.iter_mut().for_each(|c| *c *= m);
    }
    canvas
}

/// Normalizes `img` to a `target_px` x `target_px` icon. Fully transparent input yields a
/// transparent square. Never distorts (aspect preserved) and never recolors the logo.
pub fn normalize(
    img: &RgbaImage,
    style: IconStyle,
    target_px: u32,
    params: &NormalizeParams,
) -> RgbaImage {
    let t = target_px.max(1);
    let premul = to_premultiplied(img);
    let canvas = match trim_transparent(img, params.trim_alpha) {
        None => PremulImage::transparent(t, t),
        Some(rect) => match style {
            IconStyle::Native => native(&crop(&premul, rect), t, params),
            IconStyle::Rounded => rounded(img, &premul, rect, t, params),
        },
    };
    to_straight(&canvas)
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

    fn alpha(img: &RgbaImage, x: u32, y: u32) -> u8 {
        img.pixels()[((y * img.width() + x) * 4 + 3) as usize]
    }

    fn rect_icon(w: u32, h: u32, (x0, y0, x1, y1): (u32, u32, u32, u32), c: [u8; 4]) -> RgbaImage {
        rgba(w, h, |x, y| {
            if x >= x0 && x < x1 && y >= y0 && y < y1 {
                c
            } else {
                [0; 4]
            }
        })
    }

    /// Alpha bounding box of a normalized result.
    fn bbox(img: &RgbaImage) -> Rect {
        trim_transparent(img, 0).unwrap()
    }

    #[test]
    fn trim_finds_visible_box() {
        let img = rect_icon(32, 32, (5, 8, 20, 13), [9, 9, 9, 255]);
        assert_eq!(
            trim_transparent(&img, 0),
            Some(Rect {
                x: 5,
                y: 8,
                w: 15,
                h: 5
            })
        );
        assert_eq!(
            trim_transparent(&rect_icon(8, 8, (0, 0, 0, 0), [0; 4]), 0),
            None
        );
        // Faint pixels below the threshold do not count.
        let faint = rect_icon(8, 8, (1, 1, 3, 3), [1, 2, 3, 3]);
        assert_eq!(trim_transparent(&faint, 4), None);
        assert!(trim_transparent(&faint, 2).is_some());
    }

    #[test]
    fn native_preserves_aspect_and_centers() {
        // 2:1 content inside lots of transparent margin, off-center.
        let img = rect_icon(100, 100, (10, 30, 50, 50), [200, 30, 30, 255]);
        let out = normalize(&img, IconStyle::Native, 64, &NormalizeParams::default());
        assert_eq!((out.width(), out.height()), (64, 64));
        let b = bbox(&out);
        // inner box = 64 * (1 - 0.16) ~ 54; width fills it, height is half.
        assert!((53..=55).contains(&b.w), "{b:?}");
        assert!((26..=28).contains(&b.h), "{b:?}");
        let ratio = b.w as f32 / b.h as f32;
        assert!((ratio - 2.0).abs() < 0.15, "{ratio}");
        // Centered within one pixel on each axis.
        assert!((b.x as i32 * 2 + b.w as i32 - 64).abs() <= 2, "{b:?}");
        assert!((b.y as i32 * 2 + b.h as i32 - 64).abs() <= 2, "{b:?}");
        // Color untouched.
        let p = &out.pixels()[((32 * 64 + 32) * 4) as usize..][..4];
        assert_eq!(p, [200, 30, 30, 255]);
    }

    #[test]
    fn native_padding_is_configurable() {
        let img = rect_icon(40, 40, (0, 0, 40, 40), [1, 2, 3, 255]);
        let p = NormalizeParams {
            native_padding: 0.25,
            ..Default::default()
        };
        let b = bbox(&normalize(&img, IconStyle::Native, 64, &p));
        assert_eq!(b.w, 32);
    }

    #[test]
    fn rounded_full_icon_is_clipped_not_inset() {
        let img = rgba(64, 64, |_, _| [20, 120, 220, 255]);
        let out = normalize(&img, IconStyle::Rounded, 64, &NormalizeParams::default());
        // Center keeps the icon's own color; the corner is clipped away.
        let c = &out.pixels()[((32 * 64 + 32) * 4) as usize..][..4];
        assert_eq!(c, [20, 120, 220, 255]);
        assert_eq!(alpha(&out, 0, 0), 0);
        // Reaches the edge midpoints (no inset), with no added fill or hairline.
        assert_eq!(alpha(&out, 32, 1), 255);
        let edge = &out.pixels()[((64 + 32) * 4) as usize..][..4];
        assert_eq!(edge, [20, 120, 220, 255]);
    }

    #[test]
    fn rounded_non_full_icon_gets_icon_colored_tile_and_inset() {
        // Solid red plus glyph on transparent: opaque area well below 85% of its box.
        let img = rgba(64, 64, |x, y| {
            if (28..36).contains(&x) || (28..36).contains(&y) {
                [255, 0, 0, 255]
            } else {
                [0; 4]
            }
        });
        let out = normalize(&img, IconStyle::Rounded, 64, &NormalizeParams::default());
        let at = |x: u32, y: u32| -> [u8; 4] {
            let i = ((y * 64 + x) * 4) as usize;
            [
                out.pixels()[i],
                out.pixels()[i + 1],
                out.pixels()[i + 2],
                out.pixels()[i + 3],
            ]
        };
        // The tile is opaque, red-family (a shade of the logo) and contrasts with the glyph.
        let tile = at(20, 20);
        assert_eq!(tile[3], 255);
        assert!(tile[0] > tile[1] + 10 && tile[0] > tile[2] + 10, "{tile:?}");
        let rgb = [tile[0], tile[1], tile[2]];
        assert!(
            super::super::tile::contrast(rgb, [255, 0, 0]) >= 3.0,
            "{tile:?}"
        );
        assert_eq!(alpha(&out, 0, 0), 0);
        // Glyph at ~80%: centre is the glyph, the arm tips stop before x = 5.
        assert_eq!(at(32, 32), [255, 0, 0, 255]);
        assert_ne!(at(4, 32), [255, 0, 0, 255]);
        // Theme-independent: the colour comes from the icon.
        let light = NormalizeParams {
            theme: TileTheme::Light,
            ..Default::default()
        };
        assert_eq!(normalize(&img, IconStyle::Rounded, 64, &light), out);
    }

    #[test]
    fn tile_edge_antialias_is_monotonic() {
        let mask = tile_mask(64, NormalizeParams::default().shape);
        let row = &mask[10 * 64..11 * 64];
        assert!(
            row[..32].windows(2).all(|w| w[0] <= w[1]),
            "{:?}",
            &row[..8]
        );
        assert!(row[32..].windows(2).all(|w| w[0] >= w[1]));
        assert!(row[0] < 1.0 && row[32] == 1.0, "{row:?}");
        // Rounded-rect variant: corner pixel empty, middle full, some partial coverage on the arc.
        let rr = tile_mask(64, TileShape::RoundedRect { radius: 0.22 });
        assert_eq!(rr[0], 0.0);
        assert_eq!(rr[32 * 64 + 32], 1.0);
        assert!(rr.iter().any(|&m| m > 0.0 && m < 1.0));
    }

    #[test]
    fn transparent_input_gives_transparent_square() {
        let img = rect_icon(8, 8, (0, 0, 0, 0), [0; 4]);
        for style in [IconStyle::Native, IconStyle::Rounded] {
            let out = normalize(&img, style, 16, &NormalizeParams::default());
            assert!(out.pixels().iter().all(|&b| b == 0));
        }
    }

    /// Real-machine visual check: dumps raw and Rounded icons of installed apps as
    /// `<app>-<tag>-<w>x<h>.rgba` into `WINMCDOCK_TILE_OUT`. Test-only exception to the layer
    /// rule (`icons` -> `platform`): it needs real Shell icons. Opens no window.
    #[cfg(windows)]
    #[test]
    #[ignore = "real machine; set WINMCDOCK_TILE_OUT (and WINMCDOCK_TILE_TAG)"]
    fn dump_real_rounded_tiles() {
        use crate::core::LaunchTarget;
        use crate::platform::windows::WindowsPlatform;
        use crate::platform::{AppCatalog, IconSource};
        let Ok(out) = std::env::var("WINMCDOCK_TILE_OUT") else {
            return;
        };
        let tag = std::env::var("WINMCDOCK_TILE_TAG").unwrap_or_else(|_| "after".into());
        let exe = |name: &str, path: &str| {
            let path = path.into();
            (
                name.to_owned(),
                LaunchTarget::Executable {
                    path,
                    args: Vec::new(),
                },
            )
        };
        let mut targets = vec![
            exe("explorer", r"C:\Windows\explorer.exe"),
            exe("notepad", r"C:\Windows\System32\notepad.exe"),
        ];
        let wanted = [
            "notepad", "chrome", "discord", "spotify", "github", "edge", "code", "steam",
            "whatsapp", "terminal",
        ];
        for e in WindowsPlatform.installed_apps().unwrap() {
            let n = e.name.to_lowercase();
            if let Some(w) = wanted.iter().find(|w| n.contains(*w))
                && !targets.iter().any(|(t, _)| t == w)
            {
                targets.push(((*w).to_owned(), e.target));
            }
        }
        let write = |name: &str, img: &RgbaImage| {
            let path = format!("{out}/{name}-{}x{}.rgba", img.width(), img.height());
            std::fs::write(path, img.pixels()).unwrap();
        };
        for (name, target) in targets {
            let Ok(raw) = WindowsPlatform.icon_for_target(&target, 256) else {
                continue;
            };
            write(&format!("{name}-raw"), &raw);
            let p = NormalizeParams::default();
            write(
                &format!("{name}-{tag}"),
                &normalize(&raw, IconStyle::Rounded, 128, &p),
            );
        }
    }

    #[test]
    #[ignore = "micro-benchmark; run with --release -- --ignored --nocapture"]
    fn bench_normalize_256_to_64() {
        // Mixed icon: soft-edged disc, so both Rounded branches and real resampling are exercised.
        let img = rgba(256, 256, |x, y| {
            let (dx, dy) = (x as f32 - 128.0, y as f32 - 128.0);
            let a = (100.0 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0);
            [220, 60, 40, (a * 255.0) as u8]
        });
        let p = NormalizeParams::default();
        for style in [IconStyle::Native, IconStyle::Rounded] {
            // Best of 20 batches: the machine is shared, so the minimum is the stable figure.
            let best = (0..20)
                .map(|_| {
                    let start = std::time::Instant::now();
                    for _ in 0..10 {
                        std::hint::black_box(normalize(std::hint::black_box(&img), style, 64, &p));
                    }
                    start.elapsed() / 10
                })
                .min()
                .unwrap();
            println!("{style:?}: {best:?} / iter (best of 20x10)");
        }
    }
}
