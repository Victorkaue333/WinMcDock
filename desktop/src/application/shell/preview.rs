//! Window previews glue (RF-019): what the hovered app hands to `application::preview`.

use super::{App, with_app};
use crate::application::preview::{self, Target};
use crate::core::DockItem;
use crate::platform::{MonitorId, PhysicalRect};
use std::time::Duration;

impl App {
    /// The hovered app on the primary Dock, for the window previews (RF-019).
    pub(super) fn preview_target(&self, hover: Option<usize>) -> Option<Target> {
        let i = hover?;
        let rest_total = self.magnifier.rest_layout().total_width;
        let dx = (self.rest_center(i) - rest_total / 2.0) * self.scene.scale;
        self.preview_target_at(
            i,
            self.bounds.x + (self.frame_w as f32 / 2.0 + dx).round() as i32,
            self.bounds.y,
            self.monitor.map_or(self.bounds, |m| m.work_area),
            self.scene.scale,
        )
    }

    /// Item `i` (same index on every Dock copy) anchored at icon centre `x` above `top`.
    fn preview_target_at(
        &self,
        i: usize,
        x: i32,
        top: i32,
        work: PhysicalRect,
        scale: f32,
    ) -> Option<Target> {
        if !self.config.windows.previews_enabled {
            return None;
        }
        let DockItem::App(a) = self.scene.items.get(i)? else {
            return None;
        };
        Some(Target {
            app_id: a.app_id.clone(),
            windows: self.state.windows_of(&a.app_id).cloned().collect(),
            icon: self.scene.icons.get(&a.app_id).cloned(),
            anchor_x: x,
            anchor_top: top,
            work,
            scale,
            reduced_motion: self.reduced_motion(),
            light: !self.scene.tokens.dark,
            dwell: Duration::from_millis(self.config.windows.preview_delay_ms.into()),
        })
    }

    /// Hover change on the Dock copy of another monitor: the popup anchors to that copy.
    pub(super) fn preview_hover_mirror(&mut self, id: MonitorId, hover: Option<usize>) {
        let target = hover.and_then(|i| {
            let a = self.multi.anchor(id, i)?;
            self.preview_target_at(i, a.x, a.top, a.work, a.scale)
        });
        if preview::hover(target) {
            self.multi.clear_tooltips();
        }
    }

    /// Window list changed (any cause): the open popup follows its app's windows.
    pub(super) fn sync_preview_windows(&self) {
        preview::windows_changed(|app| self.state.windows_of(app).cloned().collect());
    }
}

/// Window previews opened over an app (RF-019): the name tooltips give way.
pub(in crate::application) fn hide_tooltip() {
    with_app(|a| {
        a.scene.tooltip = None;
        a.multi.clear_tooltips();
        a.kick();
    });
}
