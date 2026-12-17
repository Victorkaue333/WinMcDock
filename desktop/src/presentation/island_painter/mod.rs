//! CPU painter of the island (RF-033): tiny-skia shapes + ab_glyph text, no OS access.
//!
//! One fixed-size frame holds both states, so the window's DIB is never reallocated: the pill
//! (collapsed) sits at the top centre, the card (expanded) hangs from the same top edge, and
//! everything else is alpha 0, so it clicks through. The island always uses its own dark
//! material, whatever the Dock's theme (maintainer's reference, 16/dez/2026); its lengths and
//! colors live in [`M`] and [`P`] (DESIGN "Ilha").

// Same glyph cache and shapes as the Dock painter, compiled again as private modules here
// because the Dock's copies are private to it. Not every helper is used by the island.
// shortcut: duplicated compile of two small files; share them as `pub(super)` modules of
// `presentation` once the Dock painter's owner opens them.
#[allow(dead_code, clippy::duplicate_mod)]
#[path = "../dock_painter/shapes.rs"]
mod shapes;
#[allow(dead_code, clippy::duplicate_mod)]
#[path = "../dock_painter/text.rs"]
mod text;

use std::time::Duration;

use ab_glyph::FontVec;
use tiny_skia::{
    FillRule, FilterQuality, Paint, PathBuilder, Pattern, Pixmap, SpreadMode, Transform,
};

use crate::config::Rgba;
use crate::core::RgbaImage;
use crate::core::media::MediaSnapshot;
use shapes::{rrect, solid};
use text::{FontKind, Fonts};

pub use super::dock_painter::PainterError;

/// Island lengths in DIP. PRELIMINARY working values, like every token (DESIGN "Ilha").
pub struct IslandMetrics {
    /// Transparent margin around the card for the soft shadow.
    pub margin: f32,
    pub pill_w: f32,
    pub pill_h: f32,
    pub card_w: f32,
    pub card_h: f32,
    pub card_radius: f32,
    pub inset: f32,
    pub pill_cover: f32,
    pub card_cover: f32,
    pub pill_font: f32,
    pub app_font: f32,
    pub title_font: f32,
    pub artist_font: f32,
    pub time_font: f32,
    pub bar_h: f32,
    pub button: f32,
    pub play_button: f32,
    pub button_gap: f32,
    /// Notices part of the card: chip row, gap, footer row, open and "Ver" buttons.
    pub chip_h: f32,
    pub row_gap: f32,
    pub footer_h: f32,
    pub view_w: f32,
    pub view_h: f32,
    /// Transient notice line added above the media line of the pill.
    pub toast_h: f32,
    /// Distance from the work area's top edge to the pill.
    pub top_gap: f32,
}

pub const M: IslandMetrics = IslandMetrics {
    margin: 6.0,
    pill_w: 220.0,
    pill_h: 30.0,
    card_w: 340.0,
    card_h: 164.0,
    card_radius: 16.0,
    inset: 14.0,
    pill_cover: 22.0,
    card_cover: 56.0,
    pill_font: 12.0,
    app_font: 12.0,
    title_font: 15.0,
    artist_font: 13.0,
    time_font: 11.0,
    bar_h: 4.0,
    button: 34.0,
    play_button: 42.0,
    button_gap: 18.0,
    chip_h: 32.0,
    row_gap: 8.0,
    footer_h: 28.0,
    view_w: 44.0,
    view_h: 26.0,
    toast_h: 22.0,
    top_gap: 6.0,
};

/// Island colors (straight alpha). Fixed dark material, independent of the Dock theme.
pub struct IslandPalette {
    pub material: Rgba,
    pub shadow: Rgba,
    pub text: Rgba,
    pub secondary: Rgba,
    /// App line and level glyph.
    pub accent: Rgba,
    pub track: Rgba,
    pub fill: Rgba,
    pub button: Rgba,
    pub button_hover: Rgba,
    pub button_pressed: Rgba,
    pub placeholder: Rgba,
    pub chip: Rgba,
    pub chip_text: Rgba,
    /// Microphone-in-use dot.
    pub mic: Rgba,
}

const fn c(r: u8, g: u8, b: u8, a: u8) -> Rgba {
    Rgba { r, g, b, a }
}

pub const P: IslandPalette = IslandPalette {
    material: c(14, 14, 14, 252),
    shadow: c(0, 0, 0, 28),
    text: c(245, 245, 245, 255),
    secondary: c(160, 160, 160, 255),
    accent: c(255, 176, 64, 255),
    track: c(70, 70, 70, 255),
    fill: c(245, 245, 245, 255),
    button: c(42, 42, 42, 255),
    button_hover: c(58, 58, 58, 255),
    button_pressed: c(76, 76, 76, 255),
    placeholder: c(40, 40, 40, 255),
    chip: c(255, 176, 64, 36),
    chip_text: c(255, 196, 112, 255),
    mic: c(255, 92, 72, 255),
};

/// Raw font files read by `application` (nothing embedded): Segoe UI regular and bold.
pub struct IslandFonts {
    pub text: Vec<u8>,
    /// `None` draws the title in the regular face.
    pub bold: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IslandButton {
    Previous,
    PlayPause,
    Next,
    /// Opens the latest notice's app.
    OpenNotice,
    /// Opens the Windows notification center.
    ViewAll,
}

/// Notices part of the card, read when it opens. No `Debug`: `latest` is user data.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct NoticesView {
    pub count: usize,
    /// "App · title" of the newest notice.
    pub latest: Option<String>,
    /// The newest notice's app can be opened (Windows gave its AUMID).
    pub can_open: bool,
}

const BUTTONS: [IslandButton; 3] = [
    IslandButton::Previous,
    IslandButton::PlayPause,
    IslandButton::Next,
];

pub const LEVEL_BARS: usize = 5;
/// Bar heights in DIP: the static glyph, and the range of the animated one.
const STATIC_LEVELS: [f32; LEVEL_BARS] = [6.0, 11.0, 15.0, 9.0, 12.0];
const LEVEL_MIN: f32 = 3.0;
const LEVEL_MAX: f32 = 15.0;

/// Smoothed level-bar heights (0..=1) for the playing animation. Purely visual: it keeps only
/// the bar heights, never audio data.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelBars {
    heights: [f32; LEVEL_BARS],
}

impl Default for LevelBars {
    fn default() -> Self {
        Self {
            heights: [0.0; LEVEL_BARS],
        }
    }
}

impl LevelBars {
    /// Rise and fall rates (per second) of the attack/decay easing.
    const ATTACK: f32 = 22.0;
    const DECAY: f32 = 7.0;
    /// Per-bar wobble frequency (rad/s) and phase, so the bars do not move in lockstep.
    const FREQ: [f32; LEVEL_BARS] = [7.1, 11.3, 5.3, 9.7, 13.1];
    const PHASE: [f32; LEVEL_BARS] = [0.0, 1.9, 4.1, 2.7, 5.3];

    /// Target height of bar `i` at time `t` (s). `peak` (0..=1) is the endpoint's peak level;
    /// `None` = meter unavailable: a gentle deterministic motion instead.
    pub fn target(i: usize, peak: Option<f32>, t: f32) -> f32 {
        let wobble = 0.5 + 0.5 * (t * Self::FREQ[i] + Self::PHASE[i]).sin();
        match peak {
            // sqrt lifts quiet passages; silence gives flat bars.
            Some(p) => p.clamp(0.0, 1.0).sqrt() * (0.45 + 0.55 * wobble),
            None => 0.25 + 0.45 * wobble,
        }
    }

    /// Advances by `dt` seconds towards the targets at time `t`.
    pub fn update(&mut self, peak: Option<f32>, t: f32, dt: f32) {
        for (i, h) in self.heights.iter_mut().enumerate() {
            let target = Self::target(i, peak, t);
            let rate = if target > *h {
                Self::ATTACK
            } else {
                Self::DECAY
            };
            *h += (target - *h) * (rate * dt.max(0.0)).min(1.0);
        }
    }

    pub fn heights(&self) -> [f32; LEVEL_BARS] {
        self.heights
    }
}

/// Tallest card: media, notices with a chip and the microphone row.
const MAX_CARD_H: f32 = M.card_h + M.chip_h + M.row_gap + M.footer_h + M.inset + M.toast_h;

/// Frame size in physical pixels for a monitor scale.
pub fn frame_size(scale: f32) -> (u32, u32) {
    let px = |dip: f32| (dip * scale).ceil() as u32;
    (
        px(M.card_w + 2.0 * M.margin),
        px(MAX_CARD_H + 2.0 * M.margin),
    )
}

/// What the island holds; decides the card's height and its buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Content {
    pub media: bool,
    /// `Some((has_chip, can_open))` when the notices part is shown.
    pub notices: Option<(bool, bool)>,
    /// An app is using the microphone: one more row at the bottom of the card.
    pub mic: bool,
}

impl Content {
    pub fn new(media: bool, notices: Option<&NoticesView>, mic: bool) -> Self {
        Self {
            media,
            notices: notices.map(|n| (n.latest.is_some(), n.can_open && n.latest.is_some())),
            mic,
        }
    }

    /// Whether hovering opens a card at all.
    pub fn expandable(&self) -> bool {
        self.media || self.notices.is_some()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Rect {
    fn lerp(a: Rect, b: Rect, t: f32) -> Rect {
        let l = |p: f32, q: f32| p + (q - p) * t;
        Rect {
            x: l(a.x, b.x),
            y: l(a.y, b.y),
            w: l(a.w, b.w),
            h: l(a.h, b.h),
        }
    }

    fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// Geometry in physical pixels for one scale.
struct Layout {
    s: f32,
    pill: Rect,
    card: Rect,
    content: Content,
    /// Top of the notices part.
    notices_y: f32,
    /// Centre line of the microphone row of the card.
    mic_y: f32,
}

impl Layout {
    /// `toast`: 0..=1 growth of the pill for a transient notice line (media pill only).
    fn new(scale: f32, content: Content, toast: f32) -> Self {
        let s = scale;
        let (fw, _) = frame_size(s);
        let pill = Rect {
            x: ((fw as f32 - M.pill_w * s) / 2.0).round(),
            y: M.margin * s,
            w: M.pill_w * s,
            h: (M.pill_h
                + if content.media {
                    M.toast_h * toast.clamp(0.0, 1.0)
                } else {
                    0.0
                })
                * s,
        };
        let media_h = if content.media { M.card_h } else { 0.0 };
        let notices_top = if content.media { 0.0 } else { M.inset };
        let notices_h = content.notices.map_or(0.0, |(chip, _)| {
            notices_top + if chip { M.chip_h + M.row_gap } else { 0.0 } + M.footer_h + M.inset
        });
        let base_h = media_h + notices_h;
        let mic_h = if content.mic { M.toast_h } else { 0.0 };
        let card = if content.expandable() {
            Rect {
                x: M.margin * s,
                y: M.margin * s,
                w: M.card_w * s,
                h: (base_h + mic_h) * s,
            }
        } else {
            pill
        };
        let notices_y = card.y + (media_h + notices_top) * s;
        // The row eats half of the previous part's bottom inset and keeps the other half.
        let mic_y = card.y + (base_h - M.inset / 2.0 + M.toast_h / 2.0) * s;
        Self {
            s,
            pill,
            card,
            content,
            notices_y,
            mic_y,
        }
    }

    fn chip_rect(&self) -> Rect {
        let s = self.s;
        let open = if self.content.notices.is_some_and(|(_, o)| o) {
            M.chip_h + M.row_gap
        } else {
            0.0
        } * s;
        Rect {
            x: self.card.x + M.inset * s,
            y: self.notices_y,
            w: self.card.w - 2.0 * M.inset * s - open,
            h: M.chip_h * s,
        }
    }

    fn footer_y(&self) -> f32 {
        let chip = self.content.notices.is_some_and(|(c, _)| c);
        self.notices_y
            + if chip {
                (M.chip_h + M.row_gap) * self.s
            } else {
                0.0
            }
            + M.footer_h * self.s / 2.0
    }

    /// Buttons present for this content.
    fn buttons(&self) -> Vec<IslandButton> {
        let mut v = Vec::new();
        if self.content.media {
            v.extend(BUTTONS);
        }
        if let Some((_, open)) = self.content.notices {
            if open {
                v.push(IslandButton::OpenNotice);
            }
            v.push(IslandButton::ViewAll);
        }
        v
    }

    /// Text column right of the cover: left and right edges.
    fn column(&self) -> (f32, f32) {
        let s = self.s;
        (
            self.card.x + (M.inset + M.card_cover + 12.0) * s,
            self.card.x + self.card.w - M.inset * s,
        )
    }

    /// Vertical centre of the progress row.
    fn progress_y(&self) -> f32 {
        self.card.y + (M.inset + M.card_cover + 18.0) * self.s
    }

    fn button_rect(&self, b: IslandButton) -> Rect {
        let s = self.s;
        let right = self.card.x + self.card.w - M.inset * s;
        match b {
            IslandButton::OpenNotice => {
                return Rect {
                    x: right - M.chip_h * s,
                    y: self.notices_y,
                    w: M.chip_h * s,
                    h: M.chip_h * s,
                };
            }
            IslandButton::ViewAll => {
                return Rect {
                    x: right - M.view_w * s,
                    y: self.footer_y() - M.view_h * s / 2.0,
                    w: M.view_w * s,
                    h: M.view_h * s,
                };
            }
            _ => {}
        }
        let size = if b == IslandButton::PlayPause {
            M.play_button
        } else {
            M.button
        } * s;
        let step = (M.play_button + M.button) / 2.0 * s + M.button_gap * s;
        let i = match b {
            IslandButton::Previous => -1.0,
            IslandButton::Next => 1.0,
            _ => 0.0,
        };
        let cx = self.card.x + self.card.w / 2.0 + i * step;
        let cy = self.card.y + (M.card_h - M.inset - M.play_button / 2.0) * s;
        Rect {
            x: cx - size / 2.0,
            y: cy - size / 2.0,
            w: size,
            h: size,
        }
    }
}

/// Button under (`x`, `y`) physical pixels, only in the expanded card.
pub fn hit_test(
    scale: f32,
    expanded: bool,
    content: Content,
    x: i32,
    y: i32,
) -> Option<IslandButton> {
    if !expanded {
        return None;
    }
    let lay = Layout::new(scale, content, 0.0);
    let (x, y) = (x as f32, y as f32);
    lay.buttons()
        .into_iter()
        .find(|b| lay.button_rect(*b).contains(x, y))
}

/// Short app name from a GSMTC source id: AUMID (`Vendor.App_hash!App`) or exe (`app.exe`).
pub fn app_label(app_id: &str) -> String {
    let tail = app_id.rsplit(['!', '\\', '/']).next().unwrap_or(app_id);
    let name = tail
        .strip_suffix(".exe")
        .or_else(|| tail.strip_suffix(".EXE"))
        .unwrap_or(tail);
    let name = name.split('_').next().unwrap_or(name);
    let name = name.rsplit('.').next().unwrap_or(name);
    let mut ch = name.chars();
    match ch.next() {
        Some(f) => f.to_uppercase().chain(ch).collect(),
        None => String::new(),
    }
}

/// Everything one frame needs. `morph`: 0 = pill, 1 = card, in between while animating.
pub struct IslandScene<'a> {
    /// `None`: idle pill ("always show" with nothing playing) or a notice-only pill.
    pub media: Option<&'a MediaSnapshot>,
    /// `None`: no notices part in the card.
    pub notices: Option<&'a NoticesView>,
    /// Transient line ("App · title" or the microphone line) and its 0..=1 growth.
    pub toast: Option<(&'a str, f32)>,
    /// The transient line is the microphone's (red dot instead of the accent one).
    pub toast_mic: bool,
    /// "App · gravando": an app is using the microphone (persistent dot, card row).
    pub mic: Option<&'a str>,
    /// Already extrapolated to "now" by the caller.
    pub position: Duration,
    pub morph: f32,
    pub hover: Option<IslandButton>,
    pub pressed: Option<IslandButton>,
    /// Live level-bar heights (0..=1) while animating; `None` draws the static glyph.
    pub levels: Option<[f32; LEVEL_BARS]>,
    pub scale: f32,
}

pub struct IslandPainter {
    /// The bold face, when present, sits in the `Symbols` slot of the shared glyph cache.
    fonts: Fonts,
    bold: bool,
    cover: Option<Pixmap>,
    pix: Option<Pixmap>,
}

impl IslandPainter {
    pub fn new(fonts: IslandFonts) -> Result<Self, PainterError> {
        let text = FontVec::try_from_vec(fonts.text).map_err(|_| PainterError::InvalidTextFont)?;
        let bold = fonts.bold.and_then(|b| FontVec::try_from_vec(b).ok());
        Ok(Self {
            bold: bold.is_some(),
            fonts: Fonts::new(text, bold),
            cover: None,
            pix: None,
        })
    }

    /// Replaces the cover art (straight-alpha RGBA); `None` draws a placeholder tile.
    pub fn set_cover(&mut self, cover: Option<&RgbaImage>) {
        self.cover = cover.and_then(|img| {
            let mut p = Pixmap::new(img.width(), img.height())?;
            for (d, s) in p
                .data_mut()
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(img.pixels().as_chunks::<4>().0)
            {
                let a = u32::from(s[3]);
                for c in 0..3 {
                    d[c] = ((u32::from(s[c]) * a + 127) / 255) as u8;
                }
                d[3] = s[3];
            }
            Some(p)
        });
    }

    /// Paints premultiplied BGRA into `out` (capacity reused); returns the frame size.
    pub fn paint_into(&mut self, scene: &IslandScene, out: &mut Vec<u8>) -> (u32, u32) {
        let (w, h) = frame_size(scene.scale);
        if self
            .pix
            .as_ref()
            .is_none_or(|p| p.width() != w || p.height() != h)
        {
            self.pix = Pixmap::new(w, h);
        }
        let Some(pix) = self.pix.as_mut() else {
            out.clear();
            return (0, 0);
        };
        pix.fill(tiny_skia::Color::TRANSPARENT);
        Ctx {
            pix,
            fonts: &mut self.fonts,
            bold: if self.bold {
                FontKind::Symbols
            } else {
                FontKind::Text
            },
            cover: self.cover.as_ref(),
            lay: Layout::new(
                scene.scale,
                Content::new(scene.media.is_some(), scene.notices, scene.mic.is_some()),
                scene.toast.map_or(0.0, |(_, k)| k),
            ),
            scene,
        }
        .paint();
        out.clear();
        if let Some(pix) = &self.pix {
            out.extend(
                pix.data()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .flat_map(|p| [p[2], p[1], p[0], p[3]]),
            );
        }
        (w, h)
    }
}

fn fade(c: Rgba, k: f32) -> Rgba {
    Rgba {
        a: (f32::from(c.a) * k.clamp(0.0, 1.0)).round() as u8,
        ..c
    }
}

/// `m:ss`, or `h:mm:ss` past an hour.
pub fn format_time(d: Duration) -> String {
    let t = d.as_secs();
    let (h, m, s) = (t / 3600, t / 60 % 60, t % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

struct Ctx<'a> {
    pix: &'a mut Pixmap,
    fonts: &'a mut Fonts,
    bold: FontKind,
    cover: Option<&'a Pixmap>,
    lay: Layout,
    scene: &'a IslandScene<'a>,
}

impl Ctx<'_> {
    fn paint(&mut self) {
        let t = self.scene.morph.clamp(0.0, 1.0);
        let (pill, card, s) = (self.lay.pill, self.lay.card, self.lay.s);
        let shape = Rect::lerp(pill, card, t);
        let radius = pill.h / 2.0 + (M.card_radius * s - pill.h / 2.0) * t;
        // Soft blur-less shadow: a few growing, faint rounded rects under the material.
        for i in 1..=3 {
            let e = i as f32 * 1.5 * s;
            if let Some(path) = rrect(
                shape.x - e,
                shape.y - e + s,
                shape.w + 2.0 * e,
                shape.h + 2.0 * e,
                radius + e,
            ) {
                self.fill(&path, solid(P.shadow));
            }
        }
        if let Some(path) = rrect(shape.x, shape.y, shape.w, shape.h, radius) {
            self.fill(&path, solid(P.material));
        }
        // Each state's content fades over its half of the morph.
        let collapsed = 1.0 - 2.0 * t;
        let expanded = 2.0 * t - 1.0;
        if collapsed > 0.0 {
            self.pill_content(collapsed);
        }
        if expanded > 0.0 {
            self.card_content(expanded);
        }
    }

    fn fill(&mut self, path: &tiny_skia::Path, paint: Paint) {
        self.pix
            .fill_path(path, &paint, FillRule::Winding, Transform::identity(), None);
    }

    fn circle(&mut self, cx: f32, cy: f32, r: f32, col: Rgba) {
        let mut pb = PathBuilder::new();
        pb.push_circle(cx, cy, r);
        if let Some(path) = pb.finish() {
            self.fill(&path, solid(col));
        }
    }

    fn cover(&mut self, r: Rect, radius: f32, k: f32) {
        let Some(path) = rrect(r.x, r.y, r.w, r.h, radius) else {
            return;
        };
        match self.cover {
            Some(img) => {
                // Fills the box and crops the overflow (center crop).
                let z = (r.w / img.width() as f32).max(r.h / img.height() as f32);
                let tx = r.x + (r.w - img.width() as f32 * z) / 2.0;
                let ty = r.y + (r.h - img.height() as f32 * z) / 2.0;
                let paint = Paint {
                    shader: Pattern::new(
                        img.as_ref(),
                        SpreadMode::Pad,
                        FilterQuality::Bicubic,
                        k.clamp(0.0, 1.0),
                        Transform::from_row(z, 0.0, 0.0, z, tx, ty),
                    ),
                    anti_alias: true,
                    ..Paint::default()
                };
                self.fill(&path, paint);
            }
            None => {
                self.fill(&path, solid(fade(P.placeholder, k)));
                self.note(
                    r.x + r.w / 2.0,
                    r.y + r.h / 2.0,
                    r.w / 6.0,
                    fade(P.secondary, k),
                );
            }
        }
    }

    /// Vector music note: the placeholder cover and the app line's mark.
    fn note(&mut self, cx: f32, cy: f32, s: f32, col: Rgba) {
        let mut pb = PathBuilder::new();
        pb.push_circle(cx - s * 0.5, cy + s * 0.9, s * 0.6);
        if let Some(r) = tiny_skia::Rect::from_xywh(cx, cy - s * 1.4, s * 0.22, s * 2.3) {
            pb.push_rect(r);
        }
        if let Some(path) = pb.finish() {
            self.fill(&path, solid(col));
        }
    }

    fn text(&mut self, kind: FontKind, s: &str, x: f32, baseline: f32, px: f32, col: Rgba) {
        self.fonts.draw(self.pix, kind, s, (x, baseline, px), col);
    }

    /// Baseline that centers a line of `px` text on `cy`.
    fn baseline(&self, cy: f32, px: f32) -> f32 {
        let (a, d) = self.fonts.vmetrics(FontKind::Text, px);
        cy + (a + d) / 2.0
    }

    /// Static level glyph (no looping animation, ADR-007) with its right edge at `right`.
    fn level(&mut self, right: f32, cy: f32, k: f32) {
        let s = self.lay.s;
        let col = if self.scene.media.is_some_and(|m| m.playing) {
            P.accent
        } else {
            P.secondary
        };
        let (bw, gap) = (2.5 * s, 2.0 * s);
        let mut x = right - 5.0 * bw - 4.0 * gap;
        let heights = match self.scene.levels {
            Some(l) => l.map(|v| LEVEL_MIN + (LEVEL_MAX - LEVEL_MIN) * v.clamp(0.0, 1.0)),
            None => STATIC_LEVELS,
        };
        for h in heights {
            let h = h * s;
            if let Some(path) = rrect(x, cy - h / 2.0, bw, h, bw / 2.0) {
                self.fill(&path, solid(fade(col, k)));
            }
            x += bw + gap;
        }
    }

    fn pill_content(&mut self, k: f32) {
        let (r, s) = (self.lay.pill, self.lay.s);
        // Transient notice: its own line on top (media pill) or the whole pill (no media).
        if let Some((text, tk)) = self.scene.toast {
            let line_h = if self.scene.media.is_some() {
                M.toast_h
            } else {
                M.pill_h
            } * s;
            let k = k * tk;
            let cy = r.y + line_h / 2.0 + 1.0 * s;
            let px = M.app_font * s;
            let x0 = r.x + 16.0 * s;
            let dot = if self.scene.toast_mic {
                P.mic
            } else {
                P.accent
            };
            self.circle(x0, cy, 3.0 * s, fade(dot, k));
            let t = ellipsize(self.fonts, FontKind::Text, text, px, r.w - 40.0 * s);
            let base = self.baseline(cy, px);
            self.text(FontKind::Text, &t, x0 + 10.0 * s, base, px, fade(P.text, k));
        }
        // The media line sits at the bottom of the (possibly grown) pill.
        let r = Rect {
            y: r.y + r.h - M.pill_h * s,
            h: M.pill_h * s,
            ..r
        };
        // Persistent microphone dot at the left edge; the media line moves right of it.
        // Without media a transient line fills the pill and already starts with a dot.
        let dot =
            self.scene.mic.is_some() && (self.scene.media.is_some() || self.scene.toast.is_none());
        let mic_w = if dot {
            self.circle(r.x + 11.0 * s, r.y + r.h / 2.0, 3.5 * s, fade(P.mic, k));
            12.0 * s
        } else {
            0.0
        };
        let Some(media) = self.scene.media else {
            return; // idle pill: the bare capsule
        };
        let r = Rect {
            x: r.x + mic_w,
            w: r.w - mic_w,
            ..r
        };
        let pad = (M.pill_h - M.pill_cover) / 2.0 * s;
        let c = M.pill_cover * s;
        let cover = Rect {
            x: r.x + pad,
            y: r.y + pad,
            w: c,
            h: c,
        };
        self.cover(cover, 6.0 * s, k);
        let px = M.pill_font * s;
        let (l, right) = (r.x + pad + c + 8.0 * s, r.x + r.w - 40.0 * s);
        let title = ellipsize(self.fonts, FontKind::Text, &media.title, px, right - l);
        let base = self.baseline(r.y + r.h / 2.0, px);
        self.text(FontKind::Text, &title, l, base, px, fade(P.text, k));
        self.level(r.x + r.w - 12.0 * s, r.y + r.h / 2.0, k);
    }

    fn card_content(&mut self, k: f32) {
        if let Some(m) = self.scene.media {
            self.media_content(m, k);
        }
        if let Some(n) = self.scene.notices {
            self.notices_content(n, k);
        }
        if let Some(line) = self.scene.mic {
            let (s, cy) = (self.lay.s, self.lay.mic_y);
            let x0 = self.lay.card.x + M.inset * s;
            self.circle(x0 + 4.0 * s, cy, 3.5 * s, fade(P.mic, k));
            let px = M.artist_font * s;
            let max_w = self.lay.card.w - 2.0 * M.inset * s - 14.0 * s;
            let t = ellipsize(self.fonts, FontKind::Text, line, px, max_w);
            let base = self.baseline(cy, px);
            self.text(FontKind::Text, &t, x0 + 14.0 * s, base, px, fade(P.text, k));
        }
    }

    fn notices_content(&mut self, n: &NoticesView, k: f32) {
        let s = self.lay.s;
        if let Some(text) = &n.latest {
            let c = self.lay.chip_rect();
            if let Some(path) = rrect(c.x, c.y, c.w, c.h, 10.0 * s) {
                self.fill(&path, solid(fade(P.chip, k)));
            }
            let cy = c.y + c.h / 2.0;
            self.circle(c.x + 14.0 * s, cy, 3.0 * s, fade(P.accent, k));
            let px = M.app_font * s;
            let (l, r) = (c.x + 24.0 * s, c.x + c.w - 10.0 * s);
            let t = ellipsize(self.fonts, FontKind::Text, text, px, r - l);
            let base = self.baseline(cy, px);
            self.text(FontKind::Text, &t, l, base, px, fade(P.chip_text, k));
            if self.lay.content.notices.is_some_and(|(_, o)| o) {
                let b = self.lay.button_rect(IslandButton::OpenNotice);
                self.button_box(IslandButton::OpenNotice, b, 10.0 * s, k);
                self.open_glyph(b, fade(P.text, k));
            }
        }
        // Footer: bell, "Avisos recentes · N", "Ver".
        let cy = self.lay.footer_y();
        let x0 = self.lay.card.x + M.inset * s;
        self.bell(x0 + 7.0 * s, cy, 7.0 * s, fade(P.secondary, k));
        let px = M.artist_font * s;
        let base = self.baseline(cy, px);
        let label = format!("Avisos recentes · {}", n.count);
        self.text(
            FontKind::Text,
            &label,
            x0 + 22.0 * s,
            base,
            px,
            fade(P.text, k),
        );
        let b = self.lay.button_rect(IslandButton::ViewAll);
        self.button_box(IslandButton::ViewAll, b, b.h / 2.0, k);
        let w = self.fonts.measure(FontKind::Text, "Ver", px);
        let base = self.baseline(b.y + b.h / 2.0, px);
        self.text(
            FontKind::Text,
            "Ver",
            b.x + (b.w - w) / 2.0,
            base,
            px,
            fade(P.text, k),
        );
    }

    /// Rounded button background with hover and pressed states.
    fn button_box(&mut self, b: IslandButton, r: Rect, radius: f32, k: f32) {
        let fill = if self.scene.pressed == Some(b) {
            P.button_pressed
        } else if self.scene.hover == Some(b) {
            P.button_hover
        } else {
            P.button
        };
        if let Some(path) = rrect(r.x, r.y, r.w, r.h, radius) {
            self.fill(&path, solid(fade(fill, k)));
        }
    }

    /// "Open externally": a box outline with an arrow leaving its top-right corner.
    fn open_glyph(&mut self, b: Rect, col: Rgba) {
        let s = self.lay.s;
        let (cx, cy, h) = (b.x + b.w / 2.0, b.y + b.h / 2.0, 5.5 * s);
        let mut pb = PathBuilder::new();
        pb.move_to(cx - h * 0.2, cy - h);
        pb.line_to(cx - h, cy - h);
        pb.line_to(cx - h, cy + h);
        pb.line_to(cx + h, cy + h);
        pb.line_to(cx + h, cy + h * 0.2);
        pb.move_to(cx, cy);
        pb.line_to(cx + h, cy - h);
        pb.move_to(cx + h * 0.3, cy - h);
        pb.line_to(cx + h, cy - h);
        pb.line_to(cx + h, cy - h * 0.3);
        if let Some(path) = pb.finish() {
            let stroke = tiny_skia::Stroke {
                width: 1.4 * s,
                line_cap: tiny_skia::LineCap::Round,
                line_join: tiny_skia::LineJoin::Round,
                ..tiny_skia::Stroke::default()
            };
            self.pix
                .stroke_path(&path, &solid(col), &stroke, Transform::identity(), None);
        }
    }

    /// Small vector bell centred on (`cx`, `cy`).
    fn bell(&mut self, cx: f32, cy: f32, h: f32, col: Rgba) {
        let mut pb = PathBuilder::new();
        pb.move_to(cx - h * 0.75, cy + h * 0.45);
        pb.cubic_to(
            cx - h * 0.6,
            cy + h * 0.2,
            cx - h * 0.65,
            cy - h * 0.9,
            cx,
            cy - h * 0.9,
        );
        pb.cubic_to(
            cx + h * 0.65,
            cy - h * 0.9,
            cx + h * 0.6,
            cy + h * 0.2,
            cx + h * 0.75,
            cy + h * 0.45,
        );
        pb.close();
        pb.push_circle(cx, cy + h * 0.72, h * 0.2);
        if let Some(path) = pb.finish() {
            self.fill(&path, solid(col));
        }
    }

    fn media_content(&mut self, m: &MediaSnapshot, k: f32) {
        let (r, s) = (self.lay.card, self.lay.s);
        let c = M.card_cover * s;
        let top = r.y + M.inset * s;
        self.cover(
            Rect {
                x: r.x + M.inset * s,
                y: top,
                w: c,
                h: c,
            },
            10.0 * s,
            k,
        );
        let (l, right) = self.lay.column();
        // Row 1: "♪ App" in the accent color, level glyph at the far right.
        let px = M.app_font * s;
        let base = self.baseline(top + 8.0 * s, px);
        self.note(l + 3.0 * s, top + 7.0 * s, 3.2 * s, fade(P.accent, k));
        let app = ellipsize(
            self.fonts,
            FontKind::Text,
            &app_label(&m.app_id),
            px,
            right - l - 60.0 * s,
        );
        self.text(
            FontKind::Text,
            &app,
            l + 12.0 * s,
            base,
            px,
            fade(P.accent, k),
        );
        self.level(right, top + 8.0 * s, k);
        // Rows 2 and 3: bold title, secondary artist.
        let px = M.title_font * s;
        let bold = self.bold;
        let title = ellipsize(self.fonts, bold, &m.title, px, right - l);
        self.text(bold, &title, l, top + 34.0 * s, px, fade(P.text, k));
        let px = M.artist_font * s;
        let artist = ellipsize(self.fonts, FontKind::Text, &m.artist, px, right - l);
        self.text(
            FontKind::Text,
            &artist,
            l,
            top + 52.0 * s,
            px,
            fade(P.secondary, k),
        );

        // Progress: elapsed, thin track with a white fill, total. Hidden without a duration.
        if !m.duration.is_zero() {
            let cy = self.lay.progress_y();
            let px = M.time_font * s;
            let base = self.baseline(cy, px);
            let elapsed = format_time(self.scene.position);
            let total = format_time(m.duration);
            let (x0, x1) = (r.x + M.inset * s, r.x + r.w - M.inset * s);
            self.text(FontKind::Text, &elapsed, x0, base, px, fade(P.secondary, k));
            let tw = self.fonts.measure(FontKind::Text, &total, px);
            self.text(
                FontKind::Text,
                &total,
                x1 - tw,
                base,
                px,
                fade(P.secondary, k),
            );
            let room = 38.0 * s;
            let (tl, tr) = (x0 + room, x1 - room);
            let bh = M.bar_h * s;
            if let Some(path) = rrect(tl, cy - bh / 2.0, tr - tl, bh, bh / 2.0) {
                self.fill(&path, solid(fade(P.track, k)));
            }
            let frac =
                (self.scene.position.as_secs_f32() / m.duration.as_secs_f32()).clamp(0.0, 1.0);
            if frac > 0.0
                && let Some(path) = rrect(tl, cy - bh / 2.0, (tr - tl) * frac, bh, bh / 2.0)
            {
                self.fill(&path, solid(fade(P.fill, k)));
            }
        }

        for b in BUTTONS {
            let br = self.lay.button_rect(b);
            self.button_box(b, br, br.w / 2.0, k);
            let (cx, cy) = (br.x + br.w / 2.0, br.y + br.h / 2.0);
            self.glyph(b, cx, cy, br.w * 0.42, fade(P.text, k));
        }
    }

    /// Vector transport glyphs (no symbol font needed).
    fn glyph(&mut self, b: IslandButton, cx: f32, cy: f32, sz: f32, col: Rgba) {
        let h = sz / 2.0;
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
            IslandButton::PlayPause if self.scene.media.is_some_and(|m| m.playing) => {
                bar(&mut pb, cx - h * 0.6, h * 0.42, h * 0.85);
                bar(&mut pb, cx + h * 0.18, h * 0.42, h * 0.85);
            }
            IslandButton::PlayPause => tri(&mut pb, cx - h * 0.55, cx + h * 0.85),
            IslandButton::Next => {
                tri(&mut pb, cx - h * 0.8, cx + h * 0.45);
                bar(&mut pb, cx + h * 0.5, h * 0.25, h * 0.8);
            }
            IslandButton::Previous => {
                tri(&mut pb, cx + h * 0.8, cx - h * 0.45);
                bar(&mut pb, cx - h * 0.75, h * 0.25, h * 0.8);
            }
            IslandButton::OpenNotice | IslandButton::ViewAll => {}
        }
        if let Some(path) = pb.finish() {
            self.fill(&path, solid(col));
        }
    }
}

/// `text` cut with "…" so it fits `max_w` pixels.
fn ellipsize(fonts: &mut Fonts, kind: FontKind, text: &str, px: f32, max_w: f32) -> String {
    if fonts.measure(kind, text, px) <= max_w {
        return text.to_owned();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let s: String = chars.iter().collect::<String>().trim_end().to_owned() + "…";
        if fonts.measure(kind, &s, px) <= max_w {
            return s;
        }
    }
    String::new()
}

#[cfg(test)]
mod tests;
