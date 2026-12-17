//! Vector shapes: rounded rectangles and the own-drawn symbols used when no symbol font exists.

use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Stroke, Transform,
};

use crate::config::Rgba;

pub(super) fn color(c: Rgba) -> Color {
    Color::from_rgba8(c.r, c.g, c.b, c.a)
}

pub(super) fn solid(c: Rgba) -> Paint<'static> {
    let mut p = Paint {
        anti_alias: true,
        ..Paint::default()
    };
    p.set_color(color(c));
    p
}

pub(super) fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let k = 0.552_284_8 * r;
    let mut p = PathBuilder::new();
    p.move_to(x + r, y);
    p.line_to(x + w - r, y);
    p.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    p.line_to(x + w, y + h - r);
    p.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    p.line_to(x + r, y + h);
    p.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    p.line_to(x, y + r);
    p.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    p.close();
    p.finish()
}

/// Symbols of the Start/Search button and the system controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Symbol {
    Start,
    Search,
    /// 0..=3 wave arcs.
    Volume(u8),
    Muted,
    Microphone,
    Network,
    Language,
    Battery,
    TrayOverflow,
    TaskView,
    /// Lixeira fallback while the system icon is not loaded.
    Trash,
    /// Gear that opens the Control Center.
    Settings,
}

impl Symbol {
    /// Codepoint in Segoe Fluent Icons / Segoe MDL2 Assets, when the font has one.
    /// Start has none on purpose: the Windows button is drawn as a 2x2 grid.
    pub(super) fn codepoint(self) -> Option<char> {
        Some(match self {
            Self::Start => return None,
            Self::Search => '\u{E721}',
            // E992..E995 = Volume0..Volume3.
            Self::Volume(l) => return char::from_u32(0xE992 + u32::from(l.min(3))),
            Self::Muted => '\u{E74F}',
            Self::Microphone => '\u{E720}',
            Self::Network => '\u{E701}',
            Self::Language => '\u{E774}',
            Self::Battery => '\u{E83F}',
            Self::TrayOverflow => '\u{E70E}',
            Self::TaskView => '\u{E7C4}',
            Self::Trash => '\u{E74D}',
            Self::Settings => '\u{E713}',
        })
    }
}

impl Symbol {
    /// Older Segoe MDL2 Assets builds lack the leveled speakers (E992..E995): the plain
    /// speaker (E767) is the next best before the own vector shape.
    pub(super) fn legacy_codepoint(self) -> Option<char> {
        matches!(self, Self::Volume(_)).then_some('\u{E767}')
    }
}

/// Draws `sym` centered at (`cx`, `cy`) inside a `size` box, in `col`.
pub(super) fn draw_symbol(pix: &mut Pixmap, sym: Symbol, cx: f32, cy: f32, size: f32, col: Rgba) {
    let paint = solid(col);
    let tf = Transform::from_scale(size, size).post_translate(cx, cy);
    let stroke = Stroke {
        width: 0.09,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    let mut fill = |p: Option<Path>| {
        if let Some(p) = p {
            pix.fill_path(&p, &paint, FillRule::Winding, tf, None);
        }
    };
    // Reborrow trick: closures cannot share `pix`, so collect paths first.
    let mut fills: Vec<Option<Path>> = Vec::new();
    let mut strokes: Vec<Option<Path>> = Vec::new();
    let line = |pts: &[(f32, f32)], close: bool| {
        let mut b = PathBuilder::new();
        b.move_to(pts[0].0, pts[0].1);
        for p in &pts[1..] {
            b.line_to(p.0, p.1);
        }
        if close {
            b.close();
        }
        b.finish()
    };
    let speaker = || {
        line(
            &[
                (-0.42, -0.14),
                (-0.22, -0.14),
                (0.0, -0.34),
                (0.0, 0.34),
                (-0.22, 0.14),
                (-0.42, 0.14),
            ],
            true,
        )
    };
    let arc = |x0: f32, r: f32| {
        let mut b = PathBuilder::new();
        b.move_to(x0, -r * 0.8);
        b.quad_to(x0 + r * 1.1, 0.0, x0, r * 0.8);
        b.finish()
    };
    match sym {
        Symbol::Start => {
            let g = 0.1;
            let c = (1.0 - g) / 2.0 * 0.82;
            let o = g / 2.0 * 0.82;
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let x = if sx < 0.0 { -o - c } else { o };
                let y = if sy < 0.0 { -o - c } else { o };
                fills.push(rrect(x, y, c, c, 0.05));
            }
        }
        Symbol::Search => {
            strokes.push(PathBuilder::from_circle(-0.08, -0.08, 0.3));
            strokes.push(line(&[(0.14, 0.14), (0.4, 0.4)], false));
        }
        Symbol::Volume(level) => {
            fills.push(speaker());
            for (i, r) in [0.16f32, 0.3, 0.44].iter().enumerate() {
                if level as usize > i {
                    strokes.push(arc(0.1 + 0.02 * i as f32, *r));
                }
            }
        }
        Symbol::Muted => {
            fills.push(speaker());
            strokes.push(line(&[(0.12, -0.16), (0.4, 0.16)], false));
            strokes.push(line(&[(0.12, 0.16), (0.4, -0.16)], false));
        }
        Symbol::Microphone => {
            strokes.push(rrect(-0.1, -0.4, 0.2, 0.5, 0.1));
            let mut b = PathBuilder::new();
            b.move_to(-0.24, -0.02);
            b.cubic_to(-0.24, 0.3, 0.24, 0.3, 0.24, -0.02);
            strokes.push(b.finish());
            strokes.push(line(&[(0.0, 0.26), (0.0, 0.42)], false));
        }
        Symbol::Network => {
            for r in [0.2f32, 0.36, 0.52] {
                let mut b = PathBuilder::new();
                b.move_to(-r * 0.85, 0.3 - r * 0.7);
                b.quad_to(0.0, 0.3 - r * 1.75, r * 0.85, 0.3 - r * 0.7);
                strokes.push(b.finish());
            }
            fills.push(PathBuilder::from_circle(0.0, 0.3, 0.06));
        }
        Symbol::Language => {
            strokes.push(PathBuilder::from_circle(0.0, 0.0, 0.4));
            strokes.push(line(&[(-0.4, 0.0), (0.4, 0.0)], false));
            let mut b = PathBuilder::new();
            b.move_to(0.0, -0.4);
            b.quad_to(0.3, 0.0, 0.0, 0.4);
            b.quad_to(-0.3, 0.0, 0.0, -0.4);
            strokes.push(b.finish());
        }
        Symbol::Battery => {
            strokes.push(rrect(-0.44, -0.2, 0.8, 0.4, 0.07));
            fills.push(rrect(0.38, -0.08, 0.07, 0.16, 0.03));
            fills.push(rrect(-0.36, -0.12, 0.5, 0.24, 0.03));
        }
        Symbol::TrayOverflow => {
            strokes.push(line(&[(-0.24, 0.1), (0.0, -0.14), (0.24, 0.1)], false));
        }
        Symbol::TaskView => {
            strokes.push(rrect(-0.4, -0.3, 0.5, 0.42, 0.06));
            strokes.push(rrect(-0.1, -0.12, 0.5, 0.42, 0.06));
        }
        Symbol::Trash => {
            strokes.push(line(&[(-0.38, -0.26), (0.38, -0.26)], false));
            strokes.push(line(&[(-0.1, -0.38), (0.1, -0.38)], false));
            strokes.push(line(
                &[(-0.28, -0.26), (-0.22, 0.4), (0.22, 0.4), (0.28, -0.26)],
                false,
            ));
        }
        Symbol::Settings => {
            strokes.push(rrect(-0.13, -0.13, 0.26, 0.26, 0.13));
            strokes.push(rrect(-0.29, -0.29, 0.58, 0.58, 0.29));
            for k in 0..8 {
                let (s, c) = (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                strokes.push(line(&[(0.29 * c, 0.29 * s), (0.4 * c, 0.4 * s)], false));
            }
        }
    }
    for p in fills {
        fill(p);
    }
    for p in strokes.into_iter().flatten() {
        pix.stroke_path(&p, &paint, &stroke, tf, None);
    }
}
