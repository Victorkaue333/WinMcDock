//! Glyph rasterization with a cache keyed by (font, char, size), blended into the frame.

use std::collections::HashMap;

use ab_glyph::{Font, FontVec, PxScale, ScaleFont, point};
use tiny_skia::Pixmap;

use crate::config::Rgba;

pub(super) struct Glyph {
    advance: f32,
    left: i32,
    top: i32,
    w: u32,
    h: u32,
    coverage: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum FontKind {
    Text,
    Symbols,
}

pub(super) struct Fonts {
    text: FontVec,
    symbols: Option<FontVec>,
    cache: HashMap<(FontKind, char, u32), Glyph>,
}

/// Cache growth guard: a dock only ever shows a few dozen distinct (char, size) pairs.
const CACHE_LIMIT: usize = 2048;

fn size_key(px: f32) -> u32 {
    (px * 4.0).round().max(1.0) as u32
}

impl Fonts {
    pub(super) fn new(text: FontVec, symbols: Option<FontVec>) -> Self {
        Self {
            text,
            symbols,
            cache: HashMap::new(),
        }
    }

    pub(super) fn symbol_available(&self, ch: char) -> bool {
        self.symbols.as_ref().is_some_and(|f| f.glyph_id(ch).0 != 0)
    }

    fn glyph(&mut self, kind: FontKind, ch: char, px: f32) -> Option<&Glyph> {
        let key = (kind, ch, size_key(px));
        if !self.cache.contains_key(&key) {
            if self.cache.len() >= CACHE_LIMIT {
                self.cache.clear();
            }
            let font = match kind {
                FontKind::Text => &self.text,
                FontKind::Symbols => self.symbols.as_ref()?,
            };
            let px = key.2 as f32 / 4.0;
            let id = font.glyph_id(ch);
            let advance = font.as_scaled(PxScale::from(px)).h_advance(id);
            let g = id.with_scale_and_position(PxScale::from(px), point(0.0, 0.0));
            let glyph = match font.outline_glyph(g) {
                Some(o) => {
                    let b = o.px_bounds();
                    let (w, h) = (b.width().ceil() as u32 + 1, b.height().ceil() as u32 + 1);
                    let mut coverage = vec![0u8; (w * h) as usize];
                    o.draw(|x, y, c| {
                        if x < w && y < h {
                            coverage[(y * w + x) as usize] = (c * 255.0).round() as u8;
                        }
                    });
                    Glyph {
                        advance,
                        left: b.min.x.floor() as i32,
                        top: b.min.y.floor() as i32,
                        w,
                        h,
                        coverage,
                    }
                }
                None => Glyph {
                    advance,
                    left: 0,
                    top: 0,
                    w: 0,
                    h: 0,
                    coverage: Vec::new(),
                },
            };
            self.cache.insert(key, glyph);
        }
        self.cache.get(&key)
    }

    pub(super) fn measure(&mut self, kind: FontKind, text: &str, px: f32) -> f32 {
        text.chars()
            .map(|c| self.glyph(kind, c, px).map_or(0.0, |g| g.advance))
            .sum()
    }

    /// Draws `text` with the pen at (`x`, `baseline`); straight-alpha `color`, premultiplied dst.
    pub(super) fn draw(
        &mut self,
        pix: &mut Pixmap,
        kind: FontKind,
        text: &str,
        (x, baseline, px): (f32, f32, f32),
        color: Rgba,
    ) {
        let (pw, ph) = (pix.width() as i32, pix.height() as i32);
        let base_y = baseline.round() as i32;
        let mut pen = x;
        for ch in text.chars() {
            let Some(g) = self.glyph(kind, ch, px) else {
                continue;
            };
            let gx = pen.round() as i32 + g.left;
            let gy = base_y + g.top;
            pen += g.advance;
            let data = pix.data_mut();
            for row in 0..g.h as i32 {
                let y = gy + row;
                if y < 0 || y >= ph {
                    continue;
                }
                for col in 0..g.w as i32 {
                    let xx = gx + col;
                    if xx < 0 || xx >= pw {
                        continue;
                    }
                    let cov = g.coverage[(row as u32 * g.w + col as u32) as usize] as u32;
                    if cov == 0 {
                        continue;
                    }
                    let a = cov * color.a as u32 / 255;
                    let i = ((y * pw + xx) * 4) as usize;
                    let inv = 255 - a;
                    data[i] = ((color.r as u32 * a + data[i] as u32 * inv) / 255) as u8;
                    data[i + 1] = ((color.g as u32 * a + data[i + 1] as u32 * inv) / 255) as u8;
                    data[i + 2] = ((color.b as u32 * a + data[i + 2] as u32 * inv) / 255) as u8;
                    data[i + 3] = (a + data[i + 3] as u32 * inv / 255) as u8;
                }
            }
        }
    }

    /// (ascent, descent) of a font at `px`; descent is negative.
    pub(super) fn vmetrics(&self, kind: FontKind, px: f32) -> (f32, f32) {
        let font = match kind {
            FontKind::Symbols => self.symbols.as_ref().unwrap_or(&self.text),
            FontKind::Text => &self.text,
        };
        let sf = font.as_scaled(PxScale::from(px));
        (sf.ascent(), sf.descent())
    }
}
