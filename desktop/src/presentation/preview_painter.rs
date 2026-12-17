//! Window previews (RF-019): layout, hover timing and CPU painter of the popup shown above a
//! running app on the Dock. No OS access: the live thumbnails are placed by the platform
//! adapter in the `thumb` rectangles computed here, over the pixels painted here.
//!
//! The popup reuses the island's dark material and colors ([`P`]); lengths are [`PM`],
//! PRELIMINARY working values like every token.

// Same glyph cache and shapes as the Dock painter (see `island_painter.rs` for the why).
// shortcut: third compile of two small files; share them once the Dock painter opens them.
#[allow(dead_code, clippy::duplicate_mod)]
#[path = "dock_painter/shapes.rs"]
mod shapes;
#[allow(dead_code, clippy::duplicate_mod)]
#[path = "dock_painter/text.rs"]
mod text;

use std::time::Duration;

use ab_glyph::FontVec;
use tiny_skia::{
    FillRule, FilterQuality, LineCap, Paint, PathBuilder, Pattern, Pixmap, SpreadMode, Stroke,
    Transform,
};

use crate::config::Rgba;
use crate::core::RgbaImage;
use shapes::{rrect, solid};
use text::{FontKind, Fonts};

pub use super::dock_painter::PainterError;
use super::island_painter::P;

/// Pointer away from both the icon and the popup before it closes.
pub const GRACE: Duration = Duration::from_millis(300);
/// Transport buttons under the cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaButton {
    Previous,
    PlayPause,
    Next,
}

/// Fade-in when motion is not reduced.
pub const FADE: Duration = Duration::from_millis(120);
/// At most this many window cards.
pub const MAX_CARDS: usize = 4;

/// Popup lengths in DIP. PRELIMINARY working values.
pub struct PreviewMetrics {
    /// Transparent margin around the panel for the soft shadow.
    pub margin: f32,
    pub padding: f32,
    pub radius: f32,
    pub card_w: f32,
    pub card_gap: f32,
    pub title_h: f32,
    pub title_font: f32,
    pub close: f32,
    pub thumb_h: f32,
    pub thumb_radius: f32,
    pub fallback_icon: f32,
    pub media_h: f32,
    pub media_button: f32,
    pub media_gap: f32,
    /// Space between the popup and the Dock frame.
    pub gap_above_dock: f32,
}

pub const PM: PreviewMetrics = PreviewMetrics {
    margin: 8.0,
    padding: 8.0,
    radius: 12.0,
    card_w: 216.0,
    card_gap: 6.0,
    title_h: 28.0,
    title_font: 12.0,
    close: 22.0,
    thumb_h: 124.0,
    thumb_radius: 6.0,
    fallback_icon: 48.0,
    media_h: 40.0,
    media_button: 30.0,
    media_gap: 18.0,
    gap_above_dock: 4.0,
};

/// Rectangle in physical px of the popup frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// One window card: the whole hover/click area, its title row, close button and the box
/// the thumbnail is fitted into.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CardRects {
    pub card: Rect,
    pub title: Rect,
    pub close: Rect,
    pub thumb: Rect,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreviewLayout {
    pub w: u32,
    pub h: u32,
    pub panel: Rect,
    pub cards: Vec<CardRects>,
    /// Previous, play/pause, next; present when the app owns the media session.
    pub media: Option<[(MediaButton, Rect); 3]>,
}

/// Geometry of a popup with `n` cards (clamped to 1..=MAX_CARDS) at `scale` px per DIP.
pub fn layout(n: usize, media: bool, scale: f32) -> PreviewLayout {
    let s = if scale > 0.0 { scale } else { 1.0 };
    let n = n.clamp(1, MAX_CARDS);
    let (m, pad) = (PM.margin * s, PM.padding * s);
    let card_w = PM.card_w * s;
    let card_h = (PM.title_h + PM.thumb_h) * s + pad;
    let gap = PM.card_gap * s;
    let panel_w = 2.0 * pad + n as f32 * card_w + (n - 1) as f32 * gap;
    let media_h = if media { PM.media_h * s } else { 0.0 };
    let panel_h = 2.0 * pad + card_h + media_h;
    let panel = Rect {
        x: m,
        y: m,
        w: panel_w,
        h: panel_h,
    };
    let cards = (0..n)
        .map(|i| {
            let x = panel.x + pad + i as f32 * (card_w + gap);
            let y = panel.y + pad;
            let title_h = PM.title_h * s;
            let close = PM.close * s;
            CardRects {
                card: Rect {
                    x,
                    y,
                    w: card_w,
                    h: card_h,
                },
                title: Rect {
                    x: x + pad,
                    y,
                    w: card_w - 2.0 * pad - close,
                    h: title_h,
                },
                close: Rect {
                    x: x + card_w - close - (title_h - close) / 2.0,
                    y: y + (title_h - close) / 2.0,
                    w: close,
                    h: close,
                },
                thumb: Rect {
                    x: x + pad,
                    y: y + title_h,
                    w: card_w - 2.0 * pad,
                    h: PM.thumb_h * s,
                },
            }
        })
        .collect();
    let media = media.then(|| {
        let b = PM.media_button * s;
        let g = PM.media_gap * s;
        let cx = panel.x + panel_w / 2.0;
        let cy = panel.y + panel_h - pad - media_h / 2.0;
        let at = |k: f32| Rect {
            x: cx + k * (b + g) - b / 2.0,
            y: cy - b / 2.0,
            w: b,
            h: b,
        };
        [
            (MediaButton::Previous, at(-1.0)),
            (MediaButton::PlayPause, at(0.0)),
            (MediaButton::Next, at(1.0)),
        ]
    });
    PreviewLayout {
        w: (panel_w + 2.0 * m).ceil() as u32,
        h: (panel_h + 2.0 * m).ceil() as u32,
        panel,
        cards,
        media,
    }
}

/// `source` (w, h) scaled to fit inside `bx`, centred, never upscaled past its own size.
/// Whole pixels, so the DWM destination rectangle is exact.
pub fn fit(source: (u32, u32), bx: Rect) -> Rect {
    let (sw, sh) = (source.0.max(1) as f32, source.1.max(1) as f32);
    let k = (bx.w / sw).min(bx.h / sh).min(1.0);
    let (w, h) = ((sw * k).floor().max(1.0), (sh * k).floor().max(1.0));
    Rect {
        x: (bx.x + (bx.w - w) / 2.0).round(),
        y: (bx.y + (bx.h - h) / 2.0).round(),
        w,
        h,
    }
}

/// Top-left of a `size` popup centred on `anchor_x` with its bottom `gap` px above
/// `anchor_top` (the Dock frame top), kept inside `work` (x, y, w, h). Physical px.
pub fn place(
    anchor_x: i32,
    anchor_top: i32,
    size: (u32, u32),
    gap: i32,
    work: (i32, i32, u32, u32),
) -> (i32, i32) {
    let (w, h) = (size.0 as i32, size.1 as i32);
    let (wx, wy, ww) = (work.0, work.1, work.2 as i32);
    let x = (anchor_x - w / 2).min(wx + ww - w).max(wx);
    let y = (anchor_top - gap - h).max(wy);
    (x, y)
}

/// Whether a GSMTC source id names this Dock app. GSMTC gives an AUMID or a bare exe name
/// (`Spotify.exe`); the Dock has a lowercase exe path or an AUMID, plus the exe of its window.
pub fn is_media_source(media_id: &str, app_id: &str, exe: Option<&str>) -> bool {
    fn stem(s: &str) -> &str {
        let file = s.rsplit(['\\', '/']).next().unwrap_or(s);
        file.get(file.len().saturating_sub(4)..)
            .filter(|ext| ext.eq_ignore_ascii_case(".exe"))
            .map_or(file, |_| &file[..file.len() - 4])
    }
    let media = media_id.trim();
    if media.is_empty() {
        return false;
    }
    if media.eq_ignore_ascii_case(app_id) {
        return true;
    }
    // An AUMID (has '!') matches only verbatim.
    if media.contains('!') {
        return false;
    }
    let m = stem(media);
    [Some(app_id), exe]
        .into_iter()
        .flatten()
        .any(|p| !p.contains('!') && stem(p).eq_ignore_ascii_case(m))
}

// ---- hover timing ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    /// On an icon, waiting for the configured dwell.
    Dwelling,
    Open,
    /// Open, pointer away from icon and popup, waiting for `GRACE`.
    Grace,
}

/// What the controller does after a hover event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoverAction {
    Nothing,
    /// (Re)start the single timer for this long.
    Arm(Duration),
    /// Stop the timer.
    Disarm,
    Open,
    /// Already open: show the newly hovered app at once (also stops the timer).
    Switch,
    Close,
}

/// Pointer state of the preview. Pure, so the timing rules are tested without a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hover {
    phase: Phase,
    on_icon: bool,
    on_popup: bool,
}

impl Default for Hover {
    fn default() -> Self {
        Self {
            phase: Phase::Idle,
            on_icon: false,
            on_popup: false,
        }
    }
}

impl Hover {
    pub fn is_open(&self) -> bool {
        matches!(self.phase, Phase::Open | Phase::Grace)
    }

    /// Pointer entered an app icon with windows (`on`), or left it. `changed`: a different
    /// app than the one shown or awaited. `dwell`: rest before opening
    /// (`windows.preview_delay_ms`).
    pub fn icon(&mut self, on: bool, changed: bool, dwell: Duration) -> HoverAction {
        self.on_icon = on;
        match (self.phase, on) {
            (Phase::Idle, true) => {
                self.phase = Phase::Dwelling;
                HoverAction::Arm(dwell)
            }
            (Phase::Dwelling, true) if changed => HoverAction::Arm(dwell),
            (Phase::Dwelling, false) => {
                self.phase = Phase::Idle;
                HoverAction::Disarm
            }
            (Phase::Open | Phase::Grace, true) => {
                self.phase = Phase::Open;
                if changed {
                    HoverAction::Switch
                } else {
                    HoverAction::Disarm
                }
            }
            (Phase::Open, false) if !self.on_popup => {
                self.phase = Phase::Grace;
                HoverAction::Arm(GRACE)
            }
            _ => HoverAction::Nothing,
        }
    }

    /// Pointer entered or left the popup.
    pub fn popup(&mut self, inside: bool) -> HoverAction {
        self.on_popup = inside;
        match (self.phase, inside) {
            (Phase::Grace, true) => {
                self.phase = Phase::Open;
                HoverAction::Disarm
            }
            (Phase::Open, false) if !self.on_icon => {
                self.phase = Phase::Grace;
                HoverAction::Arm(GRACE)
            }
            _ => HoverAction::Nothing,
        }
    }

    /// The armed timer fired.
    pub fn timer(&mut self) -> HoverAction {
        match self.phase {
            Phase::Dwelling => {
                self.phase = Phase::Open;
                HoverAction::Open
            }
            Phase::Grace => self.close(),
            _ => HoverAction::Nothing,
        }
    }

    /// Closes at once (click, drag, menu, item list change).
    pub fn close(&mut self) -> HoverAction {
        let was = self.phase;
        *self = Self::default();
        match was {
            Phase::Idle => HoverAction::Nothing,
            Phase::Dwelling => HoverAction::Disarm,
            Phase::Open | Phase::Grace => HoverAction::Close,
        }
    }
}

// ---- painter ----

/// What is under the pointer in the popup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewHit {
    Card(usize),
    Close(usize),
    Media(MediaButton),
}

pub fn hit_test(lay: &PreviewLayout, x: i32, y: i32) -> Option<PreviewHit> {
    let (x, y) = (x as f32, y as f32);
    if let Some(m) = &lay.media
        && let Some((b, _)) = m.iter().find(|(_, r)| r.contains(x, y))
    {
        return Some(PreviewHit::Media(*b));
    }
    lay.cards.iter().enumerate().find_map(|(i, c)| {
        if c.close.contains(x, y) {
            Some(PreviewHit::Close(i))
        } else if c.card.contains(x, y) {
            Some(PreviewHit::Card(i))
        } else {
            None
        }
    })
}

/// One window card. `live`: a DWM thumbnail covers the thumb box; otherwise the app icon is
/// drawn there (minimized window or no thumbnail, RF-019 fallback).
pub struct PreviewCard<'a> {
    pub title: &'a str,
    pub live: bool,
}

pub struct PreviewScene<'a> {
    pub cards: &'a [PreviewCard<'a>],
    /// App icon (straight alpha) for fallback cards.
    pub icon: Option<&'a RgbaImage>,
    /// `Some(playing)` when the app owns the media session.
    pub media: Option<bool>,
    pub hover: Option<PreviewHit>,
    pub scale: f32,
}

pub struct PreviewPainter {
    fonts: Fonts,
    pix: Option<Pixmap>,
}

impl PreviewPainter {
    /// `text_font`: raw Segoe UI file bytes (nothing embedded).
    pub fn new(text_font: Vec<u8>) -> Result<Self, PainterError> {
        let text = FontVec::try_from_vec(text_font).map_err(|_| PainterError::InvalidTextFont)?;
        Ok(Self {
            fonts: Fonts::new(text, None),
            pix: None,
        })
    }

    /// Paints premultiplied BGRA into `out` (capacity reused); returns the layout used.
    pub fn paint_into(&mut self, scene: &PreviewScene, out: &mut Vec<u8>) -> PreviewLayout {
        let lay = layout(scene.cards.len(), scene.media.is_some(), scene.scale);
        if self
            .pix
            .as_ref()
            .is_none_or(|p| p.width() != lay.w || p.height() != lay.h)
        {
            self.pix = Pixmap::new(lay.w, lay.h);
        }
        out.clear();
        let Some(pix) = self.pix.as_mut() else {
            return lay;
        };
        pix.fill(tiny_skia::Color::TRANSPARENT);
        paint(pix, &mut self.fonts, scene, &lay);
        out.extend(
            pix.data()
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|p| [p[2], p[1], p[0], p[3]]),
        );
        lay
    }
}

fn fill_rrect(pix: &mut Pixmap, r: Rect, radius: f32, c: Rgba) {
    if let Some(p) = rrect(r.x, r.y, r.w, r.h, radius) {
        pix.fill_path(
            &p,
            &solid(c),
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
}

fn paint(pix: &mut Pixmap, fonts: &mut Fonts, scene: &PreviewScene, lay: &PreviewLayout) {
    let s = if scene.scale > 0.0 { scene.scale } else { 1.0 };
    let pn = lay.panel;
    // Soft shadow: a few widening translucent rings, then the panel.
    for i in (1..=3).rev() {
        let d = i as f32 * 2.0 * s;
        let r = Rect {
            x: pn.x - d,
            y: pn.y - d + 2.0 * s,
            w: pn.w + 2.0 * d,
            h: pn.h + 2.0 * d,
        };
        fill_rrect(pix, r, PM.radius * s + d, P.shadow);
    }
    fill_rrect(pix, pn, PM.radius * s, P.material);

    let px = PM.title_font * s;
    let (asc, desc) = fonts.vmetrics(FontKind::Text, px);
    for (i, (card, rects)) in scene.cards.iter().zip(&lay.cards).enumerate() {
        let hover_card =
            matches!(scene.hover, Some(PreviewHit::Card(j) | PreviewHit::Close(j)) if j == i);
        if hover_card {
            fill_rrect(pix, rects.card, PM.thumb_radius * s + 2.0 * s, P.button);
        }
        let t = rects.title;
        let title = ellipsize(fonts, card.title, px, t.w);
        let base = t.y + (t.h + asc + desc) / 2.0;
        fonts.draw(pix, FontKind::Text, &title, (t.x, base, px), P.text);

        let c = rects.close;
        if scene.hover == Some(PreviewHit::Close(i)) {
            fill_rrect(pix, c, c.w / 2.0, P.button_hover);
        }
        if hover_card {
            cross(pix, c, s, P.text);
        }

        // Opaque box under the thumbnail: DWM draws over it, and alpha 0 would click through.
        fill_rrect(pix, rects.thumb, PM.thumb_radius * s, P.placeholder);
        if !card.live
            && let Some(icon) = scene.icon
        {
            draw_icon(pix, icon, rects.thumb, PM.fallback_icon * s);
        }
    }

    if let (Some(playing), Some(buttons)) = (scene.media, &lay.media) {
        for (b, r) in buttons {
            let fill = if scene.hover == Some(PreviewHit::Media(*b)) {
                P.button_hover
            } else {
                P.button
            };
            fill_rrect(pix, *r, r.w / 2.0, fill);
            transport(pix, *b, playing, r, P.text);
        }
    }
}

/// "×" centred in `r`.
fn cross(pix: &mut Pixmap, r: Rect, s: f32, c: Rgba) {
    let (cx, cy, h) = (r.x + r.w / 2.0, r.y + r.h / 2.0, 4.0 * s);
    let mut pb = PathBuilder::new();
    pb.move_to(cx - h, cy - h);
    pb.line_to(cx + h, cy + h);
    pb.move_to(cx + h, cy - h);
    pb.line_to(cx - h, cy + h);
    if let Some(p) = pb.finish() {
        let stroke = Stroke {
            width: 1.4 * s,
            line_cap: LineCap::Round,
            ..Stroke::default()
        };
        pix.stroke_path(&p, &solid(c), &stroke, Transform::identity(), None);
    }
}

/// Vector transport glyphs, like the island's.
fn transport(pix: &mut Pixmap, b: MediaButton, playing: bool, r: &Rect, c: Rgba) {
    let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    let h = r.w * 0.42 / 2.0;
    let mut pb = PathBuilder::new();
    let tri = |pb: &mut PathBuilder, x0: f32, x1: f32| {
        pb.move_to(x0, cy - h * 0.8);
        pb.line_to(x1, cy);
        pb.line_to(x0, cy + h * 0.8);
        pb.close();
    };
    let bar = |pb: &mut PathBuilder, x: f32, w: f32, hh: f32| {
        if let Some(r) = tiny_skia::Rect::from_xywh(x, cy - hh, w, 2.0 * hh) {
            pb.push_rect(r);
        }
    };
    match b {
        MediaButton::PlayPause if playing => {
            bar(&mut pb, cx - h * 0.6, h * 0.42, h * 0.85);
            bar(&mut pb, cx + h * 0.18, h * 0.42, h * 0.85);
        }
        MediaButton::PlayPause => tri(&mut pb, cx - h * 0.55, cx + h * 0.85),
        MediaButton::Next => {
            tri(&mut pb, cx - h * 0.8, cx + h * 0.45);
            bar(&mut pb, cx + h * 0.5, h * 0.25, h * 0.8);
        }
        MediaButton::Previous => {
            tri(&mut pb, cx + h * 0.8, cx - h * 0.45);
            bar(&mut pb, cx - h * 0.75, h * 0.25, h * 0.8);
        }
    }
    if let Some(p) = pb.finish() {
        pix.fill_path(
            &p,
            &solid(c),
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
}

/// The app icon (straight alpha) scaled to `size`, centred in `bx`.
fn draw_icon(pix: &mut Pixmap, icon: &RgbaImage, bx: Rect, size: f32) {
    let Some(mut img) = Pixmap::new(icon.width(), icon.height()) else {
        return;
    };
    for (d, s) in img
        .data_mut()
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(icon.pixels().as_chunks::<4>().0)
    {
        let a = u32::from(s[3]);
        for c in 0..3 {
            d[c] = ((u32::from(s[c]) * a + 127) / 255) as u8;
        }
        d[3] = s[3];
    }
    let z = size / icon.width().max(icon.height()).max(1) as f32;
    let (w, h) = (icon.width() as f32 * z, icon.height() as f32 * z);
    let (x, y) = (bx.x + (bx.w - w) / 2.0, bx.y + (bx.h - h) / 2.0);
    let Some(r) = tiny_skia::Rect::from_xywh(x, y, w, h) else {
        return;
    };
    let paint = Paint {
        shader: Pattern::new(
            img.as_ref(),
            SpreadMode::Pad,
            FilterQuality::Bicubic,
            1.0,
            Transform::from_row(z, 0.0, 0.0, z, x, y),
        ),
        anti_alias: true,
        ..Paint::default()
    };
    pix.fill_rect(r, &paint, Transform::identity(), None);
}

/// `text` cut with "…" so it fits `max_w` pixels.
fn ellipsize(fonts: &mut Fonts, text: &str, px: f32, max_w: f32) -> String {
    if fonts.measure(FontKind::Text, text, px) <= max_w {
        return text.to_owned();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let s: String = chars.iter().collect::<String>().trim_end().to_owned() + "…";
        if fonts.measure(FontKind::Text, &s, px) <= max_w {
            return s;
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DWELL: Duration = Duration::from_millis(400);

    #[test]
    fn cards_sit_side_by_side_inside_the_panel() {
        for n in 1..=MAX_CARDS {
            let lay = layout(n, false, 1.5);
            assert_eq!(lay.cards.len(), n);
            for w in lay.cards.windows(2) {
                assert!(w[0].card.x + w[0].card.w < w[1].card.x);
            }
            for c in &lay.cards {
                let p = lay.panel;
                assert!(c.card.x >= p.x && c.card.x + c.card.w <= p.x + p.w + 0.01);
                assert!(
                    c.thumb.y >= c.title.y + c.title.h - 0.01,
                    "thumb under the title"
                );
                assert!(
                    c.close.x >= c.title.x + c.title.w - 0.01,
                    "close right of title"
                );
            }
            assert!(lay.w as f32 >= lay.panel.w + 2.0 * PM.margin * 1.5);
        }
        assert_eq!(layout(9, false, 1.0).cards.len(), MAX_CARDS);
        assert_eq!(layout(0, false, 1.0).cards.len(), 1);
    }

    #[test]
    fn media_row_adds_three_buttons_below_the_cards() {
        let plain = layout(2, false, 1.0);
        let lay = layout(2, true, 1.0);
        assert!(lay.h > plain.h);
        let m = lay.media.expect("media row");
        let card_bottom = lay.cards[0].card.y + lay.cards[0].card.h;
        assert!(m.iter().all(|(_, r)| r.y >= card_bottom));
        assert_eq!(
            hit_test(&lay, (m[1].1.x + 5.0) as i32, (m[1].1.y + 5.0) as i32),
            Some(PreviewHit::Media(MediaButton::PlayPause))
        );
    }

    #[test]
    fn hit_test_prefers_close_over_card() {
        let lay = layout(2, false, 1.0);
        let c = lay.cards[1];
        let at = |r: Rect| hit_test(&lay, (r.x + r.w / 2.0) as i32, (r.y + r.h / 2.0) as i32);
        assert_eq!(at(c.close), Some(PreviewHit::Close(1)));
        assert_eq!(at(c.thumb), Some(PreviewHit::Card(1)));
        assert_eq!(hit_test(&lay, 0, 0), None);
    }

    #[test]
    fn fit_keeps_aspect_and_never_upscales() {
        let bx = Rect {
            x: 10.0,
            y: 20.0,
            w: 200.0,
            h: 100.0,
        };
        let wide = fit((1920, 1080), bx);
        assert!((wide.w / wide.h - 1920.0 / 1080.0).abs() < 0.02);
        assert!(wide.w <= bx.w && wide.h <= bx.h);
        assert!(wide.x >= bx.x && wide.y >= bx.y);
        let tall = fit((300, 900), bx);
        assert_eq!(tall.h, 100.0);
        let tiny = fit((40, 20), bx);
        assert_eq!((tiny.w, tiny.h), (40.0, 20.0));
        assert_eq!((tiny.x, tiny.y), (90.0, 60.0));
    }

    #[test]
    fn place_centres_above_the_dock_and_clamps_to_the_work_area() {
        let work = (0, 0, 1920, 1040);
        assert_eq!(place(960, 1000, (400, 200), 4, work), (760, 796));
        assert_eq!(place(50, 1000, (400, 200), 4, work), (0, 796));
        assert_eq!(place(1900, 1000, (400, 200), 4, work), (1520, 796));
        // Too tall: stays inside the top edge.
        assert_eq!(place(960, 100, (400, 200), 4, work).1, 0);
        // Secondary monitor with a negative origin.
        assert_eq!(
            place(-1900, 1000, (400, 200), 4, (-1920, 0, 1920, 1040)).0,
            -1920
        );
    }

    #[test]
    fn media_source_matches_aumid_or_exe_name() {
        let spotify = r"c:\users\x\appdata\roaming\spotify\spotify.exe";
        assert!(is_media_source("Spotify.exe", spotify, None));
        assert!(is_media_source(
            "Spotify.exe",
            "Spotify.App!Main",
            Some(spotify)
        ));
        assert!(is_media_source("chrome", r"c:\p\chrome.exe", None));
        let zune = "Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic";
        assert!(is_media_source(zune, zune, None));
        assert!(!is_media_source(zune, r"c:\p\zunemusic.exe", None));
        assert!(!is_media_source("Spotify.exe", r"c:\p\chrome.exe", None));
        assert!(!is_media_source("", r"c:\p\chrome.exe", None));
    }

    #[test]
    fn hover_dwells_then_opens_and_switches_instantly() {
        let mut h = Hover::default();
        assert_eq!(h.icon(true, true, DWELL), HoverAction::Arm(DWELL));
        assert_eq!(
            h.icon(true, true, DWELL),
            HoverAction::Arm(DWELL),
            "other icon restarts"
        );
        assert_eq!(h.timer(), HoverAction::Open);
        assert!(h.is_open());
        assert_eq!(h.icon(true, true, DWELL), HoverAction::Switch);
        assert_eq!(h.icon(true, false, DWELL), HoverAction::Disarm);
    }

    #[test]
    fn hover_leaving_before_the_dwell_cancels() {
        let mut h = Hover::default();
        h.icon(true, true, DWELL);
        assert_eq!(h.icon(false, false, DWELL), HoverAction::Disarm);
        assert_eq!(h.timer(), HoverAction::Nothing);
        assert!(!h.is_open());
    }

    #[test]
    fn hover_grace_covers_the_trip_from_icon_to_popup() {
        let mut h = Hover::default();
        h.icon(true, true, DWELL);
        h.timer();
        assert_eq!(h.icon(false, false, DWELL), HoverAction::Arm(GRACE));
        assert_eq!(h.popup(true), HoverAction::Disarm);
        assert_eq!(h.timer(), HoverAction::Nothing, "stale timer is ignored");
        assert_eq!(h.popup(false), HoverAction::Arm(GRACE));
        assert_eq!(h.timer(), HoverAction::Close);
        assert!(!h.is_open());
    }

    #[test]
    fn hover_back_on_the_icon_during_grace_keeps_it_open() {
        let mut h = Hover::default();
        h.icon(true, true, DWELL);
        h.timer();
        h.icon(false, false, DWELL);
        assert_eq!(h.icon(true, false, DWELL), HoverAction::Disarm);
        assert!(h.is_open());
        assert_eq!(h.close(), HoverAction::Close);
        assert_eq!(h.close(), HoverAction::Nothing);
    }

    fn painter() -> Option<PreviewPainter> {
        let dir = std::path::PathBuf::from(
            std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into()),
        )
        .join("Fonts");
        let font = std::fs::read(dir.join("segoeui.ttf")).ok()?;
        PreviewPainter::new(font).ok()
    }

    #[test]
    fn paints_opaque_thumb_boxes_and_a_transparent_margin() {
        let Some(mut p) = painter() else {
            return; // no system font on this host
        };
        let icon = RgbaImage::new(2, 2, vec![255; 16]).expect("icon");
        let cards = [
            PreviewCard {
                title: "A very long window title that must be cut with an ellipsis",
                live: true,
            },
            PreviewCard {
                title: "Minimized",
                live: false,
            },
        ];
        let scene = PreviewScene {
            cards: &cards,
            icon: Some(&icon),
            media: Some(true),
            hover: Some(PreviewHit::Card(0)),
            scale: 1.0,
        };
        let mut out = Vec::new();
        let lay = p.paint_into(&scene, &mut out);
        assert_eq!(out.len(), (lay.w * lay.h * 4) as usize);
        let alpha = |x: f32, y: f32| out[((y as u32 * lay.w + x as u32) * 4 + 3) as usize];
        assert_eq!(alpha(0.0, 0.0), 0, "corner is transparent (click-through)");
        for c in &lay.cards {
            assert_eq!(alpha(c.thumb.x + 3.0, c.thumb.y + 3.0), 255);
        }
        // Fallback card shows the white icon in the middle of its box.
        let t = lay.cards[1].thumb;
        let i = (((t.y + t.h / 2.0) as u32 * lay.w + (t.x + t.w / 2.0) as u32) * 4) as usize;
        assert!(out[i] > 200 && out[i + 1] > 200 && out[i + 2] > 200);
    }
}
