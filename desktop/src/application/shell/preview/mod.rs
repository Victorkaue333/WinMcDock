//! Window previews glue (RF-019): what the hovered app hands to `application::preview`.

use super::{App, with_app};
use crate::application::preview::{self, Target};
use crate::core::DockItem;
use crate::platform::{MonitorId, PhysicalRect};
use crate::presentation::preview_painter::anchor_in_frame;
use crate::presentation::tokens::DockTokens;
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

    /// Item `i` (same index on every Dock copy) at icon centre `x`, Dock frame top `frame_top`.
    fn preview_target_at(
        &self,
        i: usize,
        x: i32,
        frame_top: i32,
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
            anchor_top: anchor_top(frame_top, &self.scene.tokens, scale),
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

/// Screen y the popup sits above: the capsule or the magnified icon of a Dock whose frame
/// starts at `frame_top`, drawn at `scale` with the DIP `tokens`.
fn anchor_top(frame_top: i32, tokens: &DockTokens, scale: f32) -> i32 {
    frame_top + anchor_in_frame(&tokens.scaled(scale)).round() as i32
}

/// Window previews opened over an app (RF-019): the name tooltips give way.
pub(in crate::application) fn hide_tooltip() {
    with_app(|a| {
        a.scene.tooltip = None;
        a.multi.clear_tooltips();
        a.kick();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::magnify::{ItemSpec, Magnifier};
    use crate::application::view::{frame_bounds, magnify_params, motion_policy, tokens_for};
    use crate::config::{Config, MagnifyStyle};
    use crate::presentation::preview_painter::{PM, place};

    fn rect(x: i32, y: i32, width: u32, height: u32) -> PhysicalRect {
        PhysicalRect {
            x,
            y,
            width,
            height,
        }
    }

    /// Hovered icon's settled size (DIP) with the real magnifier for `cfg`.
    fn peak_icon(cfg: &Config, icon: f32) -> f32 {
        let mut m = Magnifier::new(magnify_params(cfg, icon));
        m.set_policy(motion_policy(cfg, false));
        let items = [ItemSpec {
            base_size: icon,
            magnifiable: true,
        }; 5];
        m.set_items(&items, 8.0);
        let rest = m.rest_layout().clone();
        m.set_pointer(Some(rest.item_x[2] + icon / 2.0));
        for _ in 0..600 {
            m.tick(Duration::from_millis(16));
        }
        m.layout(10_000.0).item_size[2]
    }

    /// Dock drawn on `anchor` (work area or AppBar strip) at `scale`; a 300×200 px popup over the
    /// hovered icon. Asserts the popup's bottom is 8..=12 DIP above the capsule top or the
    /// magnified icon top, whichever is higher, and that it stays on `monitor`.
    fn check(cfg: &Config, anchor: PhysicalRect, monitor: PhysicalRect, scale: f32) {
        let tokens = tokens_for(cfg, false);
        let t = tokens.scaled(scale);
        let m = &t.metrics;
        let below = m.shadow_extent + m.shadow_offset_y;
        let frame_h = (t.headroom() + m.dock_height + below).ceil();
        let bottom_dip = tokens.metrics.shadow_extent + tokens.metrics.shadow_offset_y;
        let frame = frame_bounds(
            anchor,
            900,
            frame_h as u32,
            cfg.layout.bottom_margin,
            bottom_dip,
            scale,
        );
        let capsule_top = frame.y as f32 + frame_h - below - m.dock_height;
        let peak = peak_icon(cfg, tokens.metrics.icon_size) * scale;
        let icon_top =
            capsule_top + (m.dock_height - m.icon_size) / 2.0 - m.icon_lift - (peak - m.icon_size);
        let target = capsule_top.min(icon_top);

        let x = frame.x + 450;
        let (px, py) = place(
            x,
            anchor_top(frame.y, &tokens, scale),
            (300, 200),
            (PM.gap_above_dock * scale).round() as i32,
            (monitor.x, monitor.y, monitor.width, monitor.height),
        );
        let gap = (target - (py + 200) as f32) / scale;
        assert!((8.0..=12.5).contains(&gap), "gap {gap} DIP at {scale}x");
        assert_eq!(px, x - 150, "centred on the icon");
        assert!(py >= monitor.y);
    }

    #[test]
    fn popup_sits_just_above_the_capsule_or_the_magnified_icon() {
        let work = rect(0, 0, 1920, 1040);
        let strip = rect(0, 0, 1920, 1080);
        let mut cfg = Config::default();
        for scale in [1.0, 1.5] {
            cfg.magnification.enabled = false;
            check(&cfg, work, work, scale);
            cfg.magnification.enabled = true;
            for style in [MagnifyStyle::Lens, MagnifyStyle::Grow] {
                cfg.magnification.style = style;
                check(&cfg, work, work, scale);
                // AppBar strip reserved: the Dock sits in it, below the work area.
                check(&cfg, strip, work, scale);
                // Copy Dock on a monitor left of and above the primary.
                let other = rect(-2560, -360, 2560, 1400);
                check(&cfg, other, other, scale);
            }
        }
    }
}
