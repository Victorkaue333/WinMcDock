//! Direct manipulation: drag to reorder, pin or unpin (Lixeira), and drops from Explorer.

use super::{ANIM_DRAG, App, SHIFT_DURATION, background};
use crate::animation::clock::Animation;
use crate::animation::magnify::Layout;
use crate::application::view;
use crate::core::drag;
use crate::core::{AppId, Command, DockItem, LaunchTarget, PinnedApp};
use crate::platform::windows::drop_target::{DropInput, DropZones};
use crate::platform::windows::{launcher, recycle_bin};
use crate::presentation::dock_painter::DragVisual;
use std::time::Instant;
use tracing::{debug, info, warn};

impl App {
    pub(super) fn pointer_dip(&self, x: i32) -> f32 {
        let rest_total = self.magnifier.rest_layout().total_width;
        view::pointer_to_dip(x as f32, self.frame_w, rest_total, self.scene.scale)
    }

    /// Magnified layout as drawn (without the reorder slide), DIP.
    pub(super) fn layout_now(&self) -> Layout {
        let rest_total = self.magnifier.rest_layout().total_width;
        self.magnifier
            .layout(rest_total + self.scene.tokens.magnify_room())
    }

    /// Centre of slot `i` in the layout being drawn, DIP.
    pub(super) fn layout_center(&self, i: usize) -> f32 {
        let l = self.layout_now();
        match (l.item_x.get(i), l.item_size.get(i)) {
            (Some(x), Some(s)) => x + s / 2.0,
            _ => 0.0,
        }
    }

    pub(super) fn drag_zones(&self, dragged: Option<&AppId>) -> drag::DragZones {
        let gap = self.scene.tokens.metrics.icon_spacing;
        let l = self.layout_now();
        drag::DragZones::new(&self.scene.items, &l.item_x, &l.item_size, gap, dragged)
    }

    pub(super) fn recycle_bin_slot(&self) -> Option<usize> {
        self.scene
            .items
            .iter()
            .position(|it| matches!(it, DockItem::RecycleBin { .. }))
    }

    /// Publishes the Lixeira and app icon columns (client px) for the OLE drop target.
    pub(super) fn update_trash_zone(&self, layout: &Layout) {
        let s = self.scene.scale;
        let origin = self.frame_w as f32 / 2.0 - self.magnifier.rest_layout().total_width * s / 2.0;
        let half = self.scene.tokens.metrics.icon_spacing / 2.0;
        let column = |i: usize, pad: f32| {
            let (x, w) = (*layout.item_x.get(i)?, *layout.item_size.get(i)?);
            Some((
                (origin + (x - pad) * s).floor() as i32,
                (origin + (x + w + pad) * s).ceil() as i32,
            ))
        };
        let zones = DropZones {
            trash: self.recycle_bin_slot().and_then(|i| column(i, half)),
            apps: self
                .scene
                .items
                .iter()
                .enumerate()
                .filter_map(|(i, it)| match it {
                    DockItem::App(a) => column(i, 0.0).map(|(l, r)| (l, r, a.app_id.clone())),
                    _ => None,
                })
                .collect(),
        };
        if let Ok(mut z) = self.trash_zone.lock()
            && *z != zones
        {
            *z = zones;
        }
    }

    /// Pin for a running app dragged into the pinned zone (same identity as its windows).
    pub(super) fn running_pin(&self, id: &AppId) -> Option<PinnedApp> {
        let name = self.scene.items.iter().find_map(|it| match it {
            DockItem::App(a) if &a.app_id == id => Some(a.display_name.clone()),
            _ => None,
        })?;
        let exe = self.state.windows_of(id).find_map(|w| w.exe.clone());
        Some(view::pin_for_running(id, &name, exe.as_ref()))
    }

    /// Pointer moved while an app is pressed. Returns true when the move belongs to the drag
    /// (hover handling is skipped).
    pub(super) fn drag_to(&mut self, x: i32, y: i32) -> bool {
        let Some(d) = self.drag.as_mut() else {
            return false;
        };
        if d.fading_since.is_some() {
            return true;
        }
        d.last = (x, y);
        if !d.active {
            if !drag::drag_started(x - d.press.0, y - d.press.1) {
                return false;
            }
            d.active = true;
            debug!(app = %d.app_id, pinned = d.pinned, "drag started");
            self.scene.pressed = None;
            self.scene.tooltip = None;
        }
        let Some(d) = self.drag.as_ref() else {
            return false;
        };
        let (id, pinned, press_y, grab) = (d.app_id.clone(), d.pinned, d.press.1, d.grab_dip);
        let x_dip = self.pointer_dip(x);
        // Magnification keeps following the pointer, as on hover; the index uses that layout.
        self.magnifier.set_pointer(Some(x_dip));
        let above = (self.capsule_top_px() - y as f32) / self.scene.scale;
        let leaving = drag::leaves_dock(above, self.scene.tokens.metrics.icon_size);
        let zones = self.drag_zones(Some(&id));
        let target = drag::drag_target(x_dip, leaving, pinned, &zones);
        if let (Some(from), drag::DragTarget::Pin(to)) = (self.state.pinned_index(&id), target)
            && to != from
        {
            self.live_reorder(from, to);
        }
        // A running app shows where it would be pinned; the Lixeira lights up under a pin.
        self.scene.drop_marker = match target {
            drag::DragTarget::Pin(to) if !pinned => Some(zones.marker(to)),
            _ => None,
        };
        self.scene.hover = self
            .recycle_bin_slot()
            .filter(|_| target == drag::DragTarget::Unpin && !leaving);
        let Some(i) = self.app_slot(&id) else {
            self.drag = None;
            return false;
        };
        let dy_dip = ((y - press_y) as f32 / self.scene.scale).min(0.0);
        self.scene.drag = Some(DragVisual {
            index: i,
            dx: x_dip - grab - self.layout_center(i),
            dy: dy_dip,
            opacity: if target == drag::DragTarget::Unpin {
                0.45
            } else {
                1.0
            },
        });
        if let Some(d) = self.drag.as_mut() {
            d.target = target;
        }
        self.kick();
        true
    }

    /// Reorders during a drag; neighbours slide from their old place unless motion is reduced.
    pub(super) fn live_reorder(&mut self, from: usize, to: usize) {
        let before: Vec<(AppId, f32)> = self
            .pinned_slots()
            .into_iter()
            .filter_map(|i| match &self.scene.items[i] {
                DockItem::App(a) => Some((a.app_id.clone(), self.rest_center(i))),
                _ => None,
            })
            .collect();
        if !self.state.reorder(from, to) {
            return;
        }
        self.refresh_items();
        if self.reduced_motion() {
            return;
        }
        let now = Instant::now();
        let dragged = self.drag.as_ref().map(|d| d.app_id.clone());
        for (id, old) in before {
            if Some(&id) == dragged.as_ref() {
                continue;
            }
            if let Some(i) = self.app_slot(&id) {
                let delta = old - self.rest_center(i);
                if delta.abs() > 0.5 {
                    self.shifts.retain(|(s, _, _)| s != &id);
                    self.shifts.push((id, delta, now));
                }
            }
        }
        self.anim.set(
            ANIM_DRAG,
            Animation::Until(now.duration_since(self.epoch) + SHIFT_DURATION),
        );
    }

    /// Release (or capture loss) after a drag: commit the order, pin a running app, unpin
    /// after a fade, or let a running app snap back.
    pub(super) fn end_drag(&mut self) {
        let reduced = self.reduced_motion();
        self.scene.drop_marker = None;
        self.scene.hover = None;
        let Some(d) = self.drag.as_mut() else { return };
        let (id, pinned, target) = (d.app_id.clone(), d.pinned, d.target);
        match target {
            drag::DragTarget::Unpin if !reduced => {
                let now = Instant::now();
                d.fading_since = Some(now);
                self.anim.set(
                    ANIM_DRAG,
                    Animation::Until(now.duration_since(self.epoch) + view::HUD_FADE),
                );
            }
            drag::DragTarget::Unpin => {
                self.drag = None;
                self.scene.drag = None;
                self.command(Command::Unpin { app_id: id });
            }
            drag::DragTarget::Pin(index) if !pinned => {
                let pin = self.running_pin(&id);
                self.drag = None;
                self.scene.drag = None;
                if let Some(app) = pin {
                    info!(app = %id, index, "running app pinned by drag");
                    self.command(Command::PinAt { app, index });
                }
            }
            _ => {
                self.drag = None;
                self.scene.drag = None;
                if pinned {
                    info!(app = %id, index = ?self.state.pinned_index(&id), "pin moved by drag");
                    self.pins_changed();
                }
            }
        }
        self.kick();
    }

    /// Advances the unpin fade; commits the unpin once it has faded out.
    pub(super) fn finish_unpin_fade(&mut self, now: Instant) {
        let Some(since) = self.drag.as_ref().and_then(|d| d.fading_since) else {
            return;
        };
        let k = 1.0 - now.duration_since(since).as_secs_f32() / view::HUD_FADE.as_secs_f32();
        if k > 0.0 {
            if let Some(v) = self.scene.drag.as_mut() {
                v.opacity = 0.45 * k;
            }
            return;
        }
        let id = self.drag.take().map(|d| d.app_id);
        self.scene.drag = None;
        if let Some(app_id) = id {
            self.command(Command::Unpin { app_id });
        }
    }

    pub(super) fn on_drop(&mut self, input: DropInput) {
        match input {
            DropInput::Over {
                x,
                pinnable,
                on_trash,
                open_on,
                ..
            } => {
                let marker = (pinnable && !on_trash).then(|| self.drop_slot(x).1);
                // The target lights up as on macOS: the Lixeira, or the app that would open.
                let hover = match open_on {
                    Some(id) => self.app_slot(&id),
                    None => self.recycle_bin_slot().filter(|_| on_trash),
                };
                if self.scene.drop_marker != marker || self.scene.hover != hover {
                    self.scene.drop_marker = marker;
                    self.scene.hover = hover;
                    self.kick();
                }
            }
            DropInput::Leave => {
                if self.scene.drop_marker.take().is_some() | self.scene.hover.take().is_some() {
                    self.kick();
                }
            }
            DropInput::Drop { x, app, .. } => {
                let (index, _) = self.drop_slot(x);
                self.scene.drop_marker = None;
                self.scene.hover = None;
                info!(app = %app.app_id, index, "pinned by drop");
                self.command(Command::PinAt { app, index });
                self.kick();
            }
            DropInput::Recycle { paths } => {
                self.scene.drop_marker = None;
                self.scene.hover = None;
                info!(items = paths.len(), "files dropped on the Lixeira");
                background("recycle", move || match recycle_bin::recycle(&paths) {
                    Ok(true) => info!("dropped files moved to the Recycle Bin"),
                    Ok(false) => info!("recycle cancelled by the user"),
                    Err(e) => warn!(error = %e, "recycle failed"),
                });
                self.kick();
            }
            DropInput::Open { app_id, paths } => {
                self.scene.drop_marker = None;
                self.scene.hover = None;
                info!(app = %app_id, items = paths.len(), "files dropped on an app");
                let target = self.drop_open_target(&app_id);
                background("open-with", move || {
                    if let Err(e) = launcher::open_with(&target, &paths) {
                        warn!(error = %e, "open with failed");
                    }
                });
                self.kick();
            }
        }
    }

    /// How an app opens dropped files: its pin's target, else the running app's.
    fn drop_open_target(&self, app_id: &AppId) -> LaunchTarget {
        let target = match self.state.pinned().iter().find(|p| &p.app_id == app_id) {
            Some(p) => p.target.clone(),
            None => {
                let exe = self.state.windows_of(app_id).find_map(|w| w.exe.clone());
                view::pin_for_running(app_id, "", exe.as_ref()).target
            }
        };
        view::open_with_target(app_id, target)
    }

    /// Pinned insertion index for a pointer at frame x, and where its marker goes (DIP).
    pub(super) fn drop_slot(&self, x: i32) -> (usize, f32) {
        let zones = self.drag_zones(None);
        let index = drag::insertion_index(&zones.pins, self.pointer_dip(x));
        (index, zones.marker(index))
    }
}

/// A press on an app that may become a drag: reorder, pin a running app, or unpin (Lixeira
/// or out of the bar).
pub(super) struct Drag {
    pub(super) app_id: AppId,
    /// Pinned at the press; a running app is only pinned on release.
    pub(super) pinned: bool,
    pub(super) press: (i32, i32),
    pub(super) last: (i32, i32),
    pub(super) active: bool,
    /// Pointer offset from the item's drawn centre at the press, DIP.
    pub(super) grab_dip: f32,
    pub(super) target: drag::DragTarget,
    /// Released outside the bar: fading out before the unpin is committed.
    pub(super) fading_since: Option<Instant>,
}
