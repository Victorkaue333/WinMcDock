//! CPU painter of the Dock frame (ADR-010): tiny-skia shapes + ab_glyph text, no OS access.
//!
//! The Dock window is a per-pixel-alpha layered window taller than the capsule: the area above it
//! (magnification and tooltip headroom) is fully transparent (alpha 0), because click-through only
//! works on alpha 0. Shadow pixels have alpha > 0 and therefore capture clicks; the shadow is kept
//! to at most 6 DIP for that reason.
//!
//! Layout contract with `application`: the scene carries the `animation::magnify::Layout` (DIP,
//! `item_x` relative to the rest layout's left edge, possibly negative) and the rest `Layout`.
//! The painter centers the rest layout horizontally in the frame (`preferred_size` reserves side
//! room for growth), adds the capsule padding, and sizes the capsule to the visual extent.
//! Real backdrop blur does not exist (PoC-04): the material is a tinted translucent gradient.
//!
//! Values come from `tokens` (preliminary, DESIGN.md section 4); the painter hard-codes none.

mod scene;
mod scrim;
mod shapes;
mod text;

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use ab_glyph::FontVec;
use tiny_skia::{
    Color, FillRule, FilterQuality, GradientStop, LinearGradient, Mask, Paint, Pixmap, PixmapPaint,
    Point, Rect as SkRect, SpreadMode, Stroke, Transform,
};

use crate::core::{AppId, BgraFrame, DockItem, RgbaImage, SystemControlKind};

use scene::{FrameLayout, Slot};
use shapes::{Symbol, draw_symbol, rrect, solid};
use text::{FontKind, Fonts};

pub use scene::{
    ClockText, DockScene, DragVisual, HitTarget, Tooltip, VolumeHud, hit_test, is_magnifiable,
    item_base_size, item_specs, preferred_size, recycle_bin_icon_id,
};

use super::tokens::DockTokens;

/// Raw font files, loaded by `application` from the system (nothing is embedded or redistributed).
pub struct DockFonts {
    /// Segoe UI Variable / Segoe UI.
    pub text: Vec<u8>,
    /// Segoe Fluent Icons, fallback Segoe MDL2 Assets. `None` draws the own vector symbols.
    pub symbols: Option<Vec<u8>>,
}

#[derive(Debug, thiserror::Error)]
pub enum PainterError {
    #[error("text font is not a valid TrueType/OpenType file")]
    InvalidTextFont,
}

/// Scaled bitmaps of one app icon; `source` identifies the `Arc` they came from.
struct IconEntry {
    source: usize,
    by_size: HashMap<u32, Pixmap>,
}

const ICON_SIZES_PER_APP: usize = 64;

pub struct DockPainter {
    fonts: Fonts,
    pix: Option<Pixmap>,
    layout: FrameLayout,
    icons: HashMap<AppId, IconEntry>,
    mask: Option<Mask>,
    mask_key: Option<[i32; 5]>,
}

impl DockPainter {
    pub fn new(fonts: DockFonts) -> Result<Self, PainterError> {
        let text = FontVec::try_from_vec(fonts.text).map_err(|_| PainterError::InvalidTextFont)?;
        let symbols = fonts.symbols.and_then(|b| match FontVec::try_from_vec(b) {
            Ok(f) => Some(f),
            Err(_) => {
                tracing::warn!("symbol font is invalid; using own vector symbols");
                None
            }
        });
        Ok(Self {
            fonts: Fonts::new(text, symbols),
            pix: None,
            layout: FrameLayout::default(),
            icons: HashMap::new(),
            mask: None,
            mask_key: None,
        })
    }

    /// Paints one frame as premultiplied BGRA. Allocates the output buffer; use
    /// [`DockPainter::paint_into`] to reuse one.
    pub fn paint(&mut self, scene: &DockScene) -> BgraFrame {
        let mut out = Vec::new();
        let (w, h) = self.paint_into(scene, &mut out);
        match BgraFrame::new(w, h, out) {
            Some(f) => f,
            // Length is w*h*4 by construction in `paint_into`.
            None => unreachable!("frame buffer length matches its dimensions"),
        }
    }

    /// Like `paint`, writing premultiplied BGRA into `out` (resized, capacity reused).
    pub fn paint_into(&mut self, scene: &DockScene, out: &mut Vec<u8>) -> (u32, u32) {
        let mut lay = std::mem::take(&mut self.layout);
        lay.compute(scene);
        let (w, h) = (lay.w, lay.h);
        let reuse = self
            .pix
            .as_ref()
            .is_some_and(|p| p.width() == w && p.height() == h);
        if !reuse {
            self.pix = Pixmap::new(w, h);
        }
        let Some(mut pix) = self.pix.take() else {
            self.layout = lay;
            out.clear();
            return (0, 0);
        };
        pix.fill(Color::TRANSPARENT);
        let t = lay.tokens().clone();
        {
            let mut cx = Ctx {
                pix: &mut pix,
                fonts: &mut self.fonts,
                icons: &mut self.icons,
                scene,
                lay: &lay,
                t: &t,
            };
            cx.shadow(&mut self.mask, &mut self.mask_key);
            cx.capsule();
            cx.tray_scrim();
            cx.control_pill();
            // The hovered item last: a grown icon ("Crescer") stays over its neighbours.
            let top = scene
                .hover
                .filter(|&i| scene.drag.is_none() && i < scene.items.len());
            for i in (0..scene.items.len())
                .filter(|&i| Some(i) != top)
                .chain(top)
            {
                cx.item(i);
            }
            cx.drop_marker();
            cx.tooltip();
            cx.hud();
        }
        out.clear();
        out.reserve(pix.data().len());
        out.extend(
            pix.data()
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|p| [p[2], p[1], p[0], p[3]]),
        );
        self.pix = Some(pix);
        self.layout = lay;
        (w, h)
    }
}

struct Ctx<'a> {
    pix: &'a mut Pixmap,
    fonts: &'a mut Fonts,
    icons: &'a mut HashMap<AppId, IconEntry>,
    scene: &'a DockScene,
    lay: &'a FrameLayout,
    t: &'a DockTokens,
}

fn vgrad(
    top: crate::config::Rgba,
    bottom: crate::config::Rgba,
    y0: f32,
    y1: f32,
) -> Paint<'static> {
    let mut p = Paint {
        anti_alias: true,
        ..Paint::default()
    };
    match LinearGradient::new(
        Point::from_xy(0.0, y0),
        Point::from_xy(0.0, y1),
        vec![
            GradientStop::new(0.0, shapes::color(top)),
            GradientStop::new(1.0, shapes::color(bottom)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        Some(s) => p.shader = s,
        None => p.set_color(shapes::color(top)),
    }
    p
}

impl Ctx<'_> {
    fn shadow(&mut self, mask: &mut Option<Mask>, key: &mut Option<[i32; 5]>) {
        let (m, p, c) = (&self.t.metrics, &self.t.palette, self.lay.capsule);
        if p.shadow.a == 0 || m.shadow_extent <= 0.0 {
            return;
        }
        let (w, h) = (self.pix.width(), self.pix.height());
        let r = self.t.capsule_radius();
        // Only the part outside the capsule is shaded, so the glass is not darkened from behind.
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
        const LAYERS: u32 = 4;
        for i in 1..=LAYERS {
            let e = m.shadow_extent * i as f32 / LAYERS as f32;
            if let Some(path) = rrect(
                c.l - e,
                c.t - e + m.shadow_offset_y,
                c.w() + 2.0 * e,
                c.h() + 2.0 * e,
                r + e,
            ) {
                self.pix.fill_path(
                    &path,
                    &paint,
                    FillRule::Winding,
                    Transform::identity(),
                    Some(mk),
                );
            }
        }
    }

    fn capsule(&mut self) {
        let (m, p, c) = (&self.t.metrics, &self.t.palette, self.lay.capsule);
        let r = self.t.capsule_radius();
        if let Some(path) = rrect(c.l, c.t, c.w(), c.h(), r) {
            let paint = vgrad(p.capsule_top, p.capsule_bottom, c.t, c.b);
            self.pix.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
        let bw = m.border_width.max(1.0);
        let half = bw / 2.0;
        if let Some(path) = rrect(c.l + half, c.t + half, c.w() - bw, c.h() - bw, r - half) {
            let paint = vgrad(p.border_top, p.border_bottom, c.t, c.b);
            let stroke = Stroke {
                width: bw,
                ..Stroke::default()
            };
            self.pix
                .stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }

    fn fill_rrect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, col: crate::config::Rgba) {
        if let Some(path) = rrect(x, y, w, h, r) {
            self.pix.fill_path(
                &path,
                &solid(col),
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }

    fn stroke_rrect(
        &mut self,
        [x, y, w, h]: [f32; 4],
        r: f32,
        width: f32,
        col: crate::config::Rgba,
    ) {
        if let Some(path) = rrect(x, y, w, h, r) {
            let stroke = Stroke {
                width,
                ..Stroke::default()
            };
            self.pix
                .stroke_path(&path, &solid(col), &stroke, Transform::identity(), None);
        }
    }

    fn item(&mut self, i: usize) {
        let scene = self.scene;
        let mut sl = self.lay.slots[i];
        let mut opacity = 1.0;
        if let Some(d) = scene.drag.filter(|d| d.index == i) {
            sl.x += d.dx * self.t.scale;
            sl.y_top = (sl.y_top + d.dy * self.t.scale).max(0.0);
            opacity = d.opacity.clamp(0.0, 1.0);
        }
        let hovered = scene.hover == Some(i) && scene.drag.is_none();
        let pressed = scene.pressed == Some(i) && scene.drag.is_none();
        let grown = sl.size > sl.base + 0.5;
        match &scene.items[i] {
            DockItem::Divider => self.divider(&sl),
            DockItem::Start => self.shell_button(&sl, Symbol::Start, hovered, pressed, grown),
            DockItem::Search => self.shell_button(&sl, Symbol::Search, hovered, pressed, grown),
            DockItem::TaskView => self.shell_button(&sl, Symbol::TaskView, hovered, pressed, grown),
            DockItem::Settings => self.shell_button(&sl, Symbol::Settings, hovered, pressed, grown),
            DockItem::App(app) => {
                self.app(&sl, &app.app_id, hovered, pressed, grown, opacity);
                self.running_indicator(&sl, app);
            }
            DockItem::RecycleBin { full } => {
                let id = recycle_bin_icon_id(*full);
                if scene.icons.contains_key(&id) {
                    self.app(&sl, &id, hovered, pressed, grown, opacity);
                } else {
                    self.tile_button(&sl, Symbol::Trash, hovered, pressed, grown);
                }
            }
            DockItem::SystemControl(kind) => {
                let sym = self.control_symbol(*kind);
                self.control(&sl, sym, hovered, pressed);
            }
            DockItem::Clock => self.clock(&sl, hovered, pressed),
            DockItem::ShowDesktop => self.show_desktop(&sl, hovered, pressed),
            DockItem::Minimized { app_id, .. } => {
                self.app(&sl, app_id, hovered, pressed, grown, opacity)
            }
        }
        if scene.keyboard_focus == Some(i) {
            self.focus_ring(i, &sl);
        }
    }

    /// The system controls (^, network, volume, language...) share one compact rounded chip,
    /// slightly lighter than the capsule; the clock stays outside it.
    fn control_pill(&mut self) {
        let Some([x, y, w, h]) = self.pill_rect() else {
            return;
        };
        let p = self.t.palette;
        let fill = if p.tile_fill.a > 0 {
            p.tile_fill
        } else {
            p.hover_fill
        };
        self.fill_rrect(x, y, w, h, h / 2.0, fill);
        if p.tile_border.a > 0 {
            self.stroke_rrect(
                [x + 0.5, y + 0.5, w - 1.0, h - 1.0],
                h / 2.0,
                1.0,
                p.tile_border,
            );
        }
    }

    /// Chip around the first..last system control, `None` without controls.
    fn pill_rect(&self) -> Option<[f32; 4]> {
        let slots = self.lay.slots.iter().zip(&self.scene.items);
        let mut controls = slots.filter(|(_, it)| matches!(it, DockItem::SystemControl(_)));
        let (first, _) = controls.next()?;
        let last = controls.next_back().map_or(first, |(sl, _)| sl);
        let pad = self.lay.gap / 2.0;
        let h = first.size + pad;
        let (l, r) = (first.x - pad, last.x + last.size + pad);
        Some([l, self.lay.row_center_y - h / 2.0, r - l, h])
    }

    fn divider(&mut self, sl: &Slot) {
        let (m, c) = (&self.t.metrics, self.lay.capsule);
        let w = m.divider_width.max(1.0).round();
        let x = (sl.x + sl.size / 2.0 - w / 2.0).round();
        // Inside the control chip the divider is a short tick of the chip's height.
        let (top, h) = match self.pill_rect() {
            Some([px, py, pw, ph]) if x > px && x < px + pw => (py + ph * 0.25, ph * 0.5),
            _ => (c.t + m.divider_inset, c.h() - 2.0 * m.divider_inset),
        };
        self.glyph_scrim([x, top, w, h], w / 2.0, w);
        if let Some(r) = SkRect::from_xywh(x, top, w, h) {
            let mut p = Paint::default();
            p.set_color(shapes::color(self.t.palette.divider));
            self.pix.fill_rect(r, &p, Transform::identity(), None);
        }
    }

    /// Size/top of a tile item after the pressed shrink (around its center).
    fn pressed_box(&self, sl: &Slot, pressed: bool) -> (f32, f32, f32) {
        if !pressed {
            return (sl.x, sl.y_top, sl.size);
        }
        let s = sl.size * self.t.pressed_scale;
        let d = (sl.size - s) / 2.0;
        (sl.x + d, sl.y_top + d, s)
    }

    fn tile_button(&mut self, sl: &Slot, sym: Symbol, hovered: bool, pressed: bool, grown: bool) {
        let (x, y, s) = self.pressed_box(sl, pressed);
        let r = self.t.tile_radius(s);
        let p = self.t.palette;
        self.glyph_scrim([x, y, s, s], r, 0.0);
        if self.t.tiles {
            self.fill_rrect(x, y, s, s, r, p.tile_fill);
            self.stroke_rrect([x + 0.5, y + 0.5, s - 1.0, s - 1.0], r, 1.0, p.tile_border);
        }
        if pressed {
            self.fill_rrect(x, y, s, s, r, p.pressed_fill);
        } else if hovered && !grown {
            self.fill_rrect(x, y, s, s, r, p.hover_fill);
        }
        self.symbol(sym, x + s / 2.0, y + s / 2.0, s * 0.46);
    }

    /// Start, Search, Task View and Settings: a glyph on the same subtle tile as the other
    /// tiles in every theme (the icon style decides, never the theme), highlight on top.
    fn shell_button(&mut self, sl: &Slot, sym: Symbol, hovered: bool, pressed: bool, grown: bool) {
        let (x, y, s) = self.pressed_box(sl, pressed);
        let (r, p) = (self.t.tile_radius(s), self.t.palette);
        self.glyph_scrim([x, y, s, s], r, 0.0);
        if self.t.tiles {
            self.fill_rrect(x, y, s, s, r, p.tile_fill);
        }
        if pressed {
            self.fill_rrect(x, y, s, s, r, p.pressed_fill);
        } else if hovered && !grown {
            self.fill_rrect(x, y, s, s, r, p.hover_fill);
        }
        let (cx, cy) = (x + s / 2.0, y + s / 2.0);
        match sym {
            Symbol::Start => self.start_mark(cx, cy, s * 0.6),
            // Fluent glyphs fill about 85% of their em box: 0.7 em matches the 0.6 Start mark.
            _ => self.symbol(sym, cx, cy, s * 0.7),
        }
    }

    /// The system Start button's mark: 2x2 rounded squares in the Windows blue. Represents
    /// that button only (DESIGN section 16).
    fn start_mark(&mut self, cx: f32, cy: f32, size: f32) {
        let gap = size * 0.06;
        let q = (size - gap) / 2.0;
        let (x0, y0) = (cx - size / 2.0, cy - size / 2.0);
        let paint = vgrad(
            self.t.palette.start_top,
            self.t.palette.start_bottom,
            y0,
            y0 + size,
        );
        for (dx, dy) in [
            (0.0, 0.0),
            (q + gap, 0.0),
            (0.0, q + gap),
            (q + gap, q + gap),
        ] {
            if let Some(path) = rrect(x0 + dx, y0 + dy, q, q, q * 0.12) {
                self.pix.fill_path(
                    &path,
                    &paint,
                    FillRule::Winding,
                    Transform::identity(),
                    None,
                );
            }
        }
    }

    fn control(&mut self, sl: &Slot, sym: Symbol, hovered: bool, pressed: bool) {
        let (x, s) = (sl.x, sl.size);
        let y = self.lay.row_center_y - s / 2.0;
        let p = self.t.palette;
        if pressed {
            self.fill_rrect(x, y, s, s, s * 0.3, p.pressed_fill);
        } else if hovered {
            self.fill_rrect(x, y, s, s, s * 0.3, p.hover_fill);
        }
        self.symbol(
            sym,
            x + s / 2.0,
            y + s / 2.0,
            self.t.metrics.system_icon_size,
        );
    }

    fn control_symbol(&self, kind: SystemControlKind) -> Symbol {
        match kind {
            SystemControlKind::Volume => match self.scene.audio {
                Some(a) if a.muted => Symbol::Muted,
                Some(a) => Symbol::Volume(volume_bars(a.level)),
                None => Symbol::Volume(2),
            },
            SystemControlKind::Microphone => Symbol::Microphone,
            SystemControlKind::Network => Symbol::Network,
            SystemControlKind::Language => Symbol::Language,
            SystemControlKind::Battery => Symbol::Battery,
            SystemControlKind::TrayOverflow => Symbol::TrayOverflow,
        }
    }

    /// Symbol font glyph when the font has it, otherwise the own vector shape.
    fn symbol(&mut self, sym: Symbol, cx: f32, cy: f32, size: f32) {
        self.symbol_in(sym, cx, cy, size, self.t.palette.glyph);
    }

    fn symbol_in(&mut self, sym: Symbol, cx: f32, cy: f32, size: f32, col: crate::config::Rgba) {
        let ch = [sym.codepoint(), sym.legacy_codepoint()]
            .into_iter()
            .flatten()
            .find(|c| self.fonts.symbol_available(*c));
        if let Some(ch) = ch {
            let s = ch.to_string();
            let w = self.fonts.measure(FontKind::Symbols, &s, size);
            let (asc, desc) = self.fonts.vmetrics(FontKind::Symbols, size);
            self.fonts.draw(
                self.pix,
                FontKind::Symbols,
                &s,
                (cx - w / 2.0, cy + (asc + desc) / 2.0, size),
                col,
            );
        } else {
            draw_symbol(self.pix, sym, cx, cy, size, col);
        }
    }

    fn app(
        &mut self,
        sl: &Slot,
        id: &AppId,
        hovered: bool,
        pressed: bool,
        grown: bool,
        alpha: f32,
    ) {
        let (x, y, s) = self.pressed_box(sl, pressed);
        let p = self.t.palette;
        let r = self.t.tile_radius(s);
        if pressed {
            self.fill_rrect(x, y, s, s, r, p.pressed_fill);
        } else if hovered && !grown {
            self.fill_rrect(x, y, s, s, r, p.hover_fill);
        }
        let px = s.round().max(1.0) as u32;
        let (dx, dy) = ((x + (s - px as f32) / 2.0).round() as i32, y.round() as i32);
        let opacity = if pressed { 0.85 } else { 1.0 } * alpha;
        let drawn = match self.scene.icons.get(id) {
            Some(img) => match scaled_icon(self.icons, id, img, px) {
                Some(bmp) => {
                    let pp = PixmapPaint {
                        opacity,
                        quality: FilterQuality::Bilinear,
                        ..PixmapPaint::default()
                    };
                    self.pix
                        .draw_pixmap(dx, dy, bmp.as_ref(), &pp, Transform::identity(), None);
                    true
                }
                None => false,
            },
            None => false,
        };
        if !drawn {
            // Project-owned generic icon until the real one arrives (no glyph, no emoji).
            self.fill_rrect(x, y, s, s, r, p.tile_fill);
            self.stroke_rrect(
                [x + s * 0.28, y + s * 0.28, s * 0.44, s * 0.44],
                s * 0.1,
                (s * 0.06).max(1.0),
                p.text_secondary,
            );
        }
    }

    fn running_indicator(&mut self, sl: &Slot, app: &crate::core::AppItem) {
        let p = self.t.palette;
        if self.scene.show_running_indicator && app.running {
            let m = &self.t.metrics;
            let focused = self.scene.foreground.as_ref() == Some(&app.app_id);
            let (w, col) = if focused {
                (m.indicator_active_width, p.accent)
            } else if self.scene.running_indicator_line {
                (m.indicator_active_width, p.indicator_dot)
            } else {
                (m.indicator_size, p.indicator_dot)
            };
            let cx = sl.x + sl.size / 2.0;
            let cy = self.lay.capsule.b - m.indicator_bottom_inset;
            let (x, y, h) = (cx - w / 2.0, cy - m.indicator_size / 2.0, m.indicator_size);
            self.glyph_scrim([x, y, w, h], h / 2.0, self.t.scale);
            self.fill_rrect(x, y, w, h, h / 2.0, col);
            if let (true, Some(outline)) = (focused, p.accent_outline) {
                self.stroke_rrect([x, y, w, h], h / 2.0, 1.0, outline);
            }
        }
    }

    fn clock(&mut self, sl: &Slot, hovered: bool, pressed: bool) {
        let (m, p, c) = (self.t.metrics, self.t.palette, self.lay.capsule);
        if pressed || hovered {
            let col = if pressed {
                p.pressed_fill
            } else {
                p.hover_fill
            };
            self.fill_rrect(
                sl.x,
                c.t + m.divider_inset * 0.5,
                sl.size,
                c.h() - m.divider_inset,
                m.indicator_bottom_inset * 1.5,
                col,
            );
        }
        let mid = c.t + c.h() / 2.0;
        let mut px = m.clock_font_size;
        let clock = &self.scene.clock;
        let widest = self
            .fonts
            .measure(FontKind::Text, &clock.time, px)
            .max(self.fonts.measure(FontKind::Text, &clock.date, px * 0.92));
        let room = sl.size - m.icon_spacing;
        if widest > room && widest > 0.0 {
            px *= (room / widest).max(0.7);
        }
        let lh = px * 1.2;
        let cx = sl.x + sl.size / 2.0;
        // A short bar shows the time only, as the taskbar does when the date does not fit.
        let two_lines = 2.0 * lh <= c.h() * 0.8;
        let time_base = if two_lines {
            mid - lh / 2.0 + 0.35 * px
        } else {
            mid + 0.35 * px
        };
        let date = (
            &clock.date,
            px * 0.92,
            mid + lh / 2.0 + 0.35 * px * 0.92,
            p.text_secondary,
        );
        for (txt, size, base, col) in [(&clock.time, px, time_base, p.text_primary)]
            .into_iter()
            .chain(two_lines.then_some(date))
        {
            let w = self.fonts.measure(FontKind::Text, txt, size);
            self.fonts.draw(
                self.pix,
                FontKind::Text,
                txt,
                (cx - w / 2.0, base, size),
                col,
            );
        }
    }

    fn show_desktop(&mut self, sl: &Slot, hovered: bool, pressed: bool) {
        let (m, p, c) = (self.t.metrics, self.t.palette, self.lay.capsule);
        let inset = m.divider_inset * 0.5;
        if pressed || hovered {
            let col = if pressed {
                p.pressed_fill
            } else {
                p.hover_fill
            };
            self.fill_rrect(
                sl.x,
                c.t + inset,
                sl.size,
                c.h() - 2.0 * inset,
                sl.size / 2.0,
                col,
            );
        }
        // At rest the divider before it is the only mark (one line, not two); the narrow
        // sliver, like the native button, shows on hover/press. No icon.
        if !(hovered || pressed) {
            return;
        }
        let w = (sl.size * 0.3).max(2.0);
        let col = p.text_secondary;
        let sliver = [sl.x + (sl.size - w) / 2.0, c.t + m.divider_inset];
        self.glyph_scrim(
            [sliver[0], sliver[1], w, c.h() - 2.0 * m.divider_inset],
            w / 2.0,
            self.t.scale,
        );
        self.fill_rrect(
            sl.x + (sl.size - w) / 2.0,
            c.t + m.divider_inset,
            w,
            c.h() - 2.0 * m.divider_inset,
            w / 2.0,
            col,
        );
    }

    fn focus_ring(&mut self, i: usize, sl: &Slot) {
        let (m, p, c) = (self.t.metrics, self.t.palette, self.lay.capsule);
        let g = m.focus_ring_gap;
        let (x, y, w, h) = if is_magnifiable(&self.scene.items[i]) {
            (sl.x, sl.y_top, sl.size, sl.size)
        } else {
            (
                sl.x,
                c.t + m.divider_inset * 0.5,
                sl.size,
                c.h() - m.divider_inset,
            )
        };
        self.stroke_rrect(
            [x - g, y - g, w + 2.0 * g, h + 2.0 * g],
            self.t.tile_radius(w) + g,
            m.focus_ring_width,
            p.focus_ring,
        );
    }

    /// Accent bar where an Explorer drop would land.
    fn drop_marker(&mut self) {
        let Some(x_dip) = self.scene.drop_marker else {
            return;
        };
        let (m, c) = (self.t.metrics, self.lay.capsule);
        let w = (m.focus_ring_width * 1.5).max(2.0);
        let x = self.lay.origin_x + x_dip * self.t.scale - w / 2.0;
        let h = c.h() - 2.0 * m.divider_inset * 0.6;
        self.fill_rrect(
            x,
            c.t + (c.h() - h) / 2.0,
            w,
            h,
            w / 2.0,
            self.t.palette.accent,
        );
    }

    fn tooltip(&mut self) {
        let Some(tip) = &self.scene.tooltip else {
            return;
        };
        if self.scene.hud.is_some_and(|h| h.anchor == tip.anchor) {
            return;
        }
        let Some(sl) = self.lay.slots.get(tip.anchor).copied() else {
            return;
        };
        let (m, p) = (self.t.metrics, self.t.palette);
        let tw = self
            .fonts
            .measure(FontKind::Text, &tip.text, m.tooltip_font_size);
        let (w, h) = (tw + 2.0 * m.tooltip_pad_x, self.t.tooltip_height());
        let cx = sl.x + sl.size / 2.0;
        let fw = self.pix.width() as f32;
        let x = (cx - w / 2.0).clamp(
            m.shadow_extent,
            (fw - w - m.shadow_extent).max(m.shadow_extent),
        );
        let y = (sl.y_top - m.tooltip_gap - h).max(0.0);
        self.fill_rrect(x, y, w, h, h / 2.0, p.tooltip_bg);
        self.stroke_rrect(
            [x + 0.5, y + 0.5, w - 1.0, h - 1.0],
            h / 2.0,
            1.0,
            p.tooltip_border,
        );
        let px = m.tooltip_font_size;
        self.fonts.draw(
            self.pix,
            FontKind::Text,
            &tip.text,
            (x + m.tooltip_pad_x, y + h / 2.0 + 0.35 * px, px),
            p.tooltip_text,
        );
    }
}

impl Ctx<'_> {
    /// Volume HUD: symbol, level bar and "N%" in a tooltip-sized pill above the volume item.
    fn hud(&mut self) {
        let Some(hud) = self.scene.hud else { return };
        let Some(sl) = self.lay.slots.get(hud.anchor).copied() else {
            return;
        };
        let (m, mut p) = (self.t.metrics, self.t.palette);
        let k = hud.opacity.clamp(0.0, 1.0);
        for col in [
            &mut p.tooltip_bg,
            &mut p.tooltip_border,
            &mut p.tooltip_text,
            &mut p.accent,
            &mut p.hud_track,
            &mut p.glyph,
        ] {
            col.a = (col.a as f32 * k).round() as u8;
        }
        let level = if hud.level.is_finite() {
            hud.level.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let pct = format!("{}%", (level * 100.0).round() as u32);
        let px = m.tooltip_font_size;
        // Width of "100%" so the pill keeps its size while the level moves.
        let text_w = self.fonts.measure(FontKind::Text, "100%", px);
        let pad = m.tooltip_pad_x;
        let h = self.t.hud_height();
        let w = pad + m.hud_icon_size + pad * 0.8 + m.hud_bar_width + pad * 0.8 + text_w + pad;
        let fw = self.pix.width() as f32;
        let cx = sl.x + sl.size / 2.0;
        let x = (cx - w / 2.0).clamp(
            m.shadow_extent,
            (fw - w - m.shadow_extent).max(m.shadow_extent),
        );
        let y = (self.lay.capsule.t - m.tooltip_gap - h).max(0.0);
        self.fill_rrect(x, y, w, h, h / 2.0, p.tooltip_bg);
        self.stroke_rrect(
            [x + 0.5, y + 0.5, w - 1.0, h - 1.0],
            h / 2.0,
            1.0,
            p.tooltip_border,
        );
        let mid = y + h / 2.0;
        // Muted comes from the mute state only; level 0 is the speaker without waves.
        let sym = if hud.muted {
            Symbol::Muted
        } else {
            Symbol::Volume(volume_bars(level))
        };
        self.symbol_in(
            sym,
            x + pad + m.hud_icon_size / 2.0,
            mid,
            m.hud_icon_size,
            p.glyph,
        );
        let bx = x + pad + m.hud_icon_size + pad * 0.8;
        let bh = m.hud_bar_height;
        self.fill_rrect(
            bx,
            mid - bh / 2.0,
            m.hud_bar_width,
            bh,
            bh / 2.0,
            p.hud_track,
        );
        let filled = if hud.muted { 0.0 } else { level };
        if filled > 0.0 {
            let fill_w = (m.hud_bar_width * filled).max(bh);
            self.fill_rrect(bx, mid - bh / 2.0, fill_w, bh, bh / 2.0, p.accent);
        }
        let tx = bx + m.hud_bar_width + pad * 0.8;
        let tw = self.fonts.measure(FontKind::Text, &pct, px);
        self.fonts.draw(
            self.pix,
            FontKind::Text,
            &pct,
            (tx + text_w - tw, mid + 0.35 * px, px),
            p.tooltip_text,
        );
    }
}

/// Number of speaker waves for a level (0..=3), shared by the volume item and the HUD.
fn volume_bars(level: f32) -> u8 {
    if level > 0.66 {
        3
    } else if level > 0.33 {
        2
    } else {
        u8::from(level > 0.0)
    }
}

/// Icon scaled to `px` x `px` (premultiplied), cached per (app, integer size). The cache entry is
/// reset when the app's source bitmap changes.
fn scaled_icon<'a>(
    cache: &'a mut HashMap<AppId, IconEntry>,
    id: &AppId,
    img: &std::sync::Arc<RgbaImage>,
    px: u32,
) -> Option<&'a Pixmap> {
    let source = std::sync::Arc::as_ptr(img) as usize;
    let entry = cache.entry(id.clone()).or_insert_with(|| IconEntry {
        source,
        by_size: HashMap::new(),
    });
    if entry.source != source || entry.by_size.len() >= ICON_SIZES_PER_APP {
        entry.source = source;
        entry.by_size.clear();
    }
    match entry.by_size.entry(px) {
        Entry::Occupied(o) => Some(o.into_mut()),
        Entry::Vacant(v) => {
            let mut src = Pixmap::new(img.width(), img.height())?;
            for (d, s) in src
                .data_mut()
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(img.pixels().as_chunks::<4>().0)
            {
                let a = s[3] as u32;
                d[0] = ((s[0] as u32 * a + 127) / 255) as u8;
                d[1] = ((s[1] as u32 * a + 127) / 255) as u8;
                d[2] = ((s[2] as u32 * a + 127) / 255) as u8;
                d[3] = s[3];
            }
            // Halve first while the source is over twice the target: one bilinear/bicubic pass
            // samples too few source pixels on big downscales and leaves stair-stepped edges.
            while src.width() > px * 2 && src.height() > px * 2 {
                src = resample(
                    &src,
                    src.width() / 2,
                    src.height() / 2,
                    FilterQuality::Bilinear,
                )?;
            }
            let bmp = if src.width() == px && src.height() == px {
                src
            } else {
                resample(&src, px, px, FilterQuality::Bicubic)?
            };
            Some(v.insert(bmp))
        }
    }
}

fn resample(src: &Pixmap, w: u32, h: u32, quality: FilterQuality) -> Option<Pixmap> {
    let mut dst = Pixmap::new(w, h)?;
    let pp = PixmapPaint {
        quality,
        ..PixmapPaint::default()
    };
    let tf = Transform::from_scale(
        w as f32 / src.width() as f32,
        h as f32 / src.height() as f32,
    );
    dst.draw_pixmap(0, 0, src.as_ref(), &pp, tf, None);
    Some(dst)
}

/// Rest box of every item, `[left, top, right, bottom]` in frame px: the slot the hit-test
/// uses, without magnification. Icon items are their square; the others span the capsule.
/// For UI Automation bounding rectangles (ADR-022).
pub fn item_rects(scene: &DockScene) -> Vec<[f32; 4]> {
    let mut f = FrameLayout::default();
    f.compute(scene);
    let (cap, m) = (f.capsule, f.tokens().metrics);
    let row_top = f.row_center_y - m.icon_size / 2.0;
    f.slots
        .iter()
        .zip(&scene.items)
        .map(|(sl, it)| {
            let (t, b) = if is_magnifiable(it) {
                (row_top, row_top + sl.base)
            } else {
                (cap.t, cap.b)
            };
            [sl.rest_x, t, sl.rest_x + sl.rest_size, b]
        })
        .collect()
}

/// Drawn box of every item with magnification, `[left, top, right, bottom]` in frame px
/// (the minimized section's live thumbnails follow it).
pub fn item_boxes(scene: &DockScene) -> Vec<[f32; 4]> {
    let mut f = FrameLayout::default();
    f.compute(scene);
    f.slots
        .iter()
        .map(|sl| [sl.x, sl.y_top, sl.x + sl.size, sl.y_top + sl.size])
        .collect()
}

#[cfg(test)]
mod tests;
