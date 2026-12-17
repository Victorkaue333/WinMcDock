//! System items: Start/Search/Task View keys, tray, clock and the volume HUD (RF-011).

use super::{ANIM_HUD, App, log_err, with_app};
use crate::animation::clock::Animation;
use crate::application::view;
use crate::config::{Config, Theme};
use crate::core::{DockItem, SystemControlKind};
use crate::platform::windows::events::{self, PlatformCommand};
use crate::platform::windows::shell_keys::{self, ShellSurface};
use crate::platform::windows::tray::{TrayAction, TrayMenuState};
use crate::presentation::dock_painter::{ClockText, VolumeHud};
use slint::TimerMode;
use std::time::{Duration, Instant};
use tracing::info;

impl App {
    pub(super) fn update_clock(&mut self) {
        let c = events::local_clock();
        let text = ClockText {
            time: c.time,
            date: c.date,
        };
        if text != self.scene.clock {
            self.scene.clock = text;
            self.kick();
        }
        // Wake just after the minute boundary; no polling in between (RNF-017).
        self.clock_timer.start(
            TimerMode::SingleShot,
            c.until_next_minute + Duration::from_millis(20),
            || with_app(App::update_clock),
        );
    }

    pub(super) fn show_hud(&mut self) {
        let now = Instant::now();
        match &mut self.hud {
            Some(h) if h.hiding_at.is_none() => {}
            // Fading out (or gone): come back fully visible without a second fade-in.
            Some(h) => {
                h.hiding_at = None;
                h.shown_at = now.checked_sub(view::HUD_FADE).unwrap_or(now);
            }
            None => {
                self.hud = Some(Hud {
                    shown_at: now,
                    hiding_at: None,
                })
            }
        }
        self.hud_timer
            .start(TimerMode::SingleShot, view::HUD_VISIBLE, || {
                with_app(App::hide_hud)
            });
        let end = now.duration_since(self.epoch) + view::HUD_FADE;
        self.anim.set(ANIM_HUD, Animation::Until(end));
        self.kick();
    }

    pub(super) fn hide_hud(&mut self) {
        let now = Instant::now();
        if let Some(h) = &mut self.hud {
            h.hiding_at = Some(now);
        }
        let end = now.duration_since(self.epoch) + view::HUD_FADE;
        self.anim.set(ANIM_HUD, Animation::Until(end));
        self.kick();
    }

    /// Scene HUD for `now`; drops the state once it has faded out.
    pub(super) fn update_hud(&mut self, now: Instant) {
        let reduced = self.reduced_motion();
        let opacity = self.hud.as_ref().and_then(|h| {
            view::hud_opacity(
                now.duration_since(h.shown_at),
                h.hiding_at.map(|t| now.duration_since(t)),
                reduced,
            )
        });
        let anchor = self
            .scene
            .items
            .iter()
            .position(|it| *it == DockItem::SystemControl(SystemControlKind::Volume));
        self.scene.hud = match (opacity, anchor, self.state.audio()) {
            (Some(opacity), Some(anchor), Some(a)) => Some(VolumeHud {
                anchor,
                level: a.level,
                muted: a.muted,
                opacity,
            }),
            _ => {
                self.hud = None;
                None
            }
        };
    }

    pub(super) fn on_tray(&mut self, action: TrayAction) {
        match action {
            TrayAction::Command(c) => self.command(c),
            TrayAction::ToggleTheme => {
                let mut next = self.config.clone();
                next.appearance.theme = match next.appearance.theme {
                    Theme::Light => Theme::Dark,
                    Theme::Dark | Theme::System => Theme::Light,
                };
                self.apply_config(next);
                self.sync_cc();
            }
            TrayAction::SetAutostart(on) => {
                let mut next = self.config.clone();
                next.behavior.autostart = on;
                self.apply_config(next);
                self.sync_cc();
            }
            TrayAction::ShowAbout => self.open_cc(Some("about".into())),
            TrayAction::ContextMenuPick(pick) => self.menu_picked(pick),
        }
    }

    pub(super) fn push_tray(&self) {
        let Some(p) = &self.platform else { return };
        let state = TrayMenuState {
            dock_visible: self.config.behavior.show_dock,
            autostart: self.config.behavior.autostart,
        };
        log_err("tray", p.post_command(PlatformCommand::SetTray(state)));
    }
}

/// Volume HUD lifetime (RF-011); opacity comes from `view::hud_opacity`.
pub(super) struct Hud {
    shown_at: Instant,
    hiding_at: Option<Instant>,
}

/// The hidden-icons chevron opens the flyout of the native taskbar (Win+B, Enter); with the
/// taskbar hidden ("barra principal") that flyout does not open, so the chevron is not shown.
pub(super) fn tray_chevron(cfg: &Config) -> bool {
    cfg.system_items.tray_overflow && !cfg.behavior.hide_native_taskbar
}

/// Start, Search, Task View by their shortcut; `SendInput` does not block.
pub(super) fn open_shell(surface: ShellSurface) {
    info!(?surface, "shell surface requested");
    log_err("open shell surface", shell_keys::open(surface));
}
