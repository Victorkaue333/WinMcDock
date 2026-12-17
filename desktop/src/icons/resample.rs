//! High-quality resampling in premultiplied space (no dark halo on transparent edges).

#![allow(clippy::chunks_exact_to_as_chunks)] // pixel loops read clearer with chunks_exact(4)

use crate::core::image::RgbaImage;

/// Premultiplied RGBA, `f32` in 0..=1, row-major. Invariant: `data.len() == w * h * 4`.
#[derive(Clone, Debug, PartialEq)]
pub struct PremulImage {
    width: u32,
    height: u32,
    data: Vec<f32>,
}

impl PremulImage {
    pub fn transparent(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            data: vec![0.0; width as usize * height as usize * 4],
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn data(&self) -> &[f32] {
        &self.data
    }

    pub fn data_mut(&mut self) -> &mut [f32] {
        &mut self.data
    }
}

pub fn to_premultiplied(img: &RgbaImage) -> PremulImage {
    let mut data = Vec::with_capacity(img.pixels().len());
    for px in img.pixels().chunks_exact(4) {
        let a = f32::from(px[3]) / 255.0;
        data.extend([
            f32::from(px[0]) / 255.0 * a,
            f32::from(px[1]) / 255.0 * a,
            f32::from(px[2]) / 255.0 * a,
            a,
        ]);
    }
    PremulImage {
        width: img.width(),
        height: img.height(),
        data,
    }
}

pub fn to_straight(img: &PremulImage) -> RgbaImage {
    let mut out = Vec::with_capacity(img.data.len());
    for px in img.data.chunks_exact(4) {
        let a = px[3].clamp(0.0, 1.0);
        // Below half an 8-bit step the color is unrecoverable noise.
        if a < 0.5 / 255.0 {
            out.extend([0, 0, 0, 0]);
            continue;
        }
        for c in &px[..3] {
            out.push(((c / a).clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
        }
        out.push((a * 255.0 + 0.5) as u8);
    }
    // Exception to the no-expect rule: `out` holds exactly `w * h * 4` bytes by construction,
    // the only condition under which `RgbaImage::new` returns `None`.
    #[allow(clippy::expect_used)]
    RgbaImage::new(img.width, img.height, out).expect("length is w*h*4 by construction")
}

/// Per output index: the `(source index, weight)` taps, weights summing to 1.
fn axis_weights(src: u32, dst: u32) -> Vec<Vec<(usize, f32)>> {
    let ratio = src as f32 / dst as f32;
    (0..dst)
        .map(|i| {
            if ratio >= 2.0 {
                // Box/area: exact fractional coverage of [start, end).
                let (start, end) = (i as f32 * ratio, (i + 1) as f32 * ratio);
                let last = (end.ceil() as u32).min(src);
                (start.floor() as u32..last)
                    .map(|j| {
                        let w = end.min((j + 1) as f32) - start.max(j as f32);
                        (j as usize, w / ratio)
                    })
                    .filter(|&(_, w)| w > 0.0)
                    .collect()
            } else {
                let c = (i as f32 + 0.5) * ratio - 0.5;
                let j0 = c.floor();
                let t = c - j0;
                let clamp = |j: f32| j.clamp(0.0, (src - 1) as f32) as usize;
                vec![(clamp(j0), 1.0 - t), (clamp(j0 + 1.0), t)]
            }
        })
        .collect()
}

/// Separable resize: box for reductions of 2x or more on an axis, bilinear otherwise.
/// Zero-sized source or target yields a transparent image of the requested size.
pub fn resize(src: &PremulImage, width: u32, height: u32) -> PremulImage {
    if src.width == 0 || src.height == 0 || width == 0 || height == 0 {
        return PremulImage::transparent(width, height);
    }
    let (sw, sh) = (src.width as usize, src.height as usize);
    let (dw, dh) = (width as usize, height as usize);

    let xw = axis_weights(src.width, width);
    let mut tmp = vec![0.0f32; dw * sh * 4];
    for y in 0..sh {
        for (dx, taps) in xw.iter().enumerate() {
            let o = (y * dw + dx) * 4;
            for &(sx, w) in taps {
                let s = (y * sw + sx) * 4;
                for c in 0..4 {
                    tmp[o + c] += src.data[s + c] * w;
                }
            }
        }
    }

    let yw = axis_weights(src.height, height);
    let mut out = vec![0.0f32; dw * dh * 4];
    for (dy, taps) in yw.iter().enumerate() {
        for &(sy, w) in taps {
            for x in 0..dw {
                let (o, s) = ((dy * dw + x) * 4, (sy * dw + x) * 4);
                for c in 0..4 {
                    out[o + c] += tmp[s + c] * w;
                }
            }
        }
    }
    PremulImage {
        width,
        height,
        data: out,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: u32, h: u32, px: [u8; 4]) -> RgbaImage {
        let pixels = (0..w * h).flat_map(|_| px).collect();
        RgbaImage::new(w, h, pixels).unwrap()
    }

    #[test]
    fn roundtrip_premul_is_stable() {
        let img = solid(3, 2, [200, 100, 50, 255]);
        assert_eq!(to_straight(&to_premultiplied(&img)), img);
    }

    #[test]
    fn solid_color_survives_all_scales() {
        let img = to_premultiplied(&solid(40, 40, [10, 200, 90, 255]));
        for (w, h) in [(10, 10), (20, 20), (30, 25), (80, 80)] {
            let out = to_straight(&resize(&img, w, h));
            assert!(out.pixels().chunks_exact(4).all(|p| p[3] == 255
                && p[0].abs_diff(10) <= 1
                && p[1].abs_diff(200) <= 1
                && p[2].abs_diff(90) <= 1));
        }
    }

    #[test]
    fn red_edge_has_no_dark_halo() {
        // Transparent pixels carry rgb 0: a non-premultiplied filter would darken the edge.
        let mut px = vec![0u8; 32 * 32 * 4];
        for y in 9..23 {
            for x in 9..23 {
                px[(y * 32 + x) * 4..][..4].copy_from_slice(&[255, 0, 0, 255]);
            }
        }
        let img = RgbaImage::new(32, 32, px).unwrap();
        for target in [8, 12, 20] {
            let out = to_straight(&resize(&to_premultiplied(&img), target, target));
            let mut visible = 0;
            for p in out.pixels().chunks_exact(4).filter(|p| p[3] > 0) {
                visible += 1;
                assert!(p[0] >= 253 && p[1] <= 2 && p[2] <= 2, "{p:?}");
            }
            assert!(visible > 0);
        }
    }
}
