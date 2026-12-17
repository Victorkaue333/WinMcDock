//! Dock auto-hide glue (RF-013): feeds pointer and hold changes to the state machines of the
//! primary Dock and its copies (`animation::autohide`), drives frames only while sliding and
//! one single-shot timer for the pending delay (ADR-007). No hook, no polling of the pointer:
//! the trigger is the Dock window's own invisible strip at the bottom edge.

use std::time::{Duration, Instant};

use slint::{Timer, TimerMode};

use super::super::{App, with_app};
use crate::animation::autohide::{AutoHide, Inputs, Phase, SLIDE, Timing};
use crate::animation::clock::Animation;
use crate::core::BgraFrame;
use crate::platform::{PhysicalRect, SurfaceInput};

const ANIM_AUTOHIDE: u32 = 40;
/// While a hold keeps the Dock up and the pointer is away, the hold is checked again this
/// often. shortcut: Control Center, previews and tray panels close without telling the Dock,
/// so this wakes at 2 Hz while one is open; replace with an `autohide_update` call on their
/// close paths (files of other owners).
const HOLD_RECHECK: Duration = Duration::from_millis(500);

#[derive(Default)]
pub(in crate::application::shell) struct AutoHideGlue {
    machine: AutoHide,
    /// Pointer over the primary Dock window.
    inside: bool,
    /// Keyboard focus mode (a11y) keeps the Dock shown.
    keyboard: bool,
    timer: Timer,
}

impl App {
    fn autohide_timing(&self) -> Timing {
        let b = &self.config.behavior;
        Timing {
            show_delay: Duration::from_millis(b.auto_hide_show_delay_ms.into()),
            hide_delay: Duration::from_millis(b.auto_hide_hide_delay_ms.into()),
            slide: if self.reduced_motion() {
                Duration::ZERO
            } else {
                SLIDE
            },
        }
    }

    fn autohide_enabled(&self) -> bool {
        self.config.behavior.auto_hide && self.config.behavior.show_dock
    }

    /// Anything tied to the Dock that must not lose it.
    fn autohide_held(&self) -> bool {
        self.autohide.keyboard
            || self.cc.is_some()
            || !self.menu_actions.is_empty()
            || self.tray_panels.is_open()
            || self.drag.is_some()
            || !self.launches.is_empty()
            || crate::application::preview::is_open()
    }

    /// Keyboard focus mode on/off: a hidden Dock slides in and stays while `on`.
    // Called by the keyboard focus mode (a11y), which lands in its own files.
    pub(in crate::application::shell) fn set_autohide_keyboard_hold(&mut self, on: bool) {
        self.autohide.keyboard = on;
        self.autohide_update();
    }

    /// Primary Dock input. `true` = only the trigger strip is showing: input consumed.
    pub(in crate::application::shell) fn autohide_input(&mut self, input: &SurfaceInput) -> bool {
        if !self.autohide_enabled() {
            return false;
        }
        match input {
            SurfaceInput::Move { .. } => self.autohide.inside = true,
            SurfaceInput::Leave => self.autohide.inside = false,
            _ => {}
        }
        let edge = matches!(
            self.autohide.machine.phase(),
            Phase::Hidden | Phase::ShowPending { .. }
        );
        self.autohide_update();
        edge && is_pointer(input)
    }

    /// Input on a copy (before its normal handling). `true` = consumed by the trigger strip.
    pub(super) fn autohide_mirror_input(
        &mut self,
        id: crate::platform::MonitorId,
        input: &SurfaceInput,
    ) -> bool {
        let enabled = self.autohide_enabled();
        let edge = self.multi.autohide_input(id, input, enabled);
        if enabled {
            self.autohide_update();
        }
        edge && is_pointer(input)
    }

    /// Re-evaluates every Dock window: on input, frames, config changes and the timer.
    pub(in crate::application::shell) fn autohide_update(&mut self) {
        let now = Instant::now().duration_since(self.epoch);
        let t = self.autohide_timing();
        let enabled = self.autohide_enabled();
        let held = enabled && self.autohide_held();
        let before = self.autohide.machine;
        let inputs = Inputs {
            enabled,
            pointer_inside: self.autohide.inside,
            held,
        };
        self.autohide.machine.update(now, inputs, t);
        let (mirrors_sliding, mirrors_wake, mirrors_changed) =
            self.multi.autohide_update(now, enabled, held, t);

        let sliding = self.autohide.machine.sliding() || mirrors_sliding;
        if sliding {
            self.anim.set(ANIM_AUTOHIDE, Animation::Continuous);
        } else {
            self.anim.clear(ANIM_AUTOHIDE);
        }
        let recheck = (held && !self.autohide.inside).then_some(HOLD_RECHECK);
        let wake = [self.autohide.machine.wake_in(now, t), mirrors_wake, recheck]
            .into_iter()
            .flatten()
            .min();
        match wake {
            Some(d) => self
                .autohide
                .timer
                .start(TimerMode::SingleShot, d, || with_app(App::autohide_update)),
            None => self.autohide.timer.stop(),
        }
        if sliding || mirrors_changed || before != self.autohide.machine {
            self.kick();
        }
    }

    /// Render hook: where the primary Dock's frame goes (unchanged with auto-hide off).
    pub(in crate::application::shell) fn autohide_slide(
        &self,
        frame: &mut BgraFrame,
        bounds: PhysicalRect,
        work: PhysicalRect,
    ) -> PhysicalRect {
        let hidden = self
            .config
            .behavior
            .auto_hide
            .then(|| self.autohide.machine.hidden());
        crate::application::multi_dock::slide(frame, bounds, work, hidden)
    }
}

/// Pointer input the trigger strip swallows; anything else (DPI) still reaches the Dock.
fn is_pointer(input: &SurfaceInput) -> bool {
    !matches!(input, SurfaceInput::DpiChanged { .. })
}
