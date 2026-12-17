//! "Barra principal" glue (RF-016, ADR-020).

use super::{App, with_app};

impl App {
    /// "Barra principal" (RF-016, ADR-020), applied live; the strip fits the resting Dock.
    pub(super) fn sync_primary_bar(&mut self) {
        let t = self.scene.tokens.scaled(self.scene.scale);
        let strip =
            t.metrics.dock_height + 2.0 * self.config.layout.bottom_margin * self.scene.scale;
        // Each Dock copy reserves the same strip in its own monitor's pixels.
        let strip_dip = strip / self.scene.scale.max(0.1);
        // Auto-hide (RF-013) reserves nothing, on any monitor; the taskbar stays hidden.
        let auto_hide = self.config.behavior.auto_hide;
        let extras = self
            .multi
            .monitors()
            .filter(|_| !auto_hide)
            .map(|m| (m.bounds, (strip_dip * m.scale()).ceil() as u32))
            .collect();
        crate::application::primary_bar::apply(
            self.config.behavior.hide_native_taskbar && !self.quitting,
            self.config_dir.as_deref(),
            crate::application::primary_bar::reserved_height(auto_hide, strip.ceil() as u32),
            extras,
            // Anchors moved, or `ABN_FULLSCREENAPP` on one of the strips.
            || {
                with_app(|a| {
                    a.sync_full_screen();
                    a.kick();
                })
            },
        );
        // Every config change lands here: auto-hide on/off and its delays.
        self.autohide_update();
    }
}
