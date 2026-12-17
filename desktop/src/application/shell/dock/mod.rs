//! Dock items: state → scene, hover, clicks, launch and pins.

use super::motion::Launching;
use super::{ANIM_BOUNCE, App, background, post};
use crate::animation::clock::Animation;
use crate::animation::launch::LaunchAnim;
use crate::application::view;
use crate::application::view::ClickAction;
use crate::core::{AppId, AppItem, Command, DockItem, LaunchTarget, SystemControlKind, WindowId};
use crate::platform::windows::window_manager::foreground_among;
use crate::platform::windows::{WindowsPlatform, taskbar_pins};
use crate::platform::{AppLauncher, WindowManager};
use crate::presentation::dock_painter::{HitTarget, Tooltip, hit_test, item_specs};
use std::time::Instant;
use tracing::{debug, info, warn};

impl App {
    pub(super) fn refresh_items(&mut self) {
        let items = self.state.items();
        if items != self.scene.items {
            let t = &self.scene.tokens;
            self.magnifier
                .set_items(&item_specs(&items, t), t.metrics.icon_spacing);
            if items.len() != self.scene.items.len() {
                self.scene.hover = None;
                self.scene.pressed = None;
                self.scene.tooltip = None;
            }
            self.scene.items = items;
            self.request_icons();
            if tracing::enabled!(tracing::Level::DEBUG) {
                let rest = self.magnifier.rest_layout();
                let s = self.scene.scale;
                let origin = self.frame_w as f32 / 2.0 - rest.total_width * s / 2.0;
                let centers: Vec<i32> = rest
                    .item_x
                    .iter()
                    .zip(&rest.item_size)
                    .map(|(x, w)| (origin + (x + w / 2.0) * s).round() as i32)
                    .collect();
                let row_y = self.capsule_top_px() + self.scene.tokens.metrics.dock_height * s / 2.0;
                debug!(?centers, row_y, "item centres (client px, rest layout)");
            }
        }
        self.scene.foreground = self.state.foreground_app().cloned();
        self.scene.audio = self.state.audio();
        self.kick();
    }

    pub(super) fn item_at(&self, x: i32, y: i32) -> Option<HitTarget> {
        hit_test(&self.scene, x as f32, y as f32)
    }

    pub(super) fn pointer_at(&mut self, x: i32, y: i32) {
        if self.drag.is_some() && self.drag_to(x, y) {
            return;
        }
        let Some(hit) = self.item_at(x, y) else {
            self.pointer_left();
            return;
        };
        let rest_total = self.magnifier.rest_layout().total_width;
        let dip = view::pointer_to_dip(x as f32, self.frame_w, rest_total, self.scene.scale);
        self.magnifier.set_pointer(Some(dip));
        let hover = match hit {
            HitTarget::Item(i) => Some(i),
            HitTarget::Capsule => None,
        };
        if hover != self.scene.hover {
            self.scene.hover = hover;
            self.scene.tooltip = hover.and_then(|i| {
                let text = view::tooltip_text(self.scene.items.get(i)?, self.state.audio())?;
                Some(Tooltip { text, anchor: i })
            });
            if crate::application::preview::hover(self.preview_target(hover)) {
                self.scene.tooltip = None;
            }
        }
        self.kick();
    }

    pub(super) fn pointer_left(&mut self) {
        // Capture lost or pointer gone mid-drag: settle where it is, like a release.
        if self
            .drag
            .as_ref()
            .is_some_and(|d| d.active && d.fading_since.is_none())
        {
            self.end_drag();
        } else if self.drag.as_ref().is_some_and(|d| !d.active) {
            self.drag = None;
        }
        self.magnifier.set_pointer(None);
        self.scene.hover = None;
        self.scene.pressed = None;
        self.scene.tooltip = None;
        crate::application::preview::hover(None);
        self.kick();
    }

    pub(super) fn activate(&mut self, i: usize) {
        let Some(item) = self.scene.items.get(i).cloned() else {
            return;
        };
        match item {
            DockItem::Start => self.command(Command::OpenStart),
            DockItem::Search => self.command(Command::OpenSearch),
            DockItem::TaskView => self.command(Command::OpenTaskView),
            DockItem::Settings => self.command(Command::OpenControlCenter { control: None }),
            DockItem::RecycleBin { .. } => self.command(Command::OpenRecycleBin),
            DockItem::App(app) => self.click_app(&app),
            // Own panels (tray-panels agent) route these; the Windows flyouts anchor to the
            // native taskbar's spot and look broken under the Dock.
            DockItem::SystemControl(
                kind @ (SystemControlKind::Volume
                | SystemControlKind::Network
                | SystemControlKind::Language),
            ) => {
                self.hide_tooltips();
                self.toggle_tray_panel(kind, i)
            }
            DockItem::SystemControl(SystemControlKind::TrayOverflow) => {
                self.hide_tooltips();
                self.command(Command::OpenTrayOverflow)
            }
            DockItem::SystemControl(kind) => self.command(Command::OpenControlCenter {
                control: Some(kind),
            }),
            DockItem::ShowDesktop => self.command(Command::ToggleDesktop),
            DockItem::Clock | DockItem::Divider => {}
            DockItem::Minimized { window, .. } => self.restore_window(window),
        }
    }

    /// The item's name gives way to the flyout or panel its click opens; it comes back on the
    /// next hover change, so it cannot outlive them.
    fn hide_tooltips(&mut self) {
        self.scene.tooltip = None;
        self.multi.clear_tooltips();
        self.kick();
    }

    /// Taskbar semantics (`view::click_action`), with the foreground read at click time.
    pub(super) fn click_app(&mut self, app: &AppItem) {
        let wins: Vec<(WindowId, bool)> = self
            .state
            .windows_of(&app.app_id)
            .map(|w| (w.id, w.is_minimized))
            .collect();
        let ids: Vec<WindowId> = wins.iter().map(|w| w.0).collect();
        let foreground = if ids.is_empty() {
            None
        } else {
            foreground_among(&ids)
        };
        let action = match view::click_action(&wins, foreground) {
            // Janelas page: with minimize-on-click off, the window just stays in front.
            ClickAction::Minimize(w) if !self.config.windows.click_minimizes => {
                ClickAction::Focus(w)
            }
            a => a,
        };
        debug!(app = %app.app_id, windows = ?wins, ?foreground, "app click");
        info!(app = %app.app_id, windows = wins.len(), action = ?action, "app click");
        match action {
            ClickAction::Launch => self.command(Command::LaunchApp {
                app_id: app.app_id.clone(),
            }),
            ClickAction::Minimize(w) => self.command(Command::MinimizeWindow { window: w }),
            ClickAction::Restore(w) => self.restore_window(w),
            ClickAction::Focus(w) => self.focus(w),
        }
    }

    pub(super) fn focus(&self, window: WindowId) {
        if let Err(e) = WindowsPlatform.focus(window) {
            info!(error = %e, "focus refused");
        }
    }

    /// Centre of slot `i` in the rest layout, DIP.
    pub(super) fn rest_center(&self, i: usize) -> f32 {
        let rest = self.magnifier.rest_layout();
        match (rest.item_x.get(i), rest.item_size.get(i)) {
            (Some(x), Some(s)) => x + s / 2.0,
            _ => 0.0,
        }
    }

    pub(super) fn app_slot(&self, id: &AppId) -> Option<usize> {
        self.scene
            .items
            .iter()
            .position(|it| matches!(it, DockItem::App(a) if &a.app_id == id))
    }

    /// Slots of the pinned apps, in pinned order.
    pub(super) fn pinned_slots(&self) -> Vec<usize> {
        self.scene
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, it)| matches!(it, DockItem::App(a) if a.pinned).then_some(i))
            .collect()
    }

    pub(super) fn capsule_top_px(&self) -> f32 {
        let t = self.scene.tokens.scaled(self.scene.scale);
        let m = &t.metrics;
        let frame_h = (t.headroom() + m.dock_height + m.shadow_extent + m.shadow_offset_y).ceil();
        frame_h - m.shadow_extent - m.shadow_offset_y - m.dock_height
    }

    /// Starts `app_id`; with windows open it focuses them unless `new_instance`.
    pub(super) fn launch(&mut self, app_id: AppId, new_instance: bool) {
        if !new_instance && let Some(w) = self.state.windows_of(&app_id).last().map(|w| w.id) {
            self.focus(w);
            return;
        }
        let target = match self.state.pinned().iter().find(|p| p.app_id == app_id) {
            Some(p) => p.target.clone(),
            None => {
                let exe = self.state.windows_of(&app_id).find_map(|w| w.exe.clone());
                view::pin_for_running(&app_id, "", exe.as_ref()).target
            }
        };
        if view::motion_policy(&self.config, self.system_reduced_motion).bounce {
            self.launches.retain(|l| l.app_id != app_id);
            self.launches.push(Launching {
                windows_before: self.state.windows_of(&app_id).count(),
                app_id: app_id.clone(),
                start: Instant::now(),
                anim: LaunchAnim::new(self.config.animations.launch_style),
                end: None,
            });
            self.anim.set(ANIM_BOUNCE, Animation::Continuous);
            self.kick();
        }
        background("launch", move || {
            if let Err(e) = WindowsPlatform.launch(&target) {
                warn!(error = %e, "launch failed");
            }
        });
    }

    /// Persists the pins, redraws, and refreshes the Control Center's copy so its next emit
    /// cannot revert this change.
    pub(super) fn pins_changed(&mut self) {
        self.config.pinned = self.state.pinned().to_vec();
        self.schedule_save();
        self.refresh_items();
        self.sync_cc();
    }

    pub(super) fn add_default_pins(&mut self, pins: Vec<crate::core::PinnedApp>) {
        let before = self.state.pinned().len();
        for p in pins {
            self.state.pin(p);
        }
        info!(added = self.state.pinned().len() - before, "pins added");
        self.pins_changed();
    }

    /// Pins saved with a `.lnk` (or File Explorer's AUMID) target get the exe behind it, so
    /// their windows light the pin up instead of appearing again as unpinned (the pin's
    /// identity is kept).
    pub(super) fn upgrade_shortcut_pins(&self) {
        let links: Vec<(AppId, LaunchTarget)> = self
            .state
            .pinned()
            .iter()
            .filter(|p| !matches!(p.target, LaunchTarget::Executable { .. }))
            .map(|p| (p.app_id.clone(), p.target.clone()))
            .collect();
        if links.is_empty() {
            return;
        }
        background("pin-upgrade", move || {
            let by_aumid = taskbar_pins::exe_targets_by_aumid();
            let found: Vec<(AppId, LaunchTarget)> = links
                .into_iter()
                .filter_map(|(id, t)| Some((id, taskbar_pins::exe_target_for(&t, &by_aumid)?)))
                .collect();
            post(move |a| {
                let mut pins = a.state.pinned().to_vec();
                for p in &mut pins {
                    if let Some((_, t)) = found.iter().find(|(id, _)| *id == p.app_id) {
                        p.target = t.clone();
                    }
                }
                info!(upgraded = found.len(), "pins now target their exe");
                if a.state.set_pinned(pins) {
                    a.pins_changed();
                }
            });
        });
    }

    /// "Importar da barra do Windows": appends the native taskbar pins the Dock lacks.
    pub(super) fn import_taskbar_pins(&mut self) {
        background("import-taskbar-pins", || {
            let pins = taskbar_pins::taskbar_pins();
            post(move |a| a.add_default_pins(pins));
        });
    }
}
