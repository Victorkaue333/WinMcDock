//! The Dock's own tray panels (RF-011, ADR-021): volume, network and language, opened right
//! above the clicked pill segment of the primary Dock or of a copy on another monitor.
//!
//! One panel at a time. It closes on a second click of its segment, a click elsewhere on the
//! Dock, Esc, or when it loses the foreground (click outside, app switch). Event-driven
//! (ADR-007): no timer; while closed nothing runs. Watchers (output devices, Wi-Fi) live only
//! while their panel is open. Device ids, names and SSIDs are never logged.

use std::path::Path;
use std::sync::mpsc::{self, Sender};

use tracing::{debug, info, warn};

use super::{App, background, log_err, post, with_app};
use crate::core::tray_panel::{
    DeviceChange, InputLanguage, NetworkStatus, OutputDevice, PanelKind, ScreenRect, WifiClick,
    apply_device_change, foreground_closes, merge_networks, place_panel, press_closes,
    system_default_moved, try_or_fallback, wifi_click,
};
use crate::core::{
    BgraFrame, Command, DockItem, PlatformEvent, SystemControlKind, SystemSurface, WindowId,
};
use crate::platform::windows::bluetooth::{self, RadioType};
use crate::platform::windows::tray_panel_window::{
    PanelInput, PanelKey, TrayPanelWindow, cursor_pos, foreground_window, restore_foreground,
};
use crate::platform::windows::{WindowsPlatform, audio, audio_devices, input_lang, launcher, wifi};
use crate::platform::{PhysicalRect, SurfaceInput, SystemAudio};
use crate::presentation::dock_painter::HitTarget;
use crate::presentation::tray_panel_painter::{
    M, PanelAction, PanelPalette, PanelScene, Row, RowKind, TrayPanelPainter, URI_BLUETOOTH,
    URI_SOUND, URI_WIFI_PICKER, bottom_margin_px, hit_test, language_rows, network_rows,
    track_level, volume_rows,
};

/// Panel state; owned by `App`.
#[derive(Default)]
pub(super) struct TrayPanels {
    window: Option<TrayPanelWindow>,
    painter: Option<TrayPanelPainter>,
    open: Option<OpenPanel>,
    /// Bumped on every open: data posted by a worker for an older open is dropped.
    seq: u64,
    devices: Vec<OutputDevice>,
    /// Default output as Windows last listed it (`system_default_moved`).
    system_default: Option<String>,
    network: NetworkStatus,
    languages: Vec<InputLanguage>,
    rows: Vec<Row>,
    device_watch: Option<audio_devices::DeviceWatch>,
    wifi_watch: Option<wifi::WifiWatch>,
    /// Coalescing volume writer for slider drags (one worker, latest value wins).
    volume_tx: Option<Sender<f32>>,
    buf: Vec<u8>,
    /// Last app window that was in front: the foreground's way back on Esc when the window in
    /// front at open is hidden or gone.
    last_app: Option<WindowId>,
}

struct OpenPanel {
    kind: PanelKind,
    /// Card's horizontal center and bottom edge, screen px.
    center_x: i32,
    bottom: i32,
    work: PhysicalRect,
    scale: f32,
    /// Foreground window before the panel took it: gets it back (and the language switch).
    previous: isize,
    current_lang: isize,
    hover: Option<usize>,
    pressed: Option<usize>,
    /// Level shown while the slider is dragged, ahead of the system's echo.
    dragging: Option<f32>,
    /// Data arrived: the panel is on screen.
    ready: bool,
    bounds: PhysicalRect,
}

fn panel_kind(kind: SystemControlKind) -> Option<PanelKind> {
    match kind {
        SystemControlKind::Volume => Some(PanelKind::Volume),
        SystemControlKind::Network => Some(PanelKind::Network),
        SystemControlKind::Language => Some(PanelKind::Language),
        _ => None,
    }
}

fn open_uri(uri: &'static str) {
    background("tray-panel-open", move || {
        log_err("open settings page", launcher::shell_open(Path::new(uri)));
    });
}

impl TrayPanels {
    pub(super) fn is_open(&self) -> bool {
        self.open.is_some()
    }
}

impl App {
    /// The pill segment `item` was clicked (primary Dock or a copy).
    pub(super) fn toggle_tray_panel(&mut self, kind: SystemControlKind, item: usize) {
        let Some(kind) = panel_kind(kind) else { return };
        let previous = match &self.tray_panels.open {
            Some(o) if o.kind == kind => {
                self.close_tray_panel(true);
                return;
            }
            Some(o) => o.previous,
            None => foreground_window(),
        };
        let Some((center_x, bottom, work, scale)) = self.tray_anchor(item) else {
            warn!("tray panel anchor unavailable");
            return;
        };
        self.stop_tray_watchers();
        self.tray_panels.seq += 1;
        let seq = self.tray_panels.seq;
        // Keeps the window when switching panels: it stays in the foreground.
        self.tray_panels.open = Some(OpenPanel {
            kind,
            center_x,
            bottom,
            work,
            scale,
            previous,
            current_lang: 0,
            hover: None,
            pressed: None,
            dragging: None,
            ready: false,
            bounds: PhysicalRect::default(),
        });
        info!(?kind, "tray panel opening");
        match kind {
            PanelKind::Language => background("tray-languages", move || {
                let langs = input_lang::languages();
                let current = input_lang::current(previous);
                post(move |a| {
                    if a.tray_panels.seq == seq {
                        a.tray_panels.languages = langs;
                        if let Some(o) = &mut a.tray_panels.open {
                            o.current_lang = current;
                        }
                        a.show_tray_panel();
                    }
                });
            }),
            PanelKind::Volume => {
                self.load_devices(seq);
                background(
                    "tray-device-watch",
                    move || match audio_devices::watch_devices(move || {
                        post(move |a| {
                            if a.tray_panels.seq == seq {
                                a.load_devices(seq);
                            }
                        });
                    }) {
                        Ok(w) => post(move |a| {
                            if a.tray_panels.seq == seq {
                                a.tray_panels.device_watch = Some(w);
                            }
                        }),
                        Err(e) => warn!(error = %e, "output device watch unavailable"),
                    },
                );
            }
            PanelKind::Network => {
                let wifi_cap = self.caps.wifi.is_available();
                self.load_network(seq);
                if wifi_cap {
                    background("tray-wifi-watch", move || {
                        log_err("Wi-Fi scan", wifi::scan());
                        match wifi::watch(move || {
                            post(move |a| {
                                if a.tray_panels.seq == seq {
                                    a.load_network(seq);
                                }
                            });
                        }) {
                            Ok(w) => post(move |a| {
                                if a.tray_panels.seq == seq {
                                    a.tray_panels.wifi_watch = Some(w);
                                }
                            }),
                            Err(e) => warn!(error = %e, "Wi-Fi watch unavailable"),
                        }
                    });
                }
            }
        }
    }

    /// Re-reads the output list on a worker.
    fn load_devices(&mut self, seq: u64) {
        background(
            "tray-devices",
            move || match audio_devices::output_devices() {
                Ok(list) => post(move |a| a.devices_listed(seq, list)),
                Err(e) => {
                    warn!(error = %e, "output devices unreadable");
                    post(move |a| a.devices_listed(seq, Vec::new()));
                }
            },
        );
    }

    fn devices_listed(&mut self, seq: u64, list: Vec<OutputDevice>) {
        if self.tray_panels.seq != seq {
            return;
        }
        if system_default_moved(&mut self.tray_panels.system_default, &list) {
            self.rebind_volume_watch();
        }
        apply_device_change(&mut self.tray_panels.devices, DeviceChange::Listed(list));
        self.show_tray_panel();
    }

    /// The volume watch is bound to the default device it was made with: after a switch it
    /// follows the new default, and the level is read once (chip, HUD and slider).
    fn rebind_volume_watch(&mut self) {
        self.volume_watch = None;
        match audio::watch_volume(|level, muted| {
            post(move |a| a.on_platform(PlatformEvent::VolumeChanged { level, muted }));
        }) {
            Ok(w) => self.volume_watch = Some(w),
            Err(e) => warn!(error = %e, "volume notifications unavailable after a device switch"),
        }
        background("volume-read", || {
            match (WindowsPlatform.volume(), WindowsPlatform.is_muted()) {
                (Ok(level), Ok(muted)) => {
                    post(move |a| a.on_platform(PlatformEvent::VolumeChanged { level, muted }));
                }
                (Err(e), _) | (_, Err(e)) => warn!(error = %e, "volume read failed"),
            }
        });
    }

    /// Radios, Wi-Fi list and connectivity on a worker.
    fn load_network(&mut self, seq: u64) {
        let (wifi_cap, bt_cap) = (
            self.caps.wifi.is_available(),
            self.caps.bluetooth.is_available(),
        );
        background("tray-network", move || {
            let radio = |r, cap: bool| {
                if !cap {
                    return None;
                }
                bluetooth::radio_on(r).unwrap_or_else(|e| {
                    warn!(error = %e, radio = ?r, "radio state unreadable");
                    None
                })
            };
            let mut s = NetworkStatus {
                wifi_on: radio(RadioType::WiFi, wifi_cap),
                bluetooth_on: radio(RadioType::Bluetooth, bt_cap),
                ..NetworkStatus::default()
            };
            if wifi_cap && s.wifi_on.is_none() {
                // Adapter present but the radio API does not see it: still list networks.
                s.wifi_on = Some(true);
            }
            if s.wifi_on == Some(true) {
                match wifi::networks() {
                    Ok(wifi::WifiList::Networks(v)) => s.networks = merge_networks(v),
                    Ok(wifi::WifiList::Denied) => s.list_denied = true,
                    Ok(wifi::WifiList::NoAdapter) => s.wifi_on = None,
                    Err(e) => warn!(error = %e, "Wi-Fi list unreadable"),
                }
            }
            // shortcut: any connectivity without a Wi-Fi link counts as cable; a phone
            // tether or VPN-only link would read the same. Upgrade with GetAdaptersAddresses.
            s.wired = wifi::connected() && !s.networks.iter().any(|n| n.connected);
            post(move |a| {
                if a.tray_panels.seq == seq {
                    a.tray_panels.network = s;
                    a.show_tray_panel();
                }
            });
        });
    }

    /// Screen anchor of item `item`: the copy Dock under the pointer, else the primary.
    /// Returns (center x, card bottom, work area, scale).
    fn tray_anchor(&self, item: usize) -> Option<(i32, i32, PhysicalRect, f32)> {
        let primary = self.monitor.map(|m| m.id);
        if let Some((x, y)) = cursor_pos()
            && let Some(m) = self.multi.monitors().find(|m| {
                Some(m.id) != primary
                    && x >= m.bounds.x
                    && x < m.bounds.x + m.bounds.width as i32
                    && y >= m.bounds.y
                    && y < m.bounds.y + m.bounds.height as i32
            })
            && let Some(a) = self.multi.anchor(m.id, item)
        {
            // `anchor.top` is the copy's frame top; the capsule sits below the headroom.
            let gap = M.gap * a.scale;
            let bottom = a.top + (self.capsule_top_at(a.scale) - gap).round() as i32;
            return Some((a.x, bottom, a.work, a.scale));
        }
        let rest = self.magnifier.rest_layout();
        let s = self.scene.scale;
        let origin = self.frame_w as f32 / 2.0 - rest.total_width * s / 2.0;
        let cx = origin + (rest.item_x.get(item)? + rest.item_size.get(item)? / 2.0) * s;
        let work = self.monitor.map(|m| m.work_area)?;
        Some((
            self.bounds.x + cx.round() as i32,
            self.bounds.y + (self.capsule_top_px() - M.gap * s).round() as i32,
            work,
            s,
        ))
    }

    /// `capsule_top_px` for a Dock drawn at `scale` (a copy on another monitor).
    fn capsule_top_at(&self, scale: f32) -> f32 {
        let t = self.scene.tokens.scaled(scale);
        let m = &t.metrics;
        let frame_h = (t.headroom() + m.dock_height + m.shadow_extent + m.shadow_offset_y).ceil();
        frame_h - m.shadow_extent - m.shadow_offset_y - m.dock_height
    }

    /// Data arrived (or changed): build rows, paint and present.
    fn show_tray_panel(&mut self) {
        let Some(o) = self.tray_panels.open.as_mut() else {
            return;
        };
        o.ready = true;
        self.render_tray_panel();
    }

    fn tray_rows(&self) -> Vec<Row> {
        let Some(o) = &self.tray_panels.open else {
            return Vec::new();
        };
        match o.kind {
            PanelKind::Volume => {
                let level = self
                    .state
                    .audio()
                    .map(|a| (o.dragging.unwrap_or(a.level), a.muted));
                volume_rows(level, &self.tray_panels.devices)
            }
            PanelKind::Network => network_rows(&self.tray_panels.network),
            PanelKind::Language => language_rows(&self.tray_panels.languages, o.current_lang),
        }
    }

    fn render_tray_panel(&mut self) {
        if !self.tray_panels.open.as_ref().is_some_and(|o| o.ready) {
            return;
        }
        self.tray_panels.rows = self.tray_rows();
        if self.tray_panels.window.is_none() {
            match TrayPanelWindow::create(|input| with_app(move |a| a.tray_panel_input(input))) {
                Ok(w) => self.tray_panels.window = Some(w),
                Err(e) => {
                    warn!(error = %e, "tray panel window unavailable");
                    self.tray_panels.open = None;
                    return;
                }
            }
        }
        if self.tray_panels.painter.is_none() {
            match super::load_fonts()
                .map_err(|e| e.to_string())
                .and_then(|f| TrayPanelPainter::new(f).map_err(|e| e.to_string()))
            {
                Ok(p) => self.tray_panels.painter = Some(p),
                Err(e) => {
                    warn!(error = %e, "tray panel painter unavailable");
                    self.tray_panels.open = None;
                    return;
                }
            }
        }
        let palette = PanelPalette::new(self.scene.tokens.dark, self.scene.tokens.palette.accent);
        let (Some(o), Some(painter), Some(window)) = (
            self.tray_panels.open.as_mut(),
            self.tray_panels.painter.as_mut(),
            self.tray_panels.window.as_mut(),
        ) else {
            return;
        };
        let scene = PanelScene {
            rows: &self.tray_panels.rows,
            hover: o.hover,
            pressed: o.pressed,
            palette,
            scale: o.scale,
        };
        let (w, h) = painter.paint_into(&scene, &mut self.tray_panels.buf);
        let Some(frame) = BgraFrame::new(w, h, std::mem::take(&mut self.tray_panels.buf)) else {
            return;
        };
        let work = ScreenRect {
            x: o.work.x,
            y: o.work.y,
            width: o.work.width as i32,
            height: o.work.height as i32,
        };
        let (x, y) = place_panel(
            o.center_x,
            o.bottom + bottom_margin_px(o.scale),
            w as i32,
            h as i32,
            work,
        );
        o.bounds = PhysicalRect {
            x,
            y,
            width: w,
            height: h,
        };
        if let Err(e) = window.present(&frame, o.bounds) {
            warn!(error = %e, "tray panel not presented");
        }
        self.tray_panels.buf = frame.into_pixels();
    }

    fn stop_tray_watchers(&mut self) {
        // Joins the watcher threads; both return as soon as they unregister.
        self.tray_panels.device_watch = None;
        self.tray_panels.wifi_watch = None;
    }

    /// Closes the open panel. `restore` gives the foreground back to the window that had it
    /// (Esc, second click on the segment); not when the user already moved elsewhere.
    pub(super) fn close_tray_panel(&mut self, restore: bool) {
        let Some(o) = self.tray_panels.open.take() else {
            return;
        };
        self.tray_panels.seq += 1;
        self.stop_tray_watchers();
        debug!(kind = ?o.kind, restore, "tray panel closed");
        let fallback = self.last_open_app();
        if let Some(w) = &mut self.tray_panels.window {
            // Before hiding: only the foreground owner may hand the foreground on.
            // After the "^" flyout the hidden taskbar or Quick Settings held the foreground at
            // open: those cannot take it back, the last app window can.
            if restore
                && w.is_foreground()
                && !restore_foreground(o.previous)
                && let Some(app) = fallback
            {
                restore_foreground(app);
            }
            w.hide();
        }
    }

    /// Dock dispatcher hook (`on_input`): a press on the Dock outside the pill segments
    /// closes the panel; the segments themselves toggle through `activate`.
    pub(super) fn tray_panel_dock_input(&mut self, input: &SurfaceInput) {
        let SurfaceInput::Press { x, y, .. } = *input else {
            return;
        };
        if self.tray_panels.open.is_none() {
            return;
        }
        let item = match self.item_at(x, y) {
            Some(HitTarget::Item(i)) => Some(i),
            _ => None,
        };
        self.tray_panel_press(item);
    }

    /// A press on any Dock (primary, or a copy via `mirror_input`) at item `item`.
    pub(super) fn tray_panel_press(&mut self, item: Option<usize>) {
        let Some(o) = &self.tray_panels.open else {
            return;
        };
        let pressed = item.and_then(|i| match self.scene.items.get(i) {
            Some(DockItem::SystemControl(k)) => panel_kind(*k),
            _ => None,
        });
        if press_closes(o.kind, pressed) {
            self.close_tray_panel(false);
        }
    }

    /// Context menu "Dispositivos de saída": the volume panel at the volume segment.
    pub(super) fn open_volume_panel(&mut self) {
        if self
            .tray_panels
            .open
            .as_ref()
            .is_some_and(|o| o.kind == PanelKind::Volume)
        {
            return;
        }
        let volume = DockItem::SystemControl(SystemControlKind::Volume);
        match self.scene.items.iter().position(|it| *it == volume) {
            Some(i) => self.toggle_tray_panel(SystemControlKind::Volume, i),
            None => self.command(Command::OpenSystemSurface(SystemSurface::SoundOutput)),
        }
    }

    /// Platform dispatcher hook (`on_platform`): live volume, and closing on display changes.
    /// The last app window that was in front, if it is still open and not minimized.
    fn last_open_app(&self) -> Option<isize> {
        let id = self.tray_panels.last_app?;
        self.state
            .windows()
            .iter()
            .any(|w| w.id == id && !w.is_minimized)
            .then_some(id.0 as usize as isize)
    }

    pub(super) fn tray_panel_on_platform(&mut self, event: &PlatformEvent) {
        if let PlatformEvent::ForegroundChanged(Some(id)) = event {
            self.tray_panels.last_app = Some(*id);
        }
        match event {
            PlatformEvent::VolumeChanged { .. }
                if self
                    .tray_panels
                    .open
                    .as_ref()
                    .is_some_and(|o| o.kind == PanelKind::Volume) =>
            {
                self.render_tray_panel()
            }
            PlatformEvent::MonitorsChanged | PlatformEvent::DpiChanged { .. } => {
                self.close_tray_panel(false)
            }
            // Click outside / app switch even when the panel never got the foreground.
            PlatformEvent::ForegroundChanged(_) if self.tray_panels.open.is_some() => {
                let panel_fg = self
                    .tray_panels
                    .window
                    .as_ref()
                    .is_some_and(|w| w.is_foreground());
                if foreground_closes(panel_fg) {
                    self.close_tray_panel(false);
                }
            }
            _ => {}
        }
    }

    fn tray_hit(&self, x: i32, y: i32) -> Option<(usize, PanelAction)> {
        let o = self.tray_panels.open.as_ref()?;
        hit_test(&self.tray_panels.rows, o.scale, x as f32, y as f32)
    }

    fn tray_panel_input(&mut self, input: PanelInput) {
        if self.tray_panels.open.is_none() {
            return;
        }
        match input {
            PanelInput::Move { x, y } => {
                let hit = self.tray_hit(x, y).map(|h| h.0);
                let Some(o) = self.tray_panels.open.as_mut() else {
                    return;
                };
                if o.dragging.is_some() {
                    let level = track_level(o.scale, x as f32);
                    o.dragging = Some(level);
                    self.send_volume(level);
                } else if o.hover == hit {
                    return;
                } else {
                    o.hover = hit;
                }
                self.render_tray_panel();
            }
            PanelInput::Leave => {
                if let Some(o) = self.tray_panels.open.as_mut()
                    && o.dragging.is_none()
                {
                    o.hover = None;
                    o.pressed = None;
                    self.render_tray_panel();
                }
            }
            PanelInput::Press { x, y } => {
                let hit = self.tray_hit(x, y);
                let Some(o) = self.tray_panels.open.as_mut() else {
                    return;
                };
                o.pressed = hit.map(|h| h.0);
                if let Some((_, PanelAction::Volume)) = hit {
                    let level = track_level(o.scale, x as f32);
                    o.dragging = Some(level);
                    self.send_volume(level);
                }
                self.render_tray_panel();
            }
            PanelInput::Release { x, y } => {
                let hit = self.tray_hit(x, y);
                let Some(o) = self.tray_panels.open.as_mut() else {
                    return;
                };
                let pressed = o.pressed.take();
                if o.dragging.take().is_some() {
                    self.render_tray_panel();
                    return;
                }
                self.render_tray_panel();
                if let Some((i, action)) = hit
                    && pressed == Some(i)
                {
                    self.tray_action(action);
                }
            }
            PanelInput::CaptureLost => {
                if let Some(o) = self.tray_panels.open.as_mut()
                    && (o.dragging.is_some() || o.pressed.is_some())
                {
                    o.dragging = None;
                    o.pressed = None;
                    self.render_tray_panel();
                }
            }
            PanelInput::Key(key) => self.tray_key(key),
            PanelInput::Deactivated => {
                // A stale deactivation (the panel was re-shown since) is ignored.
                if !self
                    .tray_panels
                    .window
                    .as_ref()
                    .is_some_and(|w| w.is_foreground())
                {
                    self.close_tray_panel(false);
                }
            }
        }
    }

    fn tray_key(&mut self, key: PanelKey) {
        let Some(hover) = self.tray_panels.open.as_ref().map(|o| o.hover) else {
            return;
        };
        let rows = &self.tray_panels.rows;
        let actionable: Vec<usize> = (0..rows.len())
            .filter(|&i| rows[i].action.is_some())
            .collect();
        let hovered = hover.and_then(|i| rows.get(i));
        let on_volume = hovered.is_some_and(|r| matches!(r.kind, RowKind::Volume { .. }));
        let hovered_action = hovered.and_then(|r| match r.kind {
            RowKind::Volume { .. } => Some(PanelAction::Mute),
            _ => r.action,
        });
        match key {
            PanelKey::Escape => self.close_tray_panel(true),
            PanelKey::Up | PanelKey::Down => {
                let n = actionable.len();
                let pos = hover.and_then(|h| actionable.iter().position(|&i| i == h));
                let next = match (key, pos) {
                    _ if n == 0 => None,
                    (PanelKey::Down, None) => actionable.first(),
                    (PanelKey::Up, None) => actionable.last(),
                    (PanelKey::Down, Some(p)) => actionable.get((p + 1) % n),
                    (_, Some(p)) => actionable.get((p + n - 1) % n),
                    (_, None) => None,
                }
                .copied();
                if let Some(o) = self.tray_panels.open.as_mut() {
                    o.hover = next;
                }
                self.render_tray_panel();
            }
            PanelKey::Left | PanelKey::Right if on_volume => {
                let step = if key == PanelKey::Right { 0.02 } else { -0.02 };
                if let Some(a) = self.state.audio() {
                    self.command(Command::SetVolume((a.level + step).clamp(0.0, 1.0)));
                }
            }
            PanelKey::Left | PanelKey::Right => {}
            PanelKey::Activate => {
                if let Some(a) = hovered_action {
                    self.tray_action(a);
                }
            }
        }
    }

    fn send_volume(&mut self, level: f32) {
        let tx = self.tray_panels.volume_tx.get_or_insert_with(|| {
            let (tx, rx) = mpsc::channel::<f32>();
            background("tray-volume", move || {
                // Ends when `TrayPanels` (the sender) is dropped.
                while let Ok(mut v) = rx.recv() {
                    while let Ok(newer) = rx.try_recv() {
                        v = newer;
                    }
                    log_err("set volume", WindowsPlatform.set_volume(v));
                }
            });
            tx
        });
        if tx.send(level).is_err() {
            self.tray_panels.volume_tx = None;
        }
    }

    fn tray_action(&mut self, action: PanelAction) {
        match action {
            PanelAction::Mute => self.command(Command::ToggleMute),
            PanelAction::Volume => {}
            PanelAction::Device(i) => self.pick_device(i),
            PanelAction::WifiRadio => {
                let on = self.tray_panels.network.wifi_on == Some(true);
                self.switch_radio(RadioType::WiFi, !on, "ms-settings:network-wifi");
            }
            PanelAction::Bluetooth => {
                let on = self.tray_panels.network.bluetooth_on == Some(true);
                self.switch_radio(RadioType::Bluetooth, !on, URI_BLUETOOTH);
            }
            PanelAction::Network(i) => {
                let Some(n) = self.tray_panels.network.networks.get(i) else {
                    return;
                };
                match wifi_click(n) {
                    WifiClick::None => {}
                    WifiClick::OpenPicker => {
                        self.close_tray_panel(false);
                        open_uri(URI_WIFI_PICKER);
                    }
                    WifiClick::Connect(profile) => background("tray-wifi-connect", move || {
                        try_or_fallback(
                            || wifi::connect(&profile),
                            |e| {
                                warn!(error = %e, "Wi-Fi connect failed; opening the picker");
                                open_uri(URI_WIFI_PICKER);
                            },
                        );
                    }),
                }
            }
            PanelAction::Language(i) => {
                let Some(hkl) = self.tray_panels.languages.get(i).map(|l| l.hkl) else {
                    return;
                };
                let previous = self.tray_panels.open.as_ref().map_or(0, |o| o.previous);
                self.close_tray_panel(true);
                log_err("switch input language", input_lang::switch(previous, hkl));
            }
            PanelAction::Open(uri) => {
                self.close_tray_panel(false);
                open_uri(uri);
            }
        }
    }

    /// Makes device `i` the default output (ADR-021 exception); any failure opens Sound
    /// settings instead, so the click is never lost.
    fn pick_device(&mut self, i: usize) {
        let Some(d) = self.tray_panels.devices.get(i) else {
            return;
        };
        if d.is_default {
            return;
        }
        if !self.caps.output_device_switch.is_available() {
            self.close_tray_panel(false);
            open_uri(URI_SOUND);
            return;
        }
        let id = d.id.clone();
        apply_device_change(
            &mut self.tray_panels.devices,
            DeviceChange::DefaultChanged(id.clone()),
        );
        self.render_tray_panel();
        let seq = self.tray_panels.seq;
        background("tray-output-switch", move || {
            let ok = try_or_fallback(
                || audio_devices::set_default_output(&id),
                |e| {
                    warn!(error = %e, "output switch failed; opening Sound settings");
                    open_uri(URI_SOUND);
                },
            );
            info!(ok, "output device switch");
            post(move |a| {
                // Even if the panel closed meanwhile, the volume follows the new device.
                if ok {
                    a.tray_panels.system_default = Some(id);
                    a.rebind_volume_watch();
                }
                // Windows' own view wins: re-read (the watcher also reports a success).
                if a.tray_panels.seq == seq {
                    a.load_devices(seq);
                }
            });
        });
    }

    fn switch_radio(&mut self, radio: RadioType, on: bool, fallback: &'static str) {
        let seq = self.tray_panels.seq;
        background("tray-radio", move || {
            try_or_fallback(
                || bluetooth::set_radio(radio, on),
                |e| {
                    warn!(error = %e, ?radio, "radio switch failed; opening settings");
                    open_uri(fallback);
                },
            );
            post(move |a| {
                if a.tray_panels.seq == seq {
                    a.load_network(seq);
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_three_segments_have_panels() {
        assert_eq!(
            panel_kind(SystemControlKind::Volume),
            Some(PanelKind::Volume)
        );
        assert_eq!(
            panel_kind(SystemControlKind::Network),
            Some(PanelKind::Network)
        );
        assert_eq!(
            panel_kind(SystemControlKind::Language),
            Some(PanelKind::Language)
        );
        assert_eq!(panel_kind(SystemControlKind::TrayOverflow), None);
    }
}
