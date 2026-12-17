//! CPU painter of the tray panels (RF-011, ADR-021): volume, network and language, opened
//! above the clicked pill segment. tiny-skia shapes + ab_glyph text, no OS access (ADR-016).
//!
//! A panel is a list of [`Row`]s built from `core::tray_panel` data by the `*_rows`
//! functions; [`layout`] places them, [`hit_test`] maps a pointer to a row. Lengths live in
//! [`M`] (DIP, PRELIMINARY like every token, DESIGN "Painéis da bandeja"); colors follow the
//! Dock's theme (`dark`) and accent, on an opaque card like the Dock's tooltip.

// Same glyph cache and shapes as the Dock painter (see `island_painter` for why).
#[allow(dead_code, clippy::duplicate_mod)]
#[path = "../dock_painter/shapes.rs"]
mod shapes;
#[allow(dead_code, clippy::duplicate_mod)]
#[path = "../dock_painter/text.rs"]
mod text;

use ab_glyph::FontVec;
use tiny_skia::{FillRule, Paint, Pixmap, Transform};

use crate::config::Rgba;
use crate::core::tray_panel::{InputLanguage, NetworkStatus, OutputDevice, signal_bars};
use crate::presentation::tokens::contrast;
use shapes::{rrect, solid};
use text::{FontKind, Fonts};

pub use super::dock_painter::{DockFonts, PainterError};

/// Panel lengths in DIP.
pub struct PanelMetrics {
    /// Transparent margin around the card for the shadow.
    pub margin: f32,
    pub width: f32,
    pub radius: f32,
    /// Card edge to the row's hover fill.
    pub pad: f32,
    pub row_radius: f32,
    pub volume_h: f32,
    pub toggle_h: f32,
    pub item_h: f32,
    pub item_detail_h: f32,
    pub section_h: f32,
    pub link_h: f32,
    pub note_h: f32,
    /// Icon column (row left edge to the text).
    pub icon_col: f32,
    pub icon: f32,
    pub font: f32,
    pub small_font: f32,
    pub switch_w: f32,
    pub switch_h: f32,
    pub track_h: f32,
    pub knob: f32,
    /// Percent text column at the right of the volume track.
    pub percent_w: f32,
    /// Gap between the panel and the Dock's capsule.
    pub gap: f32,
}

pub const M: PanelMetrics = PanelMetrics {
    margin: 10.0,
    width: 320.0,
    radius: 12.0,
    pad: 6.0,
    row_radius: 6.0,
    volume_h: 52.0,
    toggle_h: 44.0,
    item_h: 40.0,
    item_detail_h: 50.0,
    section_h: 30.0,
    link_h: 36.0,
    note_h: 44.0,
    icon_col: 44.0,
    icon: 16.0,
    font: 13.0,
    small_font: 11.5,
    switch_w: 40.0,
    switch_h: 20.0,
    track_h: 4.0,
    knob: 16.0,
    percent_w: 44.0,
    gap: 10.0,
};

/// Panel colors (straight alpha).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanelPalette {
    pub card: Rgba,
    pub border: Rgba,
    pub shadow: Rgba,
    pub text: Rgba,
    pub secondary: Rgba,
    pub accent: Rgba,
    /// Text and knob on the accent (switch on, check).
    pub on_accent: Rgba,
    pub hover: Rgba,
    pub pressed: Rgba,
    pub track: Rgba,
    pub divider: Rgba,
    pub switch_off: Rgba,
}

const fn c(r: u8, g: u8, b: u8, a: u8) -> Rgba {
    Rgba { r, g, b, a }
}

impl PanelPalette {
    /// The Dock's theme and accent on an opaque card (the tooltip's material, fully opaque
    /// so text stays readable over any wallpaper).
    pub fn new(dark: bool, accent: Rgba) -> Self {
        // White like Windows while it keeps 3:1; theme accents such as gold or pink need dark ink.
        let (white, ink) = (c(255, 255, 255, 255), c(20, 20, 20, 255));
        let on_accent = if contrast(white, accent) >= 3.0 {
            white
        } else {
            ink
        };
        if dark {
            Self {
                card: c(36, 36, 40, 250),
                border: c(255, 255, 255, 36),
                shadow: c(0, 0, 0, 30),
                text: c(245, 245, 245, 255),
                secondary: c(168, 168, 168, 255),
                accent,
                on_accent,
                hover: c(255, 255, 255, 22),
                pressed: c(255, 255, 255, 40),
                track: c(255, 255, 255, 56),
                divider: c(255, 255, 255, 28),
                switch_off: c(255, 255, 255, 150),
            }
        } else {
            Self {
                card: c(250, 250, 250, 252),
                border: c(0, 0, 0, 30),
                shadow: c(0, 0, 0, 14),
                text: c(25, 25, 25, 255),
                secondary: c(89, 89, 89, 255),
                accent,
                on_accent,
                hover: c(0, 0, 0, 14),
                pressed: c(0, 0, 0, 28),
                track: c(0, 0, 0, 40),
                divider: c(0, 0, 0, 22),
                switch_off: c(0, 0, 0, 140),
            }
        }
    }
}

/// What a row does when clicked. Indices point into the lists the rows were built from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelAction {
    /// The speaker button of the volume row.
    Mute,
    /// The volume track (level from the pointer's x).
    Volume,
    Device(usize),
    WifiRadio,
    Bluetooth,
    Network(usize),
    Language(usize),
    /// A Windows Settings page or system UI by URI.
    Open(&'static str),
}

#[derive(Debug, Clone, PartialEq)]
pub enum RowKind {
    Volume {
        level: f32,
        muted: bool,
    },
    Toggle {
        on: bool,
    },
    /// A device or language; `selected` shows the check mark.
    Choice {
        selected: bool,
    },
    Wifi {
        bars: u8,
        secured: bool,
        connected: bool,
    },
    /// Small secondary heading.
    Section,
    /// Secondary text without action (empty list, access denied).
    Note,
    Link,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub kind: RowKind,
    /// Segoe Fluent Icons / MDL2 codepoint.
    pub icon: Option<char>,
    pub label: String,
    pub detail: Option<String>,
    pub action: Option<PanelAction>,
}

impl Row {
    fn new(kind: RowKind, icon: Option<char>, label: &str, action: Option<PanelAction>) -> Self {
        Self {
            kind,
            icon,
            label: label.to_owned(),
            detail: None,
            action,
        }
    }

    fn height(&self) -> f32 {
        match self.kind {
            RowKind::Volume { .. } => M.volume_h,
            RowKind::Toggle { .. } => M.toggle_h,
            RowKind::Section => M.section_h,
            RowKind::Link => M.link_h,
            RowKind::Note => M.note_h,
            RowKind::Choice { .. } | RowKind::Wifi { .. } if self.detail.is_some() => {
                M.item_detail_h
            }
            RowKind::Choice { .. } | RowKind::Wifi { .. } => M.item_h,
        }
    }
}

// Segoe Fluent Icons / MDL2 Assets codepoints.
const ICON_SPEAKERS: char = '\u{E7F5}';
const ICON_HEADPHONE: char = '\u{E7F6}';
const ICON_MUTE: char = '\u{E74F}';
const ICON_MIXER: char = '\u{E9E9}';
const ICON_SETTINGS: char = '\u{E713}';
const ICON_WIFI: char = '\u{E701}';
const ICON_ETHERNET: char = '\u{E839}';
const ICON_BLUETOOTH: char = '\u{E702}';
const ICON_LOCK: char = '\u{E72E}';
const ICON_CHECK: char = '\u{E73E}';
const ICON_KEYBOARD: char = '\u{E765}';
const ICON_GLOBE: char = '\u{E774}';
/// Wifi1..Wifi3 (one to three arcs); four bars is the full `ICON_WIFI`.
const ICON_WIFI_BARS: [char; 3] = ['\u{E872}', '\u{E873}', '\u{E874}'];

pub const URI_SOUND: &str = "ms-settings:sound";
pub const URI_MIXER: &str = "ms-settings:apps-volume";
pub const URI_NETWORK: &str = "ms-settings:network";
pub const URI_WIFI_PICKER: &str = "ms-availablenetworks:";
pub const URI_BLUETOOTH: &str = "ms-settings:bluetooth";
pub const URI_LOCATION: &str = "ms-settings:privacy-location";
pub const URI_LANGUAGE: &str = "ms-settings:regionlanguage";

/// Headphones get their own glyph; the rest are speakers. Friendly names are the only hint
/// the endpoint API gives without extra property reads.
fn device_icon(name: &str) -> char {
    let n = name.to_lowercase();
    let headset = ["fone", "headphone", "headset", "earbud", "buds", "airpods"];
    if headset.iter().any(|k| n.contains(k)) {
        ICON_HEADPHONE
    } else {
        ICON_SPEAKERS
    }
}

/// Volume panel: master level (`None` = no output device), the output list and links.
/// Without `can_switch` the devices are still listed; a click opens Sound settings.
pub fn volume_rows(level: Option<(f32, bool)>, devices: &[OutputDevice]) -> Vec<Row> {
    let mut rows = Vec::new();
    if let Some((level, muted)) = level {
        rows.push(Row::new(
            RowKind::Volume {
                level: level.clamp(0.0, 1.0),
                muted,
            },
            None,
            "Volume",
            Some(PanelAction::Volume),
        ));
    }
    rows.push(Row::new(RowKind::Section, None, "Saída de som", None));
    if devices.is_empty() {
        rows.push(Row::new(
            RowKind::Note,
            None,
            "Nenhum dispositivo de saída encontrado.",
            None,
        ));
    }
    for (i, d) in devices.iter().enumerate() {
        rows.push(Row::new(
            RowKind::Choice {
                selected: d.is_default,
            },
            Some(device_icon(&d.name)),
            &d.name,
            Some(PanelAction::Device(i)),
        ));
    }
    rows.push(Row::new(
        RowKind::Link,
        Some(ICON_MIXER),
        "Mixer de volume",
        Some(PanelAction::Open(URI_MIXER)),
    ));
    rows.push(Row::new(
        RowKind::Link,
        Some(ICON_SETTINGS),
        "Configurações de som",
        Some(PanelAction::Open(URI_SOUND)),
    ));
    rows
}

/// At most this many Wi-Fi networks; the rest are one click away in Windows' picker.
pub const MAX_NETWORKS: usize = 6;

/// Network panel: Wi-Fi switch and networks (or the cable line), Bluetooth switch, links.
pub fn network_rows(s: &NetworkStatus) -> Vec<Row> {
    let mut rows = Vec::new();
    if let Some(on) = s.wifi_on {
        rows.push(Row::new(
            RowKind::Toggle { on },
            Some(ICON_WIFI),
            "Wi-Fi",
            Some(PanelAction::WifiRadio),
        ));
    }
    if s.wired && !s.networks.iter().any(|n| n.connected) {
        rows.push(Row::new(
            RowKind::Choice { selected: true },
            Some(ICON_ETHERNET),
            "Conectado por cabo",
            None,
        ));
    }
    if s.wifi_on == Some(true) {
        if s.list_denied {
            rows.push(Row {
                detail: Some("Ative o acesso à localização para listar as redes.".into()),
                ..Row::new(
                    RowKind::Choice { selected: false },
                    Some(ICON_WIFI),
                    "Redes não listadas",
                    Some(PanelAction::Open(URI_LOCATION)),
                )
            });
        } else if s.networks.is_empty() {
            rows.push(Row::new(RowKind::Note, None, "Procurando redes…", None));
        }
        for (i, n) in s.networks.iter().take(MAX_NETWORKS).enumerate() {
            rows.push(Row {
                detail: n.connected.then(|| "Conectado".to_owned()),
                ..Row::new(
                    RowKind::Wifi {
                        bars: signal_bars(n.signal),
                        secured: n.secured,
                        connected: n.connected,
                    },
                    None,
                    &n.ssid,
                    Some(PanelAction::Network(i)),
                )
            });
        }
    }
    if let Some(on) = s.bluetooth_on {
        rows.push(Row::new(
            RowKind::Toggle { on },
            Some(ICON_BLUETOOTH),
            "Bluetooth",
            Some(PanelAction::Bluetooth),
        ));
    }
    // Links last, below the divider.
    if s.wifi_on == Some(true) {
        rows.push(Row::new(
            RowKind::Link,
            Some(ICON_WIFI),
            "Mais redes Wi-Fi",
            Some(PanelAction::Open(URI_WIFI_PICKER)),
        ));
    }
    if s.bluetooth_on.is_some() {
        rows.push(Row::new(
            RowKind::Link,
            Some(ICON_BLUETOOTH),
            "Dispositivos Bluetooth",
            Some(PanelAction::Open(URI_BLUETOOTH)),
        ));
    }
    rows.push(Row::new(
        RowKind::Link,
        Some(ICON_SETTINGS),
        "Rede e Internet",
        Some(PanelAction::Open(URI_NETWORK)),
    ));
    rows
}

/// Language panel: installed input languages (current one checked) and the settings link.
pub fn language_rows(langs: &[InputLanguage], current: isize) -> Vec<Row> {
    let mut rows = vec![Row::new(RowKind::Section, None, "Idioma de entrada", None)];
    for (i, l) in langs.iter().enumerate() {
        rows.push(Row {
            detail: Some(l.tag.clone()).filter(|t| !t.is_empty()),
            ..Row::new(
                RowKind::Choice {
                    selected: l.hkl == current,
                },
                Some(ICON_KEYBOARD),
                &l.name,
                Some(PanelAction::Language(i)),
            )
        });
    }
    rows.push(Row::new(
        RowKind::Link,
        Some(ICON_GLOBE),
        "Configurações de idioma",
        Some(PanelAction::Open(URI_LANGUAGE)),
    ));
    rows
}

/// Rows placed in DIP inside the card (origin = card's top-left).
#[derive(Debug, Clone, PartialEq)]
pub struct PanelLayout {
    /// (top, height) per row.
    pub rows: Vec<(f32, f32)>,
    /// Card size in DIP.
    pub card_w: f32,
    pub card_h: f32,
    /// A divider sits above row `i` (first link after content).
    pub divider_before: Option<usize>,
}

pub fn layout(rows: &[Row]) -> PanelLayout {
    let mut y = M.pad;
    let mut out = Vec::with_capacity(rows.len());
    let first_link = rows.iter().position(|r| r.kind == RowKind::Link);
    let divider_before = first_link.filter(|&i| i > 0);
    for (i, r) in rows.iter().enumerate() {
        if Some(i) == divider_before {
            y += M.pad * 2.0;
        }
        let h = r.height();
        out.push((y, h));
        y += h;
    }
    PanelLayout {
        rows: out,
        card_w: M.width,
        card_h: y + M.pad,
        divider_before,
    }
}

/// Frame size in physical px (card plus the shadow margin).
pub fn frame_size(rows: &[Row], scale: f32) -> (u32, u32) {
    let l = layout(rows);
    (
        ((l.card_w + 2.0 * M.margin) * scale).ceil() as u32,
        ((l.card_h + 2.0 * M.margin) * scale).ceil() as u32,
    )
}

/// Frame px of the card's bottom edge from the frame's bottom (the shadow margin).
pub fn bottom_margin_px(scale: f32) -> i32 {
    (M.margin * scale).round() as i32
}

/// Row under (`x`, `y`) frame px, with the action it triggers there.
pub fn hit_test(rows: &[Row], scale: f32, x: f32, y: f32) -> Option<(usize, PanelAction)> {
    let (cx, cy) = (x / scale - M.margin, y / scale - M.margin);
    if cx < M.pad || cx > M.width - M.pad {
        return None;
    }
    let l = layout(rows);
    let i = l
        .rows
        .iter()
        .position(|&(top, h)| cy >= top && cy < top + h)?;
    let row = rows.get(i)?;
    let action = match row.kind {
        RowKind::Volume { .. } if cx < M.pad + M.icon_col => PanelAction::Mute,
        _ => row.action?,
    };
    Some((i, action))
}

/// Volume level for a pointer at frame x px on the volume row's track.
pub fn track_level(scale: f32, x: f32) -> f32 {
    let (x0, x1) = track_span();
    ((x / scale - M.margin - x0) / (x1 - x0)).clamp(0.0, 1.0)
}

/// Track ends in card DIP.
fn track_span() -> (f32, f32) {
    (M.pad + M.icon_col, M.width - M.pad - M.percent_w)
}

/// What the panel shows this frame.
pub struct PanelScene<'a> {
    pub rows: &'a [Row],
    pub hover: Option<usize>,
    pub pressed: Option<usize>,
    pub palette: PanelPalette,
    pub scale: f32,
}

pub struct TrayPanelPainter {
    fonts: Fonts,
    pix: Option<Pixmap>,
}

impl TrayPanelPainter {
    pub fn new(fonts: DockFonts) -> Result<Self, PainterError> {
        let text = FontVec::try_from_vec(fonts.text).map_err(|_| PainterError::InvalidTextFont)?;
        let symbols = fonts.symbols.and_then(|b| FontVec::try_from_vec(b).ok());
        Ok(Self {
            fonts: Fonts::new(text, symbols),
            pix: None,
        })
    }

    /// Paints premultiplied BGRA into `out`; returns its size in px.
    pub fn paint_into(&mut self, scene: &PanelScene, out: &mut Vec<u8>) -> (u32, u32) {
        let (w, h) = frame_size(scene.rows, scene.scale);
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
            scene,
            s: scene.scale,
            p: scene.palette,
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

struct Ctx<'a> {
    pix: &'a mut Pixmap,
    fonts: &'a mut Fonts,
    scene: &'a PanelScene<'a>,
    s: f32,
    p: PanelPalette,
}

impl Ctx<'_> {
    fn fill_rrect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, col: Rgba) {
        let s = self.s;
        if let Some(path) = rrect(x * s, y * s, w * s, h * s, r * s) {
            let paint: Paint = solid(col);
            self.pix.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }

    /// Text at DIP (`x`, `baseline`), cut with an ellipsis to `max_w` DIP.
    fn text(&mut self, s: &str, x: f32, baseline: f32, px: f32, max_w: f32, col: Rgba) {
        let sc = self.s;
        let fit = fit_text(self.fonts, s, px * sc, max_w * sc);
        self.fonts.draw(
            self.pix,
            FontKind::Text,
            &fit,
            (x * sc, baseline * sc, px * sc),
            col,
        );
    }

    /// Symbol glyph centered at DIP (`cx`, `cy`); nothing when the font lacks it.
    fn glyph(&mut self, ch: char, cx: f32, cy: f32, size: f32, col: Rgba) {
        if !self.fonts.symbol_available(ch) {
            return;
        }
        let sc = self.s;
        let px = size * sc;
        let w = self.fonts.measure(FontKind::Symbols, &ch.to_string(), px);
        let (asc, desc) = self.fonts.vmetrics(FontKind::Symbols, px);
        let baseline = cy * sc + (asc + desc) / 2.0;
        self.fonts.draw(
            self.pix,
            FontKind::Symbols,
            &ch.to_string(),
            (cx * sc - w / 2.0, baseline, px),
            col,
        );
    }

    fn paint(&mut self) {
        let l = layout(self.scene.rows);
        let (x0, y0) = (M.margin, M.margin);
        for i in 1..=3 {
            let e = i as f32 * 2.0;
            self.fill_rrect(
                x0 - e,
                y0 - e + 2.0,
                l.card_w + 2.0 * e,
                l.card_h + 2.0 * e,
                M.radius + e,
                self.p.shadow,
            );
        }
        self.fill_rrect(x0, y0, l.card_w, l.card_h, M.radius, self.p.border);
        let b = 1.0 / self.s;
        self.fill_rrect(
            x0 + b,
            y0 + b,
            l.card_w - 2.0 * b,
            l.card_h - 2.0 * b,
            M.radius - b,
            self.p.card,
        );
        if let Some(i) = l.divider_before
            && let Some(&(top, _)) = l.rows.get(i)
        {
            let y = y0 + top - M.pad;
            self.fill_rrect(
                x0 + M.pad * 2.0,
                y,
                l.card_w - M.pad * 4.0,
                b,
                0.0,
                self.p.divider,
            );
        }
        for (i, row) in self.scene.rows.iter().enumerate() {
            let Some(&(top, h)) = l.rows.get(i) else {
                continue;
            };
            self.row(i, row, x0 + M.pad, y0 + top, l.card_w - 2.0 * M.pad, h);
        }
    }

    fn row(&mut self, i: usize, row: &Row, x: f32, y: f32, w: f32, h: f32) {
        let p = self.p;
        let interactive = row.action.is_some() && !matches!(row.kind, RowKind::Volume { .. });
        if interactive && self.scene.pressed == Some(i) {
            self.fill_rrect(x, y, w, h, M.row_radius, p.pressed);
        } else if interactive && self.scene.hover == Some(i) {
            self.fill_rrect(x, y, w, h, M.row_radius, p.hover);
        }
        let icon_cx = x + M.icon_col / 2.0;
        let cy = y + h / 2.0;
        let text_x = x + M.icon_col;
        let (font, small) = (M.font, M.small_font);
        match &row.kind {
            RowKind::Volume { level, muted } => {
                let hovered = self.scene.hover == Some(i);
                if hovered {
                    self.fill_rrect(icon_cx - 16.0, cy - 16.0, 32.0, 32.0, 6.0, p.hover);
                }
                let ch = if *muted || *level <= 0.0 {
                    ICON_MUTE
                } else {
                    char::from_u32(0xE992 + (level * 3.0).ceil().clamp(1.0, 3.0) as u32)
                        .unwrap_or(ICON_SPEAKERS)
                };
                self.glyph(ch, icon_cx, cy, M.icon + 2.0, p.text);
                let (t0, t1) = track_span();
                let (tx0, tx1) = (M.margin + t0, M.margin + t1);
                let fill_col = if *muted { p.secondary } else { p.accent };
                self.fill_rrect(
                    tx0,
                    cy - M.track_h / 2.0,
                    tx1 - tx0,
                    M.track_h,
                    2.0,
                    p.track,
                );
                let kx = tx0 + (tx1 - tx0) * level;
                self.fill_rrect(
                    tx0,
                    cy - M.track_h / 2.0,
                    kx - tx0,
                    M.track_h,
                    2.0,
                    fill_col,
                );
                self.fill_rrect(
                    kx - M.knob / 2.0,
                    cy - M.knob / 2.0,
                    M.knob,
                    M.knob,
                    M.knob / 2.0,
                    fill_col,
                );
                let inner = M.knob * 0.45;
                self.fill_rrect(
                    kx - inner / 2.0,
                    cy - inner / 2.0,
                    inner,
                    inner,
                    inner / 2.0,
                    p.card,
                );
                let pct = format!("{}", (level * 100.0).round() as u32);
                let pw = self.fonts.measure(FontKind::Text, &pct, font * self.s) / self.s;
                let px = x + w - M.percent_w / 2.0 - pw / 2.0 + 4.0;
                self.text(&pct, px, cy + font * 0.36, font, M.percent_w, p.text);
            }
            RowKind::Section => {
                self.text(
                    &row.label,
                    x + 10.0,
                    y + h - 10.0,
                    small,
                    w - 20.0,
                    p.secondary,
                );
            }
            RowKind::Note => {
                self.text(
                    &row.label,
                    x + 10.0,
                    cy + small * 0.36,
                    small,
                    w - 20.0,
                    p.secondary,
                );
            }
            RowKind::Toggle { on } => {
                if let Some(ch) = row.icon {
                    self.glyph(ch, icon_cx, cy, M.icon, p.text);
                }
                let label_w = w - M.icon_col - M.switch_w - 16.0;
                self.text(&row.label, text_x, cy + font * 0.36, font, label_w, p.text);
                let state = if *on { "Ligado" } else { "Desligado" };
                let sw_x = x + w - M.switch_w - 10.0;
                let sw = self.fonts.measure(FontKind::Text, state, small * self.s) / self.s;
                self.text(
                    state,
                    sw_x - sw - 8.0,
                    cy + small * 0.36,
                    small,
                    80.0,
                    p.secondary,
                );
                self.switch(sw_x, cy, *on);
            }
            RowKind::Choice { selected } => {
                if let Some(ch) = row.icon {
                    self.glyph(ch, icon_cx, cy, M.icon, p.text);
                }
                self.label_and_detail(row, text_x, cy, w - M.icon_col - 36.0);
                if *selected {
                    self.glyph(ICON_CHECK, x + w - 18.0, cy, M.icon - 2.0, p.accent);
                }
            }
            RowKind::Wifi {
                bars,
                secured,
                connected,
            } => {
                let ch = match bars {
                    1..=3 => ICON_WIFI_BARS[usize::from(*bars) - 1],
                    _ => ICON_WIFI,
                };
                let col = if *connected { p.accent } else { p.text };
                if ch != ICON_WIFI {
                    // The missing bars stay visible, faint, like the Windows icon.
                    self.glyph(ICON_WIFI, icon_cx, cy, M.icon, p.track);
                }
                self.glyph(ch, icon_cx, cy, M.icon, col);
                self.label_and_detail(row, text_x, cy, w - M.icon_col - 36.0);
                if *secured {
                    self.glyph(ICON_LOCK, x + w - 18.0, cy, M.icon - 4.0, p.secondary);
                }
            }
            RowKind::Link => {
                if let Some(ch) = row.icon {
                    self.glyph(ch, icon_cx, cy, M.icon - 2.0, p.secondary);
                }
                self.label_and_detail(row, text_x, cy, w - M.icon_col - 12.0);
            }
        }
    }

    fn label_and_detail(&mut self, row: &Row, x: f32, cy: f32, max_w: f32) {
        let p = self.p;
        match &row.detail {
            Some(d) => {
                self.text(&row.label, x, cy - 2.0, M.font, max_w, p.text);
                self.text(
                    d,
                    x,
                    cy + M.small_font + 1.0,
                    M.small_font,
                    max_w,
                    p.secondary,
                );
            }
            None => self.text(&row.label, x, cy + M.font * 0.36, M.font, max_w, p.text),
        }
    }

    /// Windows-style switch: filled accent when on, outlined when off.
    fn switch(&mut self, x: f32, cy: f32, on: bool) {
        let p = self.p;
        let (w, h) = (M.switch_w, M.switch_h);
        let y = cy - h / 2.0;
        let knob = h - 8.0;
        if on {
            self.fill_rrect(x, y, w, h, h / 2.0, p.accent);
            self.fill_rrect(
                x + w - 4.0 - knob,
                cy - knob / 2.0,
                knob,
                knob,
                knob / 2.0,
                p.on_accent,
            );
        } else {
            self.fill_rrect(x, y, w, h, h / 2.0, p.switch_off);
            let b = 1.0;
            self.fill_rrect(x + b, y + b, w - 2.0 * b, h - 2.0 * b, h / 2.0 - b, p.card);
            self.fill_rrect(
                x + 4.0,
                cy - knob / 2.0,
                knob,
                knob,
                knob / 2.0,
                p.switch_off,
            );
        }
    }
}

/// `s` cut with "…" to fit `max_px`.
fn fit_text(fonts: &mut Fonts, s: &str, px: f32, max_px: f32) -> String {
    if fonts.measure(FontKind::Text, s, px) <= max_px {
        return s.to_owned();
    }
    let mut out: String = s.to_owned();
    while !out.is_empty() {
        out.pop();
        let candidate = format!("{}…", out.trim_end());
        if fonts.measure(FontKind::Text, &candidate, px) <= max_px {
            return candidate;
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::tray_panel::WifiNetwork;

    #[test]
    fn knob_ink_reads_on_every_theme_accent() {
        let blue = PanelPalette::new(true, c(0, 136, 245, 255));
        assert_eq!(blue.on_accent, c(255, 255, 255, 255));
        let gold = PanelPalette::new(true, c(246, 202, 104, 255));
        assert_eq!(gold.on_accent, c(20, 20, 20, 255));
        for dock_theme in crate::config::DockTheme::ALL {
            let a = crate::config::Appearance {
                dock_theme,
                ..Default::default()
            };
            let t = crate::presentation::tokens::DockTokens::for_theme(
                crate::config::Theme::Dark,
                crate::config::Preset::default(),
                &a,
            );
            let p = PanelPalette::new(t.dark, t.palette.accent);
            assert!(contrast(p.on_accent, p.accent) >= 3.0, "{dock_theme:?}");
        }
    }

    fn langs() -> Vec<InputLanguage> {
        vec![
            InputLanguage {
                hkl: 0x0416_0416,
                name: "Português (Brasil)".into(),
                tag: "pt-BR".into(),
            },
            InputLanguage {
                hkl: 0x0409_0409,
                name: "Inglês (Estados Unidos)".into(),
                tag: "en-US".into(),
            },
        ]
    }

    fn devices() -> Vec<OutputDevice> {
        vec![
            OutputDevice {
                id: "a".into(),
                name: "Alto-falantes (Realtek(R) Audio)".into(),
                is_default: true,
            },
            OutputDevice {
                id: "b".into(),
                name: "Fone de ouvido (WH-1000XM4)".into(),
                is_default: false,
            },
        ]
    }

    fn network() -> NetworkStatus {
        NetworkStatus {
            wifi_on: Some(true),
            networks: vec![
                WifiNetwork {
                    ssid: "Casa 5G".into(),
                    signal: 88,
                    secured: true,
                    connected: true,
                    profile: Some("Casa 5G".into()),
                },
                WifiNetwork {
                    ssid: "Vizinho".into(),
                    signal: 35,
                    secured: true,
                    connected: false,
                    profile: None,
                },
                WifiNetwork {
                    ssid: "Cafe aberto".into(),
                    signal: 12,
                    secured: false,
                    connected: false,
                    profile: None,
                },
            ],
            list_denied: false,
            wired: false,
            bluetooth_on: Some(false),
        }
    }

    #[test]
    fn language_rows_mark_current_and_end_with_link() {
        let rows = language_rows(&langs(), 0x0409_0409);
        assert_eq!(rows[2].kind, RowKind::Choice { selected: true });
        assert_eq!(rows[1].kind, RowKind::Choice { selected: false });
        assert_eq!(
            rows.last().and_then(|r| r.action),
            Some(PanelAction::Open(URI_LANGUAGE))
        );
    }

    #[test]
    fn volume_rows_list_devices_with_default_checked() {
        let rows = volume_rows(Some((0.4, false)), &devices());
        assert!(matches!(rows[0].kind, RowKind::Volume { .. }));
        assert_eq!(rows[2].action, Some(PanelAction::Device(0)));
        assert_eq!(rows[2].kind, RowKind::Choice { selected: true });
        assert_eq!(rows[3].icon, Some(ICON_HEADPHONE));
        assert!(
            rows.iter()
                .any(|r| r.action == Some(PanelAction::Open(URI_MIXER)))
        );
        // No endpoint: no slider, a note instead of devices.
        let empty = volume_rows(None, &[]);
        assert!(
            empty
                .iter()
                .all(|r| !matches!(r.kind, RowKind::Volume { .. }))
        );
        assert!(empty.iter().any(|r| r.kind == RowKind::Note));
    }

    #[test]
    fn network_rows_cover_wifi_cable_and_bluetooth() {
        let rows = network_rows(&network());
        assert_eq!(rows[0].action, Some(PanelAction::WifiRadio));
        assert_eq!(rows[1].detail.as_deref(), Some("Conectado"));
        assert!(
            rows.iter()
                .any(|r| r.action == Some(PanelAction::Bluetooth))
        );
        // Wi-Fi off: no list. Cable without Wi-Fi: the cable line.
        let wired = NetworkStatus {
            wifi_on: None,
            wired: true,
            ..NetworkStatus::default()
        };
        let rows = network_rows(&wired);
        assert_eq!(rows[0].label, "Conectado por cabo");
        let denied = NetworkStatus {
            list_denied: true,
            networks: Vec::new(),
            ..network()
        };
        assert!(
            network_rows(&denied)
                .iter()
                .any(|r| r.action == Some(PanelAction::Open(URI_LOCATION)))
        );
    }

    #[test]
    fn hit_test_maps_rows_and_volume_regions() {
        let rows = volume_rows(Some((0.5, false)), &devices());
        let l = layout(&rows);
        let s = 1.5;
        let at = |cx: f32, row: usize| {
            let (top, h) = l.rows[row];
            hit_test(
                &rows,
                s,
                (M.margin + cx) * s,
                (M.margin + top + h / 2.0) * s,
            )
        };
        assert_eq!(at(20.0, 0), Some((0, PanelAction::Mute)));
        assert_eq!(at(150.0, 0), Some((0, PanelAction::Volume)));
        assert_eq!(at(150.0, 3), Some((3, PanelAction::Device(1))));
        assert_eq!(at(150.0, 1), None, "section heading has no action");
        assert_eq!(hit_test(&rows, s, 1.0, 1.0), None, "shadow margin");
        let (t0, t1) = track_span();
        assert_eq!(track_level(1.0, M.margin + t0 - 5.0), 0.0);
        assert_eq!(track_level(1.0, M.margin + t1 + 5.0), 1.0);
        assert!((track_level(1.0, M.margin + (t0 + t1) / 2.0) - 0.5).abs() < 1e-4);
    }

    #[test]
    fn layout_puts_a_divider_before_links() {
        let rows = language_rows(&langs(), 0);
        let l = layout(&rows);
        assert_eq!(l.divider_before, Some(3));
        let (w, h) = frame_size(&rows, 2.0);
        assert_eq!(w, ((M.width + 2.0 * M.margin) * 2.0).ceil() as u32);
        assert!(h as f32 > l.card_h * 2.0);
    }

    /// Writes one PNG per panel and theme to `WINMCDOCK_TEST_OUT` for a visual check.
    #[test]
    #[ignore = "manual: writes PNGs; needs WINMCDOCK_TEST_OUT and the Windows fonts"]
    fn render_panels_to_png() {
        let out = std::path::PathBuf::from(std::env::var("WINMCDOCK_TEST_OUT").expect("out dir"));
        let fonts_dir = std::path::PathBuf::from(r"C:\Windows\Fonts");
        let read = |names: &[&str]| {
            names
                .iter()
                .find_map(|n| std::fs::read(fonts_dir.join(n)).ok())
        };
        let mut painter = TrayPanelPainter::new(DockFonts {
            text: read(&["SegUIVar.ttf", "segoeui.ttf"]).expect("text font"),
            symbols: read(&["SegoeIcons.ttf", "segmdl2.ttf"]),
        })
        .expect("painter");
        let wired = NetworkStatus {
            wifi_on: Some(false),
            wired: true,
            bluetooth_on: Some(true),
            ..NetworkStatus::default()
        };
        let panels = [
            (
                "volume",
                volume_rows(Some((0.62, false)), &devices()),
                Some(3),
            ),
            ("network", network_rows(&network()), Some(2)),
            ("network-wired", network_rows(&wired), None),
            ("language", language_rows(&langs(), 0x0416_0416), Some(2)),
        ];
        for (name, rows, hover) in &panels {
            for (theme, dark) in [("dark", true), ("light", false)] {
                let accent = if dark {
                    c(0, 136, 245, 255)
                } else {
                    c(0, 104, 200, 255)
                };
                let scene = PanelScene {
                    rows,
                    hover: *hover,
                    pressed: None,
                    palette: PanelPalette::new(dark, accent),
                    scale: 1.5,
                };
                let mut buf = Vec::new();
                let (w, h) = painter.paint_into(&scene, &mut buf);
                // Back to straight RGBA over a mid-grey wallpaper stand-in for the PNG.
                let bg = if dark { 70u32 } else { 200u32 };
                let mut px = tiny_skia::Pixmap::new(w, h).expect("pixmap");
                for (d, s) in px.data_mut().chunks_mut(4).zip(buf.chunks(4)) {
                    let a = u32::from(s[3]);
                    let mix = |c: u8| (u32::from(c) + bg * (255 - a) / 255).min(255) as u8;
                    d.copy_from_slice(&[mix(s[2]), mix(s[1]), mix(s[0]), 255]);
                }
                let path = out.join(format!("tray-panel-{name}-{theme}.png"));
                px.save_png(&path).expect("png");
                println!("{}", path.display());
            }
        }
    }
}
