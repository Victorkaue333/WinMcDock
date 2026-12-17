//! The capsule material: halo (drop shadow or glow), fill and outline. Shared by the Dock frame
//! and the theme gallery cards, so a card shows the same material the Dock draws.

use tiny_skia::{
    FillRule, GradientStop, LinearGradient, Mask, Paint, Pixmap, Point, SpreadMode, Stroke,
    Transform,
};

use super::scene::Rect;
use super::shapes::{self, rrect, solid};
use crate::config::Rgba;
use crate::core::RgbaImage;
use crate::presentation::tokens::{
    CARD_DOCK_BOTTOM, CARD_DOCK_HEIGHT, CARD_ICONS, CARD_SIZE, DockTokens,
};

pub(super) fn lgrad(a: Rgba, b: Rgba, p0: Point, p1: Point) -> Paint<'static> {
    let mut p = Paint {
        anti_alias: true,
        ..Paint::default()
    };
    match LinearGradient::new(
        p0,
        p1,
        vec![
            GradientStop::new(0.0, shapes::color(a)),
            GradientStop::new(1.0, shapes::color(b)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        Some(s) => p.shader = s,
        None => p.set_color(shapes::color(a)),
    }
    p
}

/// Shadow, or glow when `t.glow`: stacked rounded layers outside the capsule only, so the glass
/// is not darkened from behind. Reach stays within `shadow_extent` (the frame margin), because
/// any pixel with alpha > 0 captures clicks. Cheap: four fills, no blur.
pub(super) fn halo(
    pix: &mut Pixmap,
    t: &DockTokens,
    c: Rect,
    mask: &mut Option<Mask>,
    key: &mut Option<[i32; 5]>,
) {
    let (m, p) = (&t.metrics, &t.palette);
    if p.shadow.a == 0 || m.shadow_extent <= 0.0 {
        return;
    }
    let (w, h) = (pix.width(), pix.height());
    let r = t.capsule_radius();
    let k = [
        c.l as i32 * 4,
        c.t as i32 * 4,
        c.r as i32 * 4,
        c.b as i32 * 4,
        (r * 4.0) as i32,
    ];
    if mask
        .as_ref()
        .is_none_or(|mk| mk.width() != w || mk.height() != h)
    {
        *mask = Mask::new(w, h);
        *key = None;
    }
    let Some(mk) = mask.as_mut() else { return };
    if *key != Some(k) {
        mk.data_mut().fill(0);
        if let Some(path) = rrect(c.l, c.t, c.w(), c.h(), r) {
            mk.fill_path(&path, FillRule::Winding, true, Transform::identity());
            mk.invert();
        }
        *key = Some(k);
    }
    let paint = solid(p.shadow);
    let dy = if t.glow { 0.0 } else { m.shadow_offset_y };
    const LAYERS: u32 = 4;
    for i in 1..=LAYERS {
        let e = m.shadow_extent * i as f32 / LAYERS as f32;
        if let Some(path) = rrect(
            c.l - e,
            c.t - e + dy,
            c.w() + 2.0 * e,
            c.h() + 2.0 * e,
            r + e,
        ) {
            pix.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                Some(mk),
            );
        }
    }
}

/// Capsule fill (vertical or, with `fill_across`, horizontal gradient) and its outline.
pub(super) fn body(pix: &mut Pixmap, t: &DockTokens, c: Rect) {
    let (m, p) = (&t.metrics, &t.palette);
    let r = t.capsule_radius();
    if let Some(path) = rrect(c.l, c.t, c.w(), c.h(), r) {
        let end = if t.fill_across {
            Point::from_xy(c.r, c.t)
        } else {
            Point::from_xy(c.l, c.b)
        };
        let paint = lgrad(
            p.capsule_top,
            p.capsule_bottom,
            Point::from_xy(c.l, c.t),
            end,
        );
        pix.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
    if p.border_top.a == 0 && p.border_bottom.a == 0 {
        return;
    }
    let bw = m.border_width.max(1.0);
    let half = bw / 2.0;
    if let Some(path) = rrect(c.l + half, c.t + half, c.w() - bw, c.h() - bw, r - half) {
        let paint = lgrad(
            p.border_top,
            p.border_bottom,
            Point::from_xy(c.l, c.t),
            Point::from_xy(c.l, c.b),
        );
        let stroke = Stroke {
            width: bw,
            ..Stroke::default()
        };
        pix.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

fn fill(pix: &mut Pixmap, [x, y, w, h]: [f32; 4], r: f32, col: Rgba) {
    if let Some(path) = rrect(x, y, w, h, r) {
        pix.fill_path(
            &path,
            &solid(col),
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
}

/// Gallery card: `wall` gradient with the theme's Dock (DIP `tokens`, from `for_theme`) shrunk to
/// `CARD_DOCK_HEIGHT`, stand-in icons and running indicators (the middle one focused). Opaque
/// RGBA at `scale` px per DIP. Same halo, fill and outline code as the Dock frame.
pub fn paint_theme_card(tokens: &DockTokens, wall: [Rgba; 2], scale: f32) -> Option<RgbaImage> {
    let scale = scale.clamp(0.5, 4.0);
    let (w, h) = (
        (CARD_SIZE.0 * scale).round() as u32,
        (CARD_SIZE.1 * scale).round() as u32,
    );
    let mut pix = Pixmap::new(w, h)?;
    let (wf, hf) = (w as f32, h as f32);
    let wall_paint = lgrad(
        wall[0],
        wall[1],
        Point::from_xy(0.0, 0.0),
        Point::from_xy(wf, hf),
    );
    let all = tiny_skia::Rect::from_xywh(0.0, 0.0, wf, hf)?;
    pix.fill_rect(all, &wall_paint, Transform::identity(), None);

    let t = tokens.scaled(CARD_DOCK_HEIGHT / tokens.metrics.dock_height * scale);
    let m = t.metrics;
    let n = CARD_ICONS.len() as f32;
    let cap_w = n * m.icon_size + (n - 1.0) * m.icon_spacing + 2.0 * m.padding;
    let b = hf - CARD_DOCK_BOTTOM * scale;
    let cap = Rect {
        l: (wf - cap_w) / 2.0,
        t: b - m.dock_height,
        r: (wf + cap_w) / 2.0,
        b,
    };
    halo(&mut pix, &t, cap, &mut None, &mut None);
    body(&mut pix, &t, cap);

    let p = t.palette;
    let y = cap.t + (m.dock_height - m.icon_size) / 2.0 - m.icon_lift;
    for (i, art) in CARD_ICONS.iter().enumerate() {
        let x = cap.l + m.padding + i as f32 * (m.icon_size + m.icon_spacing);
        fill(
            &mut pix,
            [x, y, m.icon_size, m.icon_size],
            t.tile_radius(m.icon_size),
            *art,
        );
        if i == CARD_ICONS.len() - 1 {
            continue;
        }
        let (dw, col) = if i == 1 {
            (m.indicator_active_width, p.accent)
        } else {
            (m.indicator_size, p.indicator_dot)
        };
        let s = m.indicator_size;
        let dot = [
            x + (m.icon_size - dw) / 2.0,
            b - m.indicator_bottom_inset - s / 2.0,
            dw,
            s,
        ];
        if p.glyph_scrim.a > 0 {
            let pad = t.scale;
            let [dx, dy, ww, hh] = dot;
            fill(
                &mut pix,
                [dx - pad, dy - pad, ww + 2.0 * pad, hh + 2.0 * pad],
                s / 2.0 + pad,
                p.glyph_scrim,
            );
        }
        fill(&mut pix, dot, s / 2.0, col);
    }
    RgbaImage::new(w, h, pix.data().to_vec())
}
