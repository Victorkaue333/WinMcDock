//! Monitor glue: which monitor the Dock uses, its DPI, and input from the Dock copies.

use super::{App, with_app};
use crate::application::view;
use crate::config;
use crate::core::Command;
use crate::platform::windows::WindowsPlatform;
use crate::platform::windows::display;
use crate::platform::{DisplayProvider, SurfaceInput};
use tracing::{info, warn};

pub(super) mod autohide;

impl App {
    pub(super) fn refresh_monitor(&mut self) {
        match WindowsPlatform.monitors() {
            Ok(list) => {
                let primary_only = self.config.behavior.hide_native_taskbar;
                self.monitor = crate::application::monitors::pick(
                    &list,
                    self.config.monitors.target,
                    primary_only,
                );
                if let Some(cc) = &self.cc {
                    cc.set_monitors(crate::application::monitors::rows(&list));
                }
                let all = self.config.monitors.target == config::MonitorTarget::All;
                let main = self.monitor.map(|m| m.id);
                self.multi.sync(&list, main, all, |id| {
                    Box::new(move |input| with_app(move |a| a.mirror_input(id, input)))
                });
            }
            Err(e) => warn!(error = %e, "monitor list unavailable"),
        }
        if let Some(m) = self.monitor {
            self.scene.max_width_px = m.work_area.width as f32;
            self.set_dpi(m.dpi);
        }
        self.sync_primary_bar();
        self.sync_full_screen();
        self.kick();
    }

    /// A new window in front may be (or leave) a full-screen app.
    pub(super) fn full_screen_on(&mut self, event: &crate::core::PlatformEvent) {
        if matches!(event, crate::core::PlatformEvent::ForegroundChanged(_)) {
            self.sync_full_screen();
        }
    }

    /// Hides the Dock (and each copy) on a monitor a full-screen app owns, like the taskbar;
    /// back when it leaves. Runs on foreground changes, `ABN_FULLSCREENAPP` and monitor
    /// changes: no timer.
    pub(super) fn sync_full_screen(&mut self) {
        let list = match WindowsPlatform.monitors() {
            Ok(list) => list,
            Err(e) => {
                warn!(error = %e, "monitor list unavailable");
                return;
            }
        };
        let next = crate::application::monitors::full_screen_step(
            &self.multi.full_screen,
            &list,
            display::foreground_probe(),
            display::probe_window,
        );
        if next != self.multi.full_screen {
            info!(monitors = ?next.iter().map(|e| e.0.0).collect::<Vec<_>>(), "full-screen monitors");
            self.multi.full_screen = next;
        }
        // Applied every time: a new copy or a moved main Dock starts unsuppressed.
        let main = self.monitor.map(|m| m.id);
        let on = main.is_some_and(|id| self.multi.full_screen.iter().any(|e| e.0 == id));
        self.window.set_fullscreen_suppressed(on);
        self.multi.suppress_full_screen();
        // The island sits on the primary monitor.
        let primary = list.iter().find(|m| m.is_primary).map(|m| m.id);
        let island_hidden =
            primary.is_some_and(|id| self.multi.full_screen.iter().any(|e| e.0 == id));
        crate::application::island::set_full_screen(island_hidden);
    }

    pub(super) fn set_dpi(&mut self, dpi: u32) {
        let dpi = dpi.max(48);
        if dpi != self.dpi || self.scene.scale != dpi as f32 / 96.0 {
            self.dpi = dpi;
            self.scene.scale = dpi as f32 / 96.0;
            self.icons_requested.clear();
            self.request_icons();
        }
        self.kick();
    }

    /// Input from a Dock copy on another monitor ("Todos os monitores").
    pub(super) fn mirror_input(&mut self, id: crate::platform::MonitorId, input: SurfaceInput) {
        if self.autohide_mirror_input(id, &input) {
            return;
        }
        let audio = self.state.audio();
        if let SurfaceInput::Press { x, y, .. } = input {
            crate::application::preview::dismiss();
            self.tray_panel_press(self.multi.item_at(id, x, y));
        }
        match self.multi.on_input(id, input, audio) {
            Some(crate::application::multi_dock::MirrorAction::Activate(i)) => self.activate(i),
            // `show_menu` places the menu relative to the primary Dock.
            Some(crate::application::multi_dock::MirrorAction::Menu(hit, x, y)) => {
                self.show_menu(hit, x - self.bounds.x, y - self.bounds.y)
            }
            Some(crate::application::multi_dock::MirrorAction::Volume(delta)) => {
                if let Some(a) = audio {
                    self.command(Command::SetVolume(view::wheel_volume(a.level, delta)));
                }
            }
            Some(crate::application::multi_dock::MirrorAction::Hover(hover)) => {
                self.preview_hover_mirror(id, hover)
            }
            None => {}
        }
        self.kick();
    }
}
