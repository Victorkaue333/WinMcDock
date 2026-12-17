//! System items: Start/Search/Task View keys, tray, clock and the volume HUD (RF-011).

use super::{ANIM_HUD, App, log_err, with_app};
use crate::animation::clock::Animation;
use crate::application::view;
use crate::config::{Config, Theme};
use crate::core::{DockItem, SystemControlKind, SystemSurface};
use crate::platform::windows::events::{self, PlatformCommand};
use crate::platform::windows::launcher;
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

/// The hidden-icons chevron opens the flyout of the native taskbar (Win+B, Enter) in every
/// mode; `shell_keys` briefly reveals a hidden taskbar for it.
pub(super) fn tray_chevron(cfg: &Config) -> bool {
    cfg.system_items.tray_overflow
}

impl App {
    /// The hidden-icons flyout, moved above our chevron (not the native taskbar's spot).
    pub(super) fn open_tray_overflow(&self) {
        let anchor = self.chevron_anchor();
        super::background("tray-overflow", move || {
            info!(?anchor, "tray overflow requested");
            log_err(
                "open tray overflow",
                shell_keys::open_flyout_at(ShellSurface::TrayOverflow, anchor).map(|_| ()),
            );
        });
    }

    /// Screen point above the chevron: its center x and the Dock's top minus the tooltip gap.
    fn chevron_anchor(&self) -> Option<shell_keys::FlyoutAnchor> {
        let i = self
            .scene
            .items
            .iter()
            .position(|it| *it == DockItem::SystemControl(SystemControlKind::TrayOverflow))?;
        let rest = self.magnifier.rest_layout();
        let s = self.scene.scale;
        let center = rest.item_x.get(i)? + rest.item_size.get(i)? / 2.0;
        let gap = self.scene.tokens.metrics.tooltip_gap * s;
        Some(shell_keys::FlyoutAnchor {
            center_x: screen_x(self.bounds.x, self.frame_w, rest.total_width, center, s),
            bottom: self.bounds.y + (self.capsule_top_px() - gap).round() as i32,
        })
    }
}

/// Screen x of a rest-layout point (`center` DIP from the row's left edge): the row is
/// centred in the Dock frame (`frame_w` px, left edge `frame_x`), as the previews place it.
fn screen_x(frame_x: i32, frame_w: u32, row_w: f32, center: f32, scale: f32) -> i32 {
    frame_x + (frame_w as f32 / 2.0 + (center - row_w / 2.0) * scale).round() as i32
}

/// The pill's right-click shortcuts open Settings pages. The Windows flyouts
/// (`shell_keys::ShellSurface::{SoundOutput, QuickSettings, InputSwitcher}`) stay unused:
/// they anchor to the native taskbar's spot, not the Dock.
pub(super) fn open_system_surface(surface: SystemSurface) {
    info!(?surface, "system surface requested");
    // ShellExecute can stall on a cold Settings start; keep it off the UI thread.
    super::background("system-surface", move || {
        let uri = std::path::Path::new(surface.settings_uri());
        log_err("open settings page", launcher::shell_open(uri));
    });
}

/// Start, Search, Task View by their shortcut; `SendInput` does not block.
pub(super) fn open_shell(surface: ShellSurface) {
    info!(?surface, "shell surface requested");
    log_err("open shell surface", shell_keys::open(surface));
}

#[cfg(test)]
mod tests {
    use super::screen_x;

    #[test]
    fn chevron_anchor_is_in_screen_coordinates() {
        // Dock frame at x=190, 1540 px wide, 1.0x; row 1000 DIP, chevron centre 900 DIP.
        assert_eq!(screen_x(190, 1540, 1000.0, 900.0, 1.0), 190 + 770 + 400);
        // Same row at 1.5x on a monitor left of the primary.
        assert_eq!(screen_x(-1920, 1800, 1000.0, 900.0, 1.5), -1920 + 900 + 600);
        // The row's centre is the frame's centre.
        assert_eq!(screen_x(0, 1000, 600.0, 300.0, 1.25), 500);
    }
}
