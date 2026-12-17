//! "Todos os monitores": one extra Dock window per non-primary monitor, mirroring the primary
//! Dock's items, icons, clock and system chips. Each copy has its own hover, press and
//! magnification; clicks, the context menu and the volume wheel go to the same App handlers.
//! No timers of its own: copies are drawn in the primary's frames (ADR-007).

use tracing::{debug, info, warn};

mod autohide;
pub(super) use autohide::slide;

use super::view;
use crate::animation::magnify::{ItemSpec, Magnifier, MagnifyParams};
use crate::animation::motion::MotionPolicy;
use crate::config::Config;
use crate::core::{AudioState, BgraFrame, DockItem, SystemControlKind};
use crate::platform::windows::dock_window::DockWindow;
use crate::platform::{
    DockSurface, MonitorId, MonitorInfo, PhysicalRect, PointerButton, SurfaceInput,
};
use crate::presentation::dock_painter::{
    DockPainter, DockScene, HitTarget, Tooltip, hit_test, item_specs,
};

/// What a click on a copy asks the App to do.
pub(super) enum MirrorAction {
    Activate(usize),
    /// Item under the right click (if any) and the click in screen pixels.
    Menu(Option<usize>, i32, i32),
    /// Wheel over the volume chip.
    Volume(i32),
    /// The hovered item changed (`None` = pointer off the items): window previews.
    Hover(Option<usize>),
}

/// Where a copy's item sits on screen, for the window previews (physical px).
pub(super) struct ItemAnchor {
    /// Icon centre x.
    pub x: i32,
    /// Top of the copy's Dock frame.
    pub top: i32,
    pub work: PhysicalRect,
    pub scale: f32,
}

#[derive(PartialEq)]
struct MagnifyKey {
    params: MagnifyParams,
    policy: MotionPolicy,
    items: Vec<ItemSpec>,
    gap: f32,
}

struct Mirror {
    monitor: MonitorInfo,
    window: DockWindow,
    magnifier: Magnifier,
    key: Option<MagnifyKey>,
    hover: Option<usize>,
    pressed: Option<usize>,
    tooltip: Option<Tooltip>,
    /// Scene as last drawn, for hit-testing in this window.
    last: Option<DockScene>,
    bounds: PhysicalRect,
    frame_w: u32,
    buf: Vec<u8>,
    visible: bool,
    /// Auto-hide of this copy (RF-013): each monitor's Dock hides on its own.
    autohide: crate::animation::autohide::AutoHide,
    /// Pointer over this copy's window.
    inside: bool,
}

#[derive(Default)]
pub(super) struct MultiDock {
    mirrors: Vec<Mirror>,
    /// Monitors a full-screen window owns, and that window (`monitors::full_screen_step`).
    pub(super) full_screen: Vec<(MonitorId, isize)>,
}

impl MultiDock {
    /// Hides each copy whose monitor is in full screen; shows the others again.
    pub(super) fn suppress_full_screen(&mut self) {
        for d in &mut self.mirrors {
            let on = self.full_screen.iter().any(|e| e.0 == d.monitor.id);
            d.window.set_fullscreen_suppressed(on);
        }
    }

    /// Keeps one copy per monitor other than `main` when `enabled`; drops the rest.
    /// `on_input` builds each window's input callback for its monitor.
    pub(super) fn sync(
        &mut self,
        list: &[MonitorInfo],
        main: Option<MonitorId>,
        enabled: bool,
        on_input: impl Fn(MonitorId) -> Box<dyn FnMut(SurfaceInput)>,
    ) {
        let wanted: Vec<MonitorInfo> = list
            .iter()
            .filter(|m| enabled && Some(m.id) != main)
            .copied()
            .collect();
        self.mirrors
            .retain(|d| wanted.iter().any(|m| m.id == d.monitor.id));
        for m in wanted {
            if let Some(d) = self.mirrors.iter_mut().find(|d| d.monitor.id == m.id) {
                d.monitor = m;
                continue;
            }
            match DockWindow::create(on_input(m.id)) {
                Ok(window) => {
                    info!(monitor = m.id.0, "extra Dock created");
                    self.mirrors.push(Mirror {
                        monitor: m,
                        window,
                        magnifier: Magnifier::new(MagnifyParams::for_icon_size(44.0)),
                        key: None,
                        hover: None,
                        pressed: None,
                        tooltip: None,
                        last: None,
                        bounds: PhysicalRect {
                            x: 0,
                            y: 0,
                            width: 0,
                            height: 0,
                        },
                        frame_w: 0,
                        buf: Vec::new(),
                        visible: true,
                        autohide: Default::default(),
                        inside: false,
                    });
                }
                Err(e) => warn!(error = %e, "extra Dock window not created"),
            }
        }
    }

    /// Monitors that show a copy.
    pub(super) fn monitors(&self) -> impl Iterator<Item = &MonitorInfo> {
        self.mirrors.iter().map(|d| &d.monitor)
    }

    /// Advances the copies' magnification; `true` while any still animates.
    pub(super) fn tick(&mut self, dt: std::time::Duration) -> bool {
        let mut busy = false;
        for d in &mut self.mirrors {
            busy |= d.magnifier.tick(dt);
        }
        busy
    }

    /// Draws every copy from the primary's scene (items, icons, clock, chips).
    pub(super) fn render(
        &mut self,
        painter: &mut DockPainter,
        primary: &DockScene,
        config: &Config,
        reduced_motion: bool,
    ) {
        for d in &mut self.mirrors {
            d.render(painter, primary, config, reduced_motion);
        }
    }

    pub(super) fn on_input(
        &mut self,
        id: MonitorId,
        input: SurfaceInput,
        audio: Option<AudioState>,
    ) -> Option<MirrorAction> {
        let d = self.mirrors.iter_mut().find(|d| d.monitor.id == id)?;
        d.on_input(input, audio)
    }

    /// Item under `(x, y)` (copy-local px) on the copy of monitor `id`.
    pub(super) fn item_at(&self, id: MonitorId, x: i32, y: i32) -> Option<usize> {
        let d = self.mirrors.iter().find(|d| d.monitor.id == id)?;
        match hit_test(d.last.as_ref()?, x as f32, y as f32) {
            Some(HitTarget::Item(i)) => Some(i),
            _ => None,
        }
    }

    /// Screen anchor of item `i` on the copy of monitor `id`.
    pub(super) fn anchor(&self, id: MonitorId, i: usize) -> Option<ItemAnchor> {
        let d = self.mirrors.iter().find(|d| d.monitor.id == id)?;
        let scale = d.last.as_ref()?.scale;
        let rest = d.magnifier.rest_layout();
        let center = rest.item_x.get(i)? + rest.item_size.get(i)? / 2.0;
        let dx = (center - rest.total_width / 2.0) * scale;
        Some(ItemAnchor {
            x: d.bounds.x + (d.frame_w as f32 / 2.0 + dx).round() as i32,
            top: d.bounds.y,
            work: d.monitor.work_area,
            scale,
        })
    }

    /// Window previews opened: the copies' name tooltips give way.
    pub(super) fn clear_tooltips(&mut self) {
        for d in &mut self.mirrors {
            d.tooltip = None;
        }
    }
}

impl Mirror {
    fn render(
        &mut self,
        painter: &mut DockPainter,
        primary: &DockScene,
        config: &Config,
        reduced_motion: bool,
    ) {
        if self.visible != config.behavior.show_dock {
            self.visible = config.behavior.show_dock;
            if let Err(e) = self.window.set_visible(self.visible) {
                warn!(error = %e, "extra Dock visibility not applied");
            }
        }
        let t = &primary.tokens;
        let icon = t.metrics.icon_size;
        let key = MagnifyKey {
            params: view::magnify_params(config, icon),
            policy: view::motion_policy(config, reduced_motion),
            items: item_specs(&primary.items, t),
            gap: t.metrics.icon_spacing,
        };
        // The setters restart the animation, so they run only on a real change.
        if self.key.as_ref() != Some(&key) {
            self.magnifier.set_params(key.params);
            self.magnifier.set_policy(key.policy);
            self.magnifier.set_items(&key.items, key.gap);
            self.key = Some(key);
        }
        if self.hover.is_some_and(|i| i >= primary.items.len()) {
            self.hover = None;
            self.pressed = None;
            self.tooltip = None;
        }

        let mut scene = DockScene::new(primary.items.clone(), t.clone(), self.monitor.scale());
        scene.icons = primary.icons.clone();
        scene.foreground = primary.foreground.clone();
        scene.show_running_indicator = primary.show_running_indicator;
        scene.running_indicator_line = primary.running_indicator_line;
        scene.clock = primary.clock.clone();
        scene.audio = primary.audio;
        // Same items, so the HUD's anchor index holds; it fades with the primary's frames.
        scene.hud = primary.hud;
        scene.max_width_px = self.monitor.work_area.width as f32;
        scene.hover = self.hover;
        scene.pressed = self.pressed;
        scene.tooltip = self.tooltip.clone();
        let rest = self.magnifier.rest_layout().clone();
        scene.layout = self
            .magnifier
            .layout(rest.total_width + scene.tokens.magnify_room());
        scene.rest = rest;

        let (w, h) = painter.paint_into(&scene, &mut self.buf);
        let Some(mut frame) = BgraFrame::new(w, h, std::mem::take(&mut self.buf)) else {
            return;
        };
        if w > 0 && h > 0 {
            // This monitor's own strip with the "barra principal" on, else its work area.
            let metrics = &scene.tokens.metrics;
            let work = super::primary_bar::anchor(&self.monitor);
            let bounds = view::frame_bounds(
                work,
                w,
                h,
                config.layout.bottom_margin,
                metrics.shadow_extent + metrics.shadow_offset_y,
                scene.scale,
            );
            let hidden = config.behavior.auto_hide.then(|| self.autohide.hidden());
            let bounds = slide(&mut frame, bounds, work, hidden);
            if let Err(e) = self.window.present(&frame, bounds) {
                warn!(error = %e, "extra Dock frame not presented");
            }
            if bounds != self.bounds {
                debug!(?bounds, monitor = self.monitor.id.0, "extra Dock bounds");
                self.bounds = bounds;
            }
            self.frame_w = w;
        }
        self.buf = frame.into_pixels();
        self.last = Some(scene);
    }

    fn on_input(&mut self, input: SurfaceInput, audio: Option<AudioState>) -> Option<MirrorAction> {
        let scene = self.last.as_ref()?;
        let item = |x: i32, y: i32| match hit_test(scene, x as f32, y as f32) {
            Some(HitTarget::Item(i)) => Some(i),
            _ => None,
        };
        match input {
            SurfaceInput::Move { x, y } => {
                let Some(hit) = hit_test(scene, x as f32, y as f32) else {
                    self.leave();
                    return Some(MirrorAction::Hover(None));
                };
                let rest_total = self.magnifier.rest_layout().total_width;
                let dip = view::pointer_to_dip(x as f32, self.frame_w, rest_total, scene.scale);
                self.magnifier.set_pointer(Some(dip));
                let hover = match hit {
                    HitTarget::Item(i) => Some(i),
                    HitTarget::Capsule => None,
                };
                if hover != self.hover {
                    self.hover = hover;
                    self.tooltip = hover.and_then(|i| {
                        let text = view::tooltip_text(scene.items.get(i)?, audio)?;
                        Some(Tooltip { text, anchor: i })
                    });
                    return Some(MirrorAction::Hover(hover));
                }
                None
            }
            SurfaceInput::Leave => {
                self.leave();
                Some(MirrorAction::Hover(None))
            }
            SurfaceInput::Press {
                button: PointerButton::Left,
                x,
                y,
            } => {
                self.pressed = item(x, y);
                None
            }
            SurfaceInput::Release { button, x, y } => {
                let pressed = self.pressed.take();
                let hit = item(x, y);
                match button {
                    PointerButton::Left => {
                        hit.filter(|_| hit == pressed).map(MirrorAction::Activate)
                    }
                    PointerButton::Right if hit_test(scene, x as f32, y as f32).is_some() => {
                        self.tooltip = None;
                        Some(MirrorAction::Menu(
                            hit,
                            self.bounds.x + x,
                            self.bounds.y + y,
                        ))
                    }
                    _ => None,
                }
            }
            SurfaceInput::Wheel { delta, x, y } => item(x, y)
                .filter(|&i| {
                    scene.items.get(i) == Some(&DockItem::SystemControl(SystemControlKind::Volume))
                })
                .map(|_| MirrorAction::Volume(delta)),
            _ => None,
        }
    }

    fn leave(&mut self) {
        self.magnifier.set_pointer(None);
        self.hover = None;
        self.pressed = None;
        self.tooltip = None;
    }
}
