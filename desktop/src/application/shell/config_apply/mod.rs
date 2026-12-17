//! Applying a config live (Control Center, tray) and the debounced save.

use super::system::tray_chevron;
use super::{App, SAVE_DELAY, with_app};
use crate::application::view;
use crate::config::{self, Config};
use crate::platform::windows::WindowsPlatform;
use crate::platform::{Autostart, DockSurface};
use crate::presentation::dock_painter::item_specs;
use slint::TimerMode;
use tracing::{debug, error, warn};

impl App {
    /// Re-derives tokens, magnifier and icon parameters from the config.
    pub(super) fn apply_visuals(&mut self, force_icons: bool) {
        let mut tokens = view::tokens_for(&self.config, self.system_light);
        super::keyboard::a11y_tokens(&mut tokens);
        let icon_size = tokens.metrics.icon_size;
        let gap = tokens.metrics.icon_spacing;
        self.magnifier
            .set_params(view::magnify_params(&self.config, icon_size));
        self.magnifier.set_policy(view::motion_policy(
            &self.config,
            self.system_reduced_motion,
        ));
        self.magnifier
            .set_items(&item_specs(&self.scene.items, &tokens), gap);
        self.scene.tokens = tokens;
        self.scene.show_running_indicator = self.config.indicators.show_running;
        self.scene.running_indicator_line =
            self.config.indicators.style == config::IndicatorStyle::Line;
        if force_icons {
            self.icons_requested.clear();
            self.request_icons();
        }
        self.kick();
    }

    /// Applies a full config live (Control Center, tray) and persists it, debounced.
    pub(super) fn apply_config(&mut self, mut next: Config) {
        next.sanitize();
        // Pins are owned by the Dock; a Control Center copy may be stale.
        next.pinned = self.config.pinned.clone();
        if next == self.config {
            return;
        }
        let prev = std::mem::replace(&mut self.config, next);
        let c = &self.config;

        if c.behavior.autostart != prev.behavior.autostart
            && let Err(e) = WindowsPlatform.set_enabled(c.behavior.autostart)
        {
            warn!(error = %e, "autostart not changed");
            self.config.behavior.autostart = prev.behavior.autostart;
        }
        let c = &self.config;
        let icons_changed = c.icons != prev.icons
            || view::tile_theme(c.appearance.theme, self.system_light)
                != view::tile_theme(prev.appearance.theme, self.system_light)
            || c.layout.icon_size != prev.layout.icon_size
            || c.magnification != prev.magnification;
        if c.behavior.show_dock != prev.behavior.show_dock
            && let Err(e) = self.window.set_visible(c.behavior.show_dock)
        {
            warn!(error = %e, "Dock visibility not applied");
        }
        let si = &self.config.system_items;
        let items_changed = self.state.set_system_items(
            si.start,
            si.search,
            si.task_view,
            si.trash,
            tray_chevron(&self.config),
        );
        let w = &self.config.windows;
        let items_changed =
            self.state.set_unpinned(w.show_unpinned, w.pinned_separator) || items_changed;
        let items_changed = self
            .state
            .set_settings_button(self.config.system_items.settings)
            || items_changed;
        if !w.previews_enabled {
            crate::application::preview::dismiss();
        }
        if self
            .state
            .set_show_desktop(self.config.behavior.show_desktop_button)
            || items_changed
        {
            self.refresh_items();
        }
        self.apply_visuals(icons_changed);
        self.sync_minimized_section();
        self.push_tray();
        self.schedule_save();
        self.sync_island();
        if self.config.monitors != prev.monitors
            || self.config.behavior.hide_native_taskbar != prev.behavior.hide_native_taskbar
        {
            self.refresh_monitor();
        }
        self.sync_primary_bar();
        if self.config.accessibility != prev.accessibility {
            self.sync_dock_hotkey();
        }
    }

    pub(super) fn schedule_save(&mut self) {
        self.config_dirty = true;
        self.save_timer
            .start(TimerMode::SingleShot, SAVE_DELAY, || {
                with_app(App::save_now)
            });
    }

    pub(super) fn save_now(&mut self) {
        if !self.config_dirty {
            return;
        }
        self.config_dirty = false;
        self.save_timer.stop();
        if let Some(dir) = &self.config_dir {
            match config::save(dir, &self.config) {
                Ok(()) => debug!("config saved"),
                Err(e) => error!(error = %e, "config not saved"),
            }
        }
    }
}
