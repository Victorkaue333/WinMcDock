//! Window previews (RF-019): layout, hover timing and CPU painter of the popup shown above a
//! running app on the Dock. No OS access: the live thumbnails are placed by the platform
//! adapter in the `thumb` rectangles computed here, over the pixels painted here.
//!
//! Colors follow the Dock theme ([`DARK`] is the island material, [`LIGHT`]); lengths are [`PM`],
//! PRELIMINARY working values like every token.

// Same glyph cache and shapes as the Dock painter (see `island_painter/mod.rs` for the why).
// shortcut: third compile of two small files; share them once the Dock painter opens them.
#[allow(dead_code, clippy::duplicate_mod)]
#[path = "../dock_painter/shapes.rs"]
mod shapes;
#[allow(dead_code, clippy::duplicate_mod)]
#[path = "../dock_painter/text.rs"]
mod text;

use std::time::Duration;

use ab_glyph::FontVec;
use tiny_skia::{
    FillRule, FilterQuality, LineCap, Paint, PathBuilder, Pattern, Pixmap, SpreadMode, Stroke,
    Transform,
};

use crate::config::Rgba;
use crate::core::{AppId, RgbaImage, WindowInfo};
use shapes::{rrect, solid};
use text::{FontKind, Fonts};

pub use super::dock_painter::PainterError;
use super::island_painter::P;
use super::tokens::{DockTokens, TOOLTIP_GAP};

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
/// Fade-out before hiding when motion is not reduced.
pub const FADE_OUT: Duration = Duration::from_millis(100);
/// At most this many window cards.
pub const MAX_CARDS: usize = 4;

/// Popup lengths in DIP. PRELIMINARY working values. Content sits `panel_pad + card_pad`
/// (12 DIP) from the panel's sides; the title row starts 10 DIP from its top.
pub struct PreviewMetrics {
    /// Transparent margin around the panel for the soft shadow.
    pub margin: f32,
    pub radius: f32,
    /// Panel edge to card edge; the hover highlight fills the card.
    pub panel_pad: f32,
    /// Card edge to its content, sides.
    pub card_pad: f32,
    /// Card edge to the title row.
    pub card_pad_top: f32,
    pub card_radius: f32,
    pub card_gap: f32,
    pub title_h: f32,
    /// Same size as the Dock tooltip text (`Metrics::tooltip_font_size`).
    pub title_font: f32,
    pub subtitle_font: f32,
    pub line_h: f32,
    pub close: f32,
    /// Largest thumbnail box; the drawn box is the source fitted into it, no letterbox.
    pub thumb_max_w: f32,
    pub thumb_max_h: f32,
    /// Narrowest card content, so a tall thumbnail still leaves room for its title.
    pub card_min_inner: f32,
    pub thumb_radius: f32,
    /// Compact card (no live thumbnail): icon at left, two title lines and a subtitle.
    pub compact_inner: f32,
    pub compact_icon: f32,
    pub compact_icon_gap: f32,
    /// Thumbnail-mode fallback inside a row of live cards.
    pub fallback_icon: f32,
    /// Gap from the cards to the transport row.
    pub media_gap_above: f32,
    pub media_button: f32,
    pub media_gap: f32,
    pub media_pad_bottom: f32,
    /// Space between the popup and the capsule (or the magnified icon), see [`anchor_in_frame`];
    /// the Dock's tooltip gap, so the name and the popup sit at the same distance.
    pub gap_above_dock: f32,
}

pub const PM: PreviewMetrics = PreviewMetrics {
    margin: 8.0,
    radius: 12.0,
    panel_pad: 4.0,
    card_pad: 8.0,
    card_pad_top: 6.0,
    card_radius: 8.0,
    card_gap: 4.0,
    title_h: 22.0,
    title_font: 12.0,
    subtitle_font: 11.0,
    line_h: 16.0,
    close: 20.0,
    thumb_max_w: 240.0,
    thumb_max_h: 150.0,
    card_min_inner: 160.0,
    thumb_radius: 6.0,
    compact_inner: 256.0,
    compact_icon: 32.0,
    compact_icon_gap: 10.0,
    fallback_icon: 40.0,
    media_gap_above: 8.0,
    media_button: 30.0,
    media_gap: 16.0,
    media_pad_bottom: 10.0,
    gap_above_dock: TOOLTIP_GAP,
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

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
}

/// One window card: the hover/click area, title, subtitle (compact only), close button, and
/// `thumb`: the live thumbnail's exact rectangle, or the icon's place without one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CardRects {
    pub card: Rect,
    pub title: Rect,
    pub subtitle: Rect,
    pub close: Rect,
    pub thumb: Rect,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreviewLayout {
    pub w: u32,
    pub h: u32,
    pub panel: Rect,
    /// No card has a live thumbnail: cards are compact rows stacked vertically.
    pub compact: bool,
    pub cards: Vec<CardRects>,
    /// Previous, play/pause, next; present when the app owns the media session.
    pub media: Option<[(MediaButton, Rect); 3]>,
}

/// Default box shape of a card without a thumbnail in a row of live ones (16:9).
const FALLBACK_SOURCE: (u32, u32) = (1600, 900);

/// Geometry for one card per `sources` entry (the live thumbnail's source size, or `None`),
/// at most MAX_CARDS, at `scale` px per DIP. All `None`: compact rows; otherwise thumbnail
/// cards side by side, each box fitted to its source.
pub fn layout(sources: &[Option<(u32, u32)>], media: bool, scale: f32) -> PreviewLayout {
    let s = if scale > 0.0 { scale } else { 1.0 };
    let none = [None];
    let sources = match sources.len() {
        0 => &none[..],
        n => &sources[..n.min(MAX_CARDS)],
    };
    let compact = sources.iter().all(Option::is_none);
    let (m, pp, cp, top) = (
        PM.margin * s,
        PM.panel_pad * s,
        PM.card_pad * s,
        PM.card_pad_top * s,
    );
    let gap = PM.card_gap * s;
    let close = PM.close * s;
    let title_h = PM.title_h * s;
    let (x0, y0) = (m + pp, m + pp);
    let mut cards = Vec::with_capacity(sources.len());
    if compact {
        let inner = PM.compact_inner * s;
        let icon = PM.compact_icon * s;
        let line = PM.line_h * s;
        let text_h = 3.0 * line;
        let card_h = top + text_h + cp;
        for i in 0..sources.len() {
            let (x, y) = (x0, y0 + i as f32 * (card_h + gap));
            let tx = x + cp + icon + PM.compact_icon_gap * s;
            let tw = x + cp + inner - close - 4.0 * s - tx;
            cards.push(CardRects {
                card: Rect {
                    x,
                    y,
                    w: inner + 2.0 * cp,
                    h: card_h,
                },
                title: Rect {
                    x: tx,
                    y: y + top,
                    w: tw,
                    h: 2.0 * line,
                },
                subtitle: Rect {
                    x: tx,
                    y: y + top + 2.0 * line,
                    w: tw,
                    h: line,
                },
                close: Rect {
                    x: x + cp + inner - close,
                    y: y + top,
                    w: close,
                    h: close,
                },
                thumb: Rect {
                    x: x + cp,
                    y: y + (card_h - icon) / 2.0,
                    w: icon,
                    h: icon,
                },
            });
        }
    } else {
        let max = Rect {
            x: 0.0,
            y: 0.0,
            w: (PM.thumb_max_w * s).floor(),
            h: (PM.thumb_max_h * s).floor(),
        };
        let fitted: Vec<Rect> = sources
            .iter()
            .map(|src| fit(src.unwrap_or(FALLBACK_SOURCE), max))
            .collect();
        let row_h = fitted.iter().map(|r| r.h).fold(0.0, f32::max);
        let card_h = top + title_h + row_h + cp;
        let mut x = x0;
        for f in &fitted {
            let inner = f.w.max(PM.card_min_inner * s);
            let y = y0;
            cards.push(CardRects {
                card: Rect {
                    x,
                    y,
                    w: inner + 2.0 * cp,
                    h: card_h,
                },
                title: Rect {
                    x: x + cp,
                    y: y + top,
                    w: inner - close - 4.0 * s,
                    h: title_h,
                },
                subtitle: Rect::default(),
                close: Rect {
                    x: x + cp + inner - close,
                    y: y + top + (title_h - close) / 2.0,
                    w: close,
                    h: close,
                },
                thumb: Rect {
                    x: (x + cp + (inner - f.w) / 2.0).round(),
                    y: (y + top + title_h).round(),
                    w: f.w,
                    h: f.h,
                },
            });
            x += inner + 2.0 * cp + gap;
        }
    }
    let cards_r = cards.iter().map(|c| c.card.x + c.card.w).fold(x0, f32::max);
    let cards_b = cards.iter().map(|c| c.card.bottom()).fold(y0, f32::max);
    let panel_w = cards_r + pp - m;
    let b = PM.media_button * s;
    let media_top = cards_b
        + if compact {
            gap
        } else {
            PM.media_gap_above * s - cp
        };
    let panel_h = if media {
        media_top + b + PM.media_pad_bottom * s - m
    } else {
        cards_b + pp - m
    };
    let panel = Rect {
        x: m,
        y: m,
        w: panel_w,
        h: panel_h,
    };
    let media = media.then(|| {
        let g = PM.media_gap * s;
        let cx = panel.x + panel_w / 2.0;
        let at = |k: f32| Rect {
            x: cx + k * (b + g) - b / 2.0,
            y: media_top,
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
        compact,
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

/// Px below the Dock frame top that the popup's gap is measured from: the capsule top, or the
/// hovered icon's fully magnified top when that is higher. The frame itself starts much higher
/// (tooltip and magnification headroom), so anchoring to it left the popup floating.
/// `t`: Dock tokens at the Dock's DPI (`DockTokens::scaled`). Same geometry as the Dock painter.
pub fn anchor_in_frame(t: &DockTokens) -> f32 {
    let m = &t.metrics;
    let below = m.shadow_extent + m.shadow_offset_y;
    let capsule_top = (t.headroom() + m.dock_height + below).ceil() - below - m.dock_height;
    let icon_top = capsule_top + (m.dock_height - m.icon_size) / 2.0
        - m.icon_lift
        - m.icon_size * (t.max_scale - 1.0);
    capsule_top.min(icon_top)
}

/// Top-left of a `size` popup centred on `anchor_x` with its bottom `gap` px above
/// `anchor_top` (screen y of [`anchor_in_frame`]), kept inside `work` (x, y, w, h). Physical px.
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

/// Popup alpha `elapsed` into a fade of `dur`: rising 0→255, or falling 255→0 when `out`.
pub fn fade_alpha(elapsed: Duration, dur: Duration, out: bool) -> u8 {
    let k = if dur.is_zero() {
        1.0
    } else {
        (elapsed.as_secs_f32() / dur.as_secs_f32()).clamp(0.0, 1.0)
    };
    let k = if out { 1.0 - k } else { k };
    (k * 255.0).round() as u8
}

/// Same cards in the same order with the same thumbnail state (window and minimized flag):
/// only titles may differ, so the registered thumbnails can stay.
pub fn same_cards(a: &[WindowInfo], b: &[WindowInfo]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| x.id == y.id && x.is_minimized == y.is_minimized)
}

// ---- hover timing ----

/// The Dock hides an item's name tooltip only while the popup shows that same app: during the
/// dwell, and over another item while the popup still lingers (grace), the name stays.
pub fn hides_tooltip(open: bool, shown: Option<&AppId>, hovered: Option<&AppId>) -> bool {
    open && hovered.is_some() && shown == hovered
}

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

/// One window card. `source`: the live thumbnail's source size (DWM draws it over the
/// `thumb` box); `None` = no live thumbnail (minimized or refused, RF-019 fallback).
pub struct PreviewCard<'a> {
    pub title: &'a str,
    /// Second line of a compact card (the app name).
    pub subtitle: &'a str,
    pub source: Option<(u32, u32)>,
}

/// Popup colors (straight alpha), following the Dock's light or dark theme.
pub struct PreviewPalette {
    pub material: Rgba,
    pub shadow: Rgba,
    pub text: Rgba,
    pub secondary: Rgba,
    pub card_hover: Rgba,
    pub button: Rgba,
    pub button_hover: Rgba,
    pub placeholder: Rgba,
}

const fn c(r: u8, g: u8, b: u8, a: u8) -> Rgba {
    Rgba { r, g, b, a }
}

/// Dark: the island's material ([`P`]).
pub const DARK: PreviewPalette = PreviewPalette {
    material: P.material,
    shadow: P.shadow,
    text: P.text,
    secondary: P.secondary,
    card_hover: c(255, 255, 255, 20),
    button: P.button,
    button_hover: P.button_hover,
    placeholder: P.placeholder,
};

pub const LIGHT: PreviewPalette = PreviewPalette {
    material: c(249, 249, 249, 252),
    shadow: c(0, 0, 0, 30),
    text: c(26, 26, 26, 255),
    secondary: c(96, 96, 96, 255),
    card_hover: c(0, 0, 0, 14),
    button: c(234, 234, 234, 255),
    button_hover: c(218, 218, 218, 255),
    placeholder: c(228, 228, 228, 255),
};

pub struct PreviewScene<'a> {
    pub cards: &'a [PreviewCard<'a>],
    /// App icon (straight alpha) for cards without a live thumbnail.
    pub icon: Option<&'a RgbaImage>,
    /// `Some(playing)` when the app owns the media session.
    pub media: Option<bool>,
    pub hover: Option<PreviewHit>,
    pub scale: f32,
    /// The Dock's theme is light.
    pub light: bool,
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
        let sources: Vec<_> = scene.cards.iter().map(|c| c.source).collect();
        let lay = layout(&sources, scene.media.is_some(), scene.scale);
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

/// Baseline that centres one line of `px` text in a `line` tall box starting at `top`.
fn baseline(fonts: &Fonts, px: f32, top: f32, line: f32) -> f32 {
    let (asc, desc) = fonts.vmetrics(FontKind::Text, px);
    top + (line + asc + desc) / 2.0
}

fn paint(pix: &mut Pixmap, fonts: &mut Fonts, scene: &PreviewScene, lay: &PreviewLayout) {
    let s = if scene.scale > 0.0 { scene.scale } else { 1.0 };
    let pal = if scene.light { &LIGHT } else { &DARK };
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
        fill_rrect(pix, r, PM.radius * s + d, pal.shadow);
    }
    fill_rrect(pix, pn, PM.radius * s, pal.material);

    let px = PM.title_font * s;
    let line = PM.line_h * s;
    for (i, (card, rects)) in scene.cards.iter().zip(&lay.cards).enumerate() {
        let hover_card =
            matches!(scene.hover, Some(PreviewHit::Card(j) | PreviewHit::Close(j)) if j == i);
        if hover_card {
            fill_rrect(pix, rects.card, PM.card_radius * s, pal.card_hover);
        }
        let t = rects.title;
        if lay.compact {
            let lines = wrap2(fonts, card.title, px, t.w);
            for (k, l) in lines.iter().enumerate() {
                let base = baseline(fonts, px, t.y + k as f32 * line, line);
                fonts.draw(pix, FontKind::Text, l, (t.x, base, px), pal.text);
            }
            let st = rects.subtitle;
            let spx = PM.subtitle_font * s;
            let sub = ellipsize(fonts, card.subtitle, spx, st.w);
            // A one-line title pulls the subtitle up under it.
            let sy = if lines.len() < 2 { t.y + line } else { st.y };
            let base = baseline(fonts, spx, sy, line);
            fonts.draw(pix, FontKind::Text, &sub, (st.x, base, spx), pal.secondary);
            if let Some(icon) = scene.icon {
                draw_icon(pix, icon, rects.thumb, rects.thumb.w);
            }
        } else {
            let title = ellipsize(fonts, card.title, px, t.w);
            let base = baseline(fonts, px, t.y, t.h);
            fonts.draw(pix, FontKind::Text, &title, (t.x, base, px), pal.text);
            // Opaque box under the thumbnail: DWM draws over it, and alpha 0 would click
            // through. It is exactly the thumbnail's size, so nothing shows around it.
            fill_rrect(pix, rects.thumb, PM.thumb_radius * s, pal.placeholder);
            if card.source.is_none()
                && let Some(icon) = scene.icon
            {
                draw_icon(pix, icon, rects.thumb, PM.fallback_icon * s);
            }
        }

        let c = rects.close;
        if scene.hover == Some(PreviewHit::Close(i)) {
            fill_rrect(pix, c, c.w / 2.0, pal.button_hover);
        }
        if hover_card {
            cross(pix, c, s, pal.text);
        }
    }

    if let (Some(playing), Some(buttons)) = (scene.media, &lay.media) {
        for (b, r) in buttons {
            let fill = if scene.hover == Some(PreviewHit::Media(*b)) {
                pal.button_hover
            } else {
                pal.button
            };
            fill_rrect(pix, *r, r.w / 2.0, fill);
            transport(pix, *b, playing, r, pal.text);
        }
    }
}

/// `text` on at most two lines of `max_w`: word-wrapped, the second line ellipsized.
fn wrap2(fonts: &mut Fonts, text: &str, px: f32, max_w: f32) -> Vec<String> {
    if fonts.measure(FontKind::Text, text, px) <= max_w {
        return vec![text.to_owned()];
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut first = String::new();
    let mut used = 0;
    for (k, w) in words.iter().enumerate() {
        let next = if first.is_empty() {
            (*w).to_owned()
        } else {
            format!("{first} {w}")
        };
        if fonts.measure(FontKind::Text, &next, px) > max_w {
            break;
        }
        first = next;
        used = k + 1;
    }
    if used == 0 {
        // One word longer than the line: cut it.
        return vec![ellipsize(fonts, text, px, max_w)];
    }
    let rest = words[used..].join(" ");
    vec![first, ellipsize(fonts, &rest, px, max_w)]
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

    const HD: Option<(u32, u32)> = Some((1920, 1080));

    #[test]
    fn tooltip_stays_until_the_popup_shows_the_hovered_app() {
        let a = AppId::from_executable_path("c:\\a\\a.exe");
        let b = AppId::from_executable_path("c:\\a\\b.exe");
        assert!(
            !hides_tooltip(false, None, Some(&a)),
            "dwell: the name shows"
        );
        assert!(
            hides_tooltip(true, Some(&a), Some(&a)),
            "popup over its app"
        );
        assert!(
            !hides_tooltip(true, Some(&a), Some(&b)),
            "popup lingers over another item"
        );
        assert!(!hides_tooltip(true, Some(&a), None), "item without windows");
        assert!(!hides_tooltip(false, Some(&a), Some(&a)), "closed");
    }

    #[test]
    fn thumbnail_cards_sit_side_by_side_inside_the_panel() {
        let s = 1.5;
        for n in 1..=MAX_CARDS {
            let lay = layout(&vec![HD; n], false, s);
            assert!(!lay.compact);
            assert_eq!(lay.cards.len(), n);
            for w in lay.cards.windows(2) {
                assert!(w[0].card.x + w[0].card.w < w[1].card.x);
            }
            let p = lay.panel;
            for c in &lay.cards {
                assert!(c.card.x >= p.x && c.card.x + c.card.w <= p.x + p.w + 0.01);
                assert!(
                    c.thumb.y >= c.title.bottom() - 0.01,
                    "thumb under the title"
                );
                assert!(
                    c.close.x >= c.title.x + c.title.w - 0.01,
                    "close right of title"
                );
                // Title 12 DIP from the panel's side and 10 DIP from its top.
                assert!((c.title.x - c.card.x - PM.card_pad * s).abs() < 0.01);
                assert!((c.title.y - p.y - 10.0 * s).abs() < 0.01);
            }
            assert!(lay.w as f32 >= p.w + 2.0 * PM.margin * s);
        }
        assert_eq!(layout(&[HD; 9], false, 1.0).cards.len(), MAX_CARDS);
        assert!(
            layout(&[], false, 1.0).compact,
            "no window: one compact card"
        );
    }

    #[test]
    fn thumbnail_box_is_the_fitted_source_without_letterbox() {
        let lay = layout(&[HD, Some((600, 900))], false, 1.0);
        let wide = lay.cards[0].thumb;
        assert_eq!((wide.w, wide.h), (240.0, 135.0));
        let tall = lay.cards[1].thumb;
        assert_eq!(tall.h, PM.thumb_max_h);
        assert!((tall.w / tall.h - 600.0 / 900.0).abs() < 0.01);
        // A narrow thumbnail keeps the minimum card width, centred in it.
        let c = lay.cards[1];
        assert_eq!(c.card.w, PM.card_min_inner + 2.0 * PM.card_pad);
        assert!(((tall.x - c.card.x) - (c.card.x + c.card.w - tall.x - tall.w)).abs() <= 1.0);
    }

    #[test]
    fn compact_cards_stack_with_icon_left_and_no_thumbnail_box() {
        let lay = layout(&[None, None], false, 1.0);
        assert!(lay.compact);
        let (a, b) = (lay.cards[0], lay.cards[1]);
        assert!(a.card.bottom() < b.card.y, "stacked vertically");
        assert_eq!(a.thumb.w, PM.compact_icon, "icon, not a thumbnail box");
        assert!(a.thumb.x + a.thumb.w < a.title.x, "icon left of the text");
        assert!(a.subtitle.y >= a.title.bottom() - 0.01);
        assert!(a.close.x >= a.title.x + a.title.w);
        let one = layout(&[None], false, 1.0);
        let thumb = layout(&[HD], false, 1.0);
        assert!(one.h < thumb.h, "compact is shorter than a thumbnail card");
    }

    #[test]
    fn media_row_sits_8_dip_under_the_thumbnail_and_is_even() {
        for sources in [vec![HD, HD], vec![None]] {
            let plain = layout(&sources, false, 1.0);
            let lay = layout(&sources, true, 1.0);
            assert!(lay.h > plain.h);
            let m = lay.media.expect("media row");
            if !lay.compact {
                let gap = m[0].1.y - lay.cards[0].thumb.bottom();
                assert!((gap - PM.media_gap_above).abs() < 0.01, "gap {gap}");
            }
            let card_bottom = lay
                .cards
                .iter()
                .map(|c| c.card.bottom())
                .fold(0.0, f32::max);
            assert!(m.iter().all(|(_, r)| r.y >= card_bottom - 0.01));
            let gaps = (m[1].1.x - m[0].1.x, m[2].1.x - m[1].1.x);
            assert!((gaps.0 - gaps.1).abs() < 0.01, "even spacing");
            let centre = m[1].1.x + m[1].1.w / 2.0;
            assert!(
                (centre - (lay.panel.x + lay.panel.w / 2.0)).abs() < 0.01,
                "centred"
            );
            assert_eq!(
                hit_test(&lay, (m[1].1.x + 5.0) as i32, (m[1].1.y + 5.0) as i32),
                Some(PreviewHit::Media(MediaButton::PlayPause))
            );
        }
    }

    #[test]
    fn hit_test_prefers_close_over_card() {
        let lay = layout(&[HD, HD], false, 1.0);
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

    #[test]
    fn fade_rises_in_and_falls_out() {
        let d = Duration::from_millis(100);
        assert_eq!(fade_alpha(Duration::ZERO, d, false), 0);
        assert_eq!(fade_alpha(d, d, false), 255);
        assert_eq!(fade_alpha(Duration::ZERO, d, true), 255);
        assert_eq!(fade_alpha(d * 2, d, true), 0, "clamped past the end");
        assert_eq!(fade_alpha(Duration::from_millis(50), d, true), 128);
        assert_eq!(fade_alpha(Duration::ZERO, Duration::ZERO, true), 0);
    }

    fn win(id: u64, title: &str, minimized: bool) -> WindowInfo {
        WindowInfo {
            id: crate::core::WindowId(id),
            app_id: crate::core::AppId::from_executable_path(r"c:\p\app.exe"),
            title: title.into(),
            is_minimized: minimized,
            is_foreground: false,
            exe: None,
        }
    }

    #[test]
    fn same_cards_ignores_titles_only() {
        let a = [win(1, "a", false), win(2, "b", false)];
        assert!(same_cards(&a, &[win(1, "a2", false), win(2, "b", false)]));
        assert!(
            !same_cards(&a, &[win(1, "a", true), win(2, "b", false)]),
            "minimized"
        );
        assert!(
            !same_cards(&a, &[win(2, "b", false), win(1, "a", false)]),
            "order"
        );
        assert!(!same_cards(&a, &a[..1]), "window closed");
    }

    fn painter() -> Option<PreviewPainter> {
        let dir = std::path::PathBuf::from(
            std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into()),
        )
        .join("Fonts");
        let font = std::fs::read(dir.join("segoeui.ttf")).ok()?;
        PreviewPainter::new(font).ok()
    }

    /// Green disc standing in for an app icon.
    fn disc_icon() -> RgbaImage {
        let n = 64u32;
        let mut px = Vec::with_capacity((n * n * 4) as usize);
        for y in 0..n {
            for x in 0..n {
                let (dx, dy) = (x as f32 - 31.5, y as f32 - 31.5);
                let a = if dx * dx + dy * dy <= 31.0 * 31.0 {
                    255
                } else {
                    0
                };
                px.extend_from_slice(&[30, 215, 96, a]);
            }
        }
        RgbaImage::new(n, n, px).expect("icon")
    }

    /// Writes `bgra` (premultiplied, top-down) as a 32-bit BMP when `WINMCDOCK_SHOT_DIR` is set.
    fn save_bmp(name: &str, w: u32, h: u32, bgra: &[u8]) {
        let Ok(dir) = std::env::var("WINMCDOCK_SHOT_DIR") else {
            return;
        };
        let mut f = Vec::with_capacity(54 + bgra.len());
        f.extend_from_slice(b"BM");
        f.extend_from_slice(&(54 + bgra.len() as u32).to_le_bytes());
        f.extend_from_slice(&[0; 4]);
        f.extend_from_slice(&54u32.to_le_bytes());
        f.extend_from_slice(&40u32.to_le_bytes());
        f.extend_from_slice(&(w as i32).to_le_bytes());
        f.extend_from_slice(&(-(h as i32)).to_le_bytes());
        f.extend_from_slice(&1u16.to_le_bytes());
        f.extend_from_slice(&32u16.to_le_bytes());
        f.extend_from_slice(&[0; 24]);
        f.extend_from_slice(bgra);
        std::fs::write(std::path::Path::new(&dir).join(name), f).expect("write bmp");
    }

    #[test]
    fn paints_both_layouts_in_both_themes() {
        let Some(mut p) = painter() else {
            return; // no system font on this host
        };
        let icon = disc_icon();
        let song = "Henrique & Juliano - Rasteira / Culpados - Ao Vivo Em Brasília";
        let compact = [PreviewCard {
            title: song,
            subtitle: "Spotify",
            source: None,
        }];
        let thumbs = [
            PreviewCard {
                title: "A very long window title that must be cut with an ellipsis",
                subtitle: "App",
                source: HD,
            },
            PreviewCard {
                title: "Minimized",
                subtitle: "App",
                source: None,
            },
        ];
        for light in [false, true] {
            for (name, cards) in [("compact", &compact[..]), ("thumbs", &thumbs[..])] {
                let scene = PreviewScene {
                    cards,
                    icon: Some(&icon),
                    media: Some(true),
                    hover: Some(PreviewHit::Card(0)),
                    scale: 1.5,
                    light,
                };
                let mut out = Vec::new();
                let lay = p.paint_into(&scene, &mut out);
                assert_eq!(out.len(), (lay.w * lay.h * 4) as usize);
                let px = |x: f32, y: f32| ((y as u32 * lay.w + x as u32) * 4) as usize;
                assert_eq!(
                    out[px(0.0, 0.0) + 3],
                    0,
                    "corner is transparent (click-through)"
                );
                let t = lay.cards[0].thumb;
                let mid = px(t.x + t.w / 2.0, t.y + t.h / 2.0);
                if lay.compact {
                    // The icon (green) sits where a thumbnail box would be.
                    assert!(out[mid + 1] > 150 && out[mid + 2] < 100, "icon drawn");
                } else {
                    assert_eq!(out[px(t.x + 3.0, t.y + 3.0) + 3], 255, "opaque under DWM");
                }
                let theme = if light { "light" } else { "dark" };
                save_bmp(&format!("preview-{name}-{theme}.bmp"), lay.w, lay.h, &out);
            }
        }
    }
}
