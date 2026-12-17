//! Monitor glue: which monitor the Dock uses, its DPI, and input from the Dock copies.

use super::{App, with_app};
use crate::application::view;
use crate::config;
use crate::core::Command;
use crate::platform::windows::WindowsPlatform;
use crate::platform::{DisplayProvider, SurfaceInput};
use tracing::warn;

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
        self.kick();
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
        let audio = self.state.audio();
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
            None => {}
        }
        self.kick();
    }
}
