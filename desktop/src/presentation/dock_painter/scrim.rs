//! Backings that keep content legible over any wallpaper; colors come from
//! `presentation::contrast` through the palette (alpha 0 = not needed, nothing drawn).

use super::Ctx;
use crate::core::DockItem;

impl Ctx<'_> {
    /// One rounded backing behind the system controls and the clock, which are contiguous.
    pub(super) fn tray_scrim(&mut self) {
        let col = self.t.palette.text_scrim;
        if col.a == 0 {
            return;
        }
        let span = self
            .scene
            .items
            .iter()
            .zip(&self.lay.slots)
            .filter(|(it, _)| matches!(it, DockItem::SystemControl(_) | DockItem::Clock))
            .fold(None, |acc: Option<(f32, f32)>, (_, sl)| {
                let (l, r) = (sl.x, sl.x + sl.size);
                Some(acc.map_or((l, r), |(a, b)| (a.min(l), b.max(r))))
            });
        let Some((l, r)) = span else { return };
        let (m, c) = (self.t.metrics, self.lay.capsule);
        self.fill_rrect(
            l,
            c.t + m.divider_inset * 0.5,
            r - l,
            c.h() - m.divider_inset,
            m.indicator_bottom_inset * 1.5,
            col,
        );
    }

    /// Backing behind one glyph-like shape, `pad` px larger on every side.
    pub(super) fn glyph_scrim(&mut self, [x, y, w, h]: [f32; 4], r: f32, pad: f32) {
        let col = self.t.palette.glyph_scrim;
        if col.a > 0 {
            self.fill_rrect(x - pad, y - pad, w + 2.0 * pad, h + 2.0 * pad, r + pad, col);
        }
    }
}
