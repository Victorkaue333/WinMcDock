//! Motion on the Dock: the launch animation loop ("Ao abrir um app") and the wheel over an
//! app ("Roda sobre um app").

use super::{ANIM_BOUNCE, App};
use crate::animation::launch::LaunchAnim;
use crate::application::view;
use crate::core::{AppId, DockItem, WindowId};
use crate::platform::windows::window_manager::foreground_among;
use std::time::{Duration, Instant};

impl App {
    /// "Roda sobre um app": each notch brings the app's next (down) or previous (up) window
    /// to the front, through the same focus path as a click.
    pub(super) fn wheel_over_item(&mut self, i: usize, delta: i32) {
        let Some(DockItem::App(app)) = self.scene.items.get(i) else {
            return;
        };
        if !self.config.windows.wheel_cycles_windows {
            return;
        }
        let ids: Vec<WindowId> = self.state.windows_of(&app.app_id).map(|w| w.id).collect();
        let notches = view::wheel_notches(&mut self.wheel_acc, delta);
        if notches == 0 || ids.len() < 2 {
            return;
        }
        if let Some(w) = view::wheel_window(&ids, foreground_among(&ids), notches) {
            crate::application::preview::dismiss();
            self.focus(w);
        }
    }

    /// Ends each launch loop once its app shows a new window (or on timeout), after the cycle
    /// in progress; the frame timer stops when none is left (ADR-007).
    pub(super) fn update_launches(&mut self, now: Instant) {
        let state = &self.state;
        self.launches.retain_mut(|l| {
            let t = now.duration_since(l.start);
            if l.end.is_none()
                && (state.windows_of(&l.app_id).count() > l.windows_before || t >= LAUNCH_TIMEOUT)
            {
                l.end = Some(l.anim.end_after(t));
            }
            l.end.is_none_or(|end| t < end)
        });
        if self.launches.is_empty() {
            self.anim.clear(ANIM_BOUNCE);
        }
    }
}

/// A launch animation that never sees the app's window stops after this.
pub(super) const LAUNCH_TIMEOUT: Duration = Duration::from_secs(8);

/// An app icon animating while the app starts ("Ao abrir um app").
pub(super) struct Launching {
    pub(super) app_id: AppId,
    pub(super) start: Instant,
    pub(super) anim: LaunchAnim,
    /// Windows the app had at launch: one more means it opened.
    pub(super) windows_before: usize,
    /// Elapsed time at which the loop ends; set once the window appears or on timeout.
    pub(super) end: Option<Duration>,
}
