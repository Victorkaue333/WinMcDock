//! Minimize into the Dock icon and the minimized-windows section (PoC-22, RF-005).
//!
//! The effect runs only for minimizes and restores the Dock starts: Windows' own animation
//! is switched off for that window around our action (`DWMWA_TRANSITIONS_FORCEDISABLED`)
//! and back on at the end. A minimize from the title bar keeps Windows' animation: we learn
//! about it only when it is already running. A timer ticks only while an effect runs (ADR-007).

use std::time::{Duration, Instant};

use slint::{Timer, TimerMode};
use tracing::{debug, warn};

use super::{App, FRAME_INTERVAL, log_err, with_app};
use crate::animation::minimize::{Direction, Flight, Rect};
use crate::config::MinimizeEffect;
use crate::core::{DockItem, WindowId};
use crate::platform::windows::WindowsPlatform;
use crate::platform::windows::thumbnail::{ThumbOverlay, Thumbnails};
use crate::platform::windows::window_manager::{
    frame_bounds, restore_bounds, set_transitions_disabled,
};
use crate::platform::{PhysicalRect, WindowManager};
use crate::presentation::dock_painter::item_boxes;

/// After the restore effect, the thumbnail stays over the real window this long, so the
/// hand-off never shows an empty frame (PoC-22: the window is back ~3 ms after the call).
const HANDOFF: Duration = Duration::from_millis(50);
/// Section thumbnails sit this share inside their slot (the app icon shows around them).
const SECTION_INSET: f32 = 0.08;

#[derive(Default)]
pub(super) struct Minimize {
    /// Click-through popup that carries the flying thumbnail; exists only during an effect.
    ghost: Option<ThumbOverlay>,
    flight: Option<Active>,
    timer: Timer,
    /// Live thumbnails of the section's windows, drawn into the Dock window itself.
    section: Option<Thumbnails>,
    placed: Vec<(WindowId, PhysicalRect)>,
}

struct Active {
    window: WindowId,
    flight: Flight,
    start: Instant,
    /// Restore: when the real window was brought back; the ghost hides `HANDOFF` later.
    restored_at: Option<Instant>,
}

impl App {
    fn effect_on(&self) -> bool {
        self.config.windows.minimize_effect == MinimizeEffect::Scale && !self.reduced_motion()
    }

    /// Section preference into the Dock state (startup and config changes).
    pub(super) fn sync_minimized_section(&mut self) {
        if self
            .state
            .set_minimized_section(self.config.windows.minimized_section)
        {
            self.refresh_items();
            self.kick();
        }
    }

    /// Screen box of the Dock item that stands for `window`: its section item, else its app.
    fn icon_rect(&self, window: WindowId) -> Option<Rect> {
        let i =
            self.scene
                .items
                .iter()
                .position(|it| matches!(it, DockItem::Minimized { window: w, .. } if *w == window))
                .or_else(|| {
                    self.scene.items.iter().position(
                        |it| matches!(it, DockItem::App(a) if a.windows.contains(&window)),
                    )
                })?;
        let [l, t, r, b] = *item_boxes(&self.scene).get(i)?;
        Some(Rect {
            x: self.bounds.x as f32 + l,
            y: self.bounds.y as f32 + t,
            w: r - l,
            h: b - t,
        })
    }

    /// Minimize from the Dock: the window shrinks into its icon.
    pub(super) fn minimize_window(&mut self, window: WindowId) {
        let from = frame_bounds(window).map(rect_of);
        let icon = self.icon_rect(window);
        let (true, Some(from), Some(icon)) = (self.effect_on(), from, icon) else {
            log_err("minimize", WindowsPlatform.minimize(window));
            return;
        };
        self.finish_flight();
        if !self.start_ghost(window, from, icon) {
            log_err("minimize", WindowsPlatform.minimize(window));
            return;
        }
        log_err("transitions off", set_transitions_disabled(window, true));
        log_err("minimize", WindowsPlatform.minimize(window));
        self.launch_flight(
            window,
            Flight {
                window: from,
                icon,
                direction: Direction::IntoIcon,
            },
        );
    }

    /// Restore from the Dock (app icon or section item): the window grows out of its icon,
    /// then comes back. Not minimized, or effect off: plain focus.
    pub(super) fn restore_window(&mut self, window: WindowId) {
        let minimized = self
            .state
            .windows()
            .iter()
            .any(|w| w.id == window && w.is_minimized);
        let target = restore_bounds(window).map(rect_of);
        let icon = self.icon_rect(window);
        let (true, true, Some(target), Some(icon)) = (minimized, self.effect_on(), target, icon)
        else {
            self.focus(window);
            return;
        };
        self.finish_flight();
        if !self.start_ghost(window, target, icon) {
            self.focus(window);
            return;
        }
        self.launch_flight(
            window,
            Flight {
                window: target,
                icon,
                direction: Direction::OutOfIcon,
            },
        );
    }

    /// Shows the ghost popup over both rectangles with `window`'s thumbnail. False when the
    /// popup or the thumbnail is unavailable (the caller acts without an effect).
    fn start_ghost(&mut self, window: WindowId, a: Rect, b: Rect) -> bool {
        if self.minimize.ghost.is_none() {
            match ThumbOverlay::create() {
                Ok(g) => self.minimize.ghost = Some(g),
                Err(e) => {
                    warn!(error = %e, "minimize effect unavailable");
                    return false;
                }
            }
        }
        let Some(ghost) = self.minimize.ghost.as_mut() else {
            return false;
        };
        if let Err(e) = ghost.show(physical(union(a, b))) {
            warn!(error = %e, "minimize effect popup not shown");
            ghost.hide();
            return false;
        }
        if ghost.sync(&[window]).first().copied().flatten().is_none() {
            debug!("no thumbnail for the minimize effect");
            ghost.hide();
            return false;
        }
        true
    }

    fn launch_flight(&mut self, window: WindowId, mut flight: Flight) {
        // The thumbnail keeps the window's aspect: land on the part of the icon it fits.
        flight.icon = flight.icon.fit(flight.window.w, flight.window.h);
        self.minimize.flight = Some(Active {
            window,
            flight,
            start: Instant::now(),
            restored_at: None,
        });
        self.minimize_tick();
        self.minimize
            .timer
            .start(TimerMode::Repeated, FRAME_INTERVAL, || {
                with_app(App::minimize_tick)
            });
    }

    fn minimize_tick(&mut self) {
        let now = Instant::now();
        let Some(active) = self.minimize.flight.as_mut() else {
            self.minimize.timer.stop();
            return;
        };
        let frame = active.flight.frame_at(now.duration_since(active.start));
        let window = active.window;
        if let Some(ghost) = &self.minimize.ghost {
            ghost.place(window, Some(physical(frame.rect)), frame.opacity);
        }
        if !frame.done {
            return;
        }
        match (active.flight.direction, active.restored_at) {
            (Direction::OutOfIcon, None) => {
                // The real window comes back under the ghost, without Windows' own animation.
                active.restored_at = Some(now);
                log_err("transitions off", set_transitions_disabled(window, true));
                self.focus(window);
            }
            (Direction::OutOfIcon, Some(at)) if now.duration_since(at) < HANDOFF => {}
            _ => self.finish_flight(),
        }
    }

    /// Ends the running effect at once: the window gets its final state, the ghost goes away
    /// and Windows' animation is back on for that window.
    fn finish_flight(&mut self) {
        self.minimize.timer.stop();
        let Some(active) = self.minimize.flight.take() else {
            return;
        };
        if active.flight.direction == Direction::OutOfIcon && active.restored_at.is_none() {
            self.focus(active.window);
        }
        if let Some(ghost) = self.minimize.ghost.as_mut() {
            ghost.hide();
        }
        log_err(
            "transitions on",
            set_transitions_disabled(active.window, false),
        );
    }

    /// Keeps the section's live thumbnails on their (magnified) slots. Called on every
    /// Dock render; does DWM work only when something moved.
    pub(super) fn minimize_render(&mut self) {
        let wanted: Vec<(usize, WindowId)> = self
            .scene
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, it)| match it {
                DockItem::Minimized { window, .. } => Some((i, *window)),
                _ => None,
            })
            .collect();
        if wanted.is_empty() {
            if self.minimize.section.take().is_some() {
                self.minimize.placed.clear();
            }
            return;
        }
        let section = self
            .minimize
            .section
            .get_or_insert_with(|| Thumbnails::new(self.window.hwnd()));
        let windows: Vec<WindowId> = wanted.iter().map(|w| w.1).collect();
        let sizes = section.sync(&windows);
        let boxes = item_boxes(&self.scene);
        let mut placed = Vec::with_capacity(wanted.len());
        for ((i, window), size) in wanted.into_iter().zip(sizes) {
            let (Some(&[l, t, r, b]), Some((w, h))) = (boxes.get(i), size) else {
                continue;
            };
            let inset = (r - l) * SECTION_INSET;
            let slot = Rect {
                x: l + inset,
                y: t + inset,
                w: r - l - 2.0 * inset,
                h: b - t - 2.0 * inset,
            };
            placed.push((window, physical(slot.fit(w as f32, h as f32))));
        }
        if placed != self.minimize.placed {
            for (window, rect) in &placed {
                section.place(*window, Some(*rect), 255);
            }
            self.minimize.placed = placed;
        }
    }

    /// Shutdown: no window may be left with Windows' animation switched off.
    pub(super) fn minimize_quit(&mut self) {
        self.finish_flight();
        self.minimize.section = None;
    }
}

fn rect_of(r: PhysicalRect) -> Rect {
    Rect {
        x: r.x as f32,
        y: r.y as f32,
        w: r.width as f32,
        h: r.height as f32,
    }
}

fn physical(r: Rect) -> PhysicalRect {
    PhysicalRect {
        x: r.x.round() as i32,
        y: r.y.round() as i32,
        width: r.w.round().max(1.0) as u32,
        height: r.h.round().max(1.0) as u32,
    }
}

fn union(a: Rect, b: Rect) -> Rect {
    let (l, t) = (a.x.min(b.x), a.y.min(b.y));
    let (r, bt) = ((a.x + a.w).max(b.x + b.w), (a.y + a.h).max(b.y + b.h));
    Rect {
        x: l,
        y: t,
        w: r - l,
        h: bt - t,
    }
}
