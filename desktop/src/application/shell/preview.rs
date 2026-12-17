//! Window previews glue (RF-019): what the hovered app hands to `application::preview`.

use super::{App, with_app};
use crate::core::DockItem;
use std::time::Duration;

impl App {
    /// The hovered app with its windows and screen anchor, for the window previews (RF-019).
    pub(super) fn preview_target(
        &self,
        hover: Option<usize>,
    ) -> Option<crate::application::preview::Target> {
        let i = hover.filter(|_| self.config.windows.previews_enabled)?;
        let DockItem::App(a) = self.scene.items.get(i)? else {
            return None;
        };
        let rest_total = self.magnifier.rest_layout().total_width;
        let dx = (self.rest_center(i) - rest_total / 2.0) * self.scene.scale;
        Some(crate::application::preview::Target {
            app_id: a.app_id.clone(),
            windows: self.state.windows_of(&a.app_id).cloned().collect(),
            icon: self.scene.icons.get(&a.app_id).cloned(),
            anchor_x: self.bounds.x + (self.frame_w as f32 / 2.0 + dx).round() as i32,
            anchor_top: self.bounds.y,
            work: self.monitor.map_or(self.bounds, |m| m.work_area),
            scale: self.scene.scale,
            reduced_motion: self.reduced_motion(),
            dwell: Duration::from_millis(self.config.windows.preview_delay_ms.into()),
        })
    }
}

/// Window previews opened over an app (RF-019): the name tooltip gives way.
pub(in crate::application) fn hide_tooltip() {
    with_app(|a| {
        a.scene.tooltip = None;
        a.kick();
    });
}
