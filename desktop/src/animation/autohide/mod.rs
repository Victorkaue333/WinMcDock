//! Dock auto-hide ("Ocultar e mostrar a Dock automaticamente", RF-013): a pure state machine
//! per Dock window. Shown → hide-pending → sliding-out → hidden → show-pending → sliding-in.
//!
//! Time is injected (`now` on one shared timeline), never read from the OS. The owner calls
//! [`AutoHide::update`] on pointer and hold changes, on every frame while [`AutoHide::sliding`],
//! and when [`AutoHide::wake_in`] elapses; nothing runs at rest (ADR-007).

use std::time::Duration;

use super::motion::ease_out_cubic;

/// Time of a full slide; a partial one (reversed midway) takes its share. Reduced motion: 0.
pub const SLIDE: Duration = Duration::from_millis(280);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    Shown,
    HidePending { since: Duration },
    SlidingOut { since: Duration, from: f32 },
    Hidden,
    ShowPending { since: Duration },
    SlidingIn { since: Duration, from: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timing {
    pub show_delay: Duration,
    pub hide_delay: Duration,
    pub slide: Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Inputs {
    pub enabled: bool,
    /// Pointer over this Dock window (the trigger strip while hidden).
    pub pointer_inside: bool,
    /// Something tied to the Dock is open or running: Control Center, context menu, tray
    /// panel, window preview, drag, launch animation, keyboard focus. Keeps it shown (and
    /// reveals it).
    pub held: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AutoHide {
    phase: Phase,
    /// 0 = fully shown, 1 = fully out of view.
    hidden: f32,
}

impl Default for AutoHide {
    fn default() -> Self {
        Self {
            phase: Phase::Shown,
            hidden: 0.0,
        }
    }
}

impl AutoHide {
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// How far the Dock slid out of view, 0..=1, already eased.
    pub fn hidden(&self) -> f32 {
        self.hidden
    }

    /// Frames are needed (the Dock is moving).
    pub fn sliding(&self) -> bool {
        matches!(
            self.phase,
            Phase::SlidingOut { .. } | Phase::SlidingIn { .. }
        )
    }

    /// Time until a pending delay expires, for a single-shot timer.
    pub fn wake_in(&self, now: Duration, t: Timing) -> Option<Duration> {
        match self.phase {
            Phase::HidePending { since } => Some(t.hide_delay.saturating_sub(now - since)),
            Phase::ShowPending { since } => Some(t.show_delay.saturating_sub(now - since)),
            _ => None,
        }
    }

    /// Advances to `now`. Instant transitions (zero delay, zero slide) chain in one call.
    pub fn update(&mut self, now: Duration, i: Inputs, t: Timing) {
        if !i.enabled {
            *self = Self::default();
            return;
        }
        let want = i.pointer_inside || i.held;
        let elapsed = |since: Duration| now.saturating_sub(since);
        // Bounded: each pass changes phase or breaks; a whole cycle is 6 passes.
        for _ in 0..8 {
            let next = match self.phase {
                Phase::Shown if !want => Phase::HidePending { since: now },
                Phase::HidePending { .. } if want => Phase::Shown,
                Phase::HidePending { since } if elapsed(since) >= t.hide_delay => {
                    Phase::SlidingOut {
                        since: now,
                        from: self.hidden,
                    }
                }
                Phase::SlidingOut { since, from } => {
                    let k = progress(elapsed(since), t.slide.mul_f32(1.0 - from));
                    self.hidden = from + (1.0 - from) * ease_out_cubic(k);
                    if want {
                        // Turns back from where it is now, not from the last frame.
                        Phase::SlidingIn {
                            since: now,
                            from: self.hidden,
                        }
                    } else if k < 1.0 {
                        break;
                    } else {
                        self.hidden = 1.0;
                        Phase::Hidden
                    }
                }
                Phase::Hidden | Phase::ShowPending { .. } if i.held => Phase::SlidingIn {
                    since: now,
                    from: 1.0,
                },
                Phase::Hidden if i.pointer_inside => Phase::ShowPending { since: now },
                Phase::ShowPending { .. } if !i.pointer_inside => Phase::Hidden,
                Phase::ShowPending { since } if elapsed(since) >= t.show_delay => {
                    Phase::SlidingIn {
                        since: now,
                        from: 1.0,
                    }
                }
                Phase::SlidingIn { since, from } => {
                    let k = progress(elapsed(since), t.slide.mul_f32(from));
                    self.hidden = from * (1.0 - ease_out_cubic(k));
                    if k < 1.0 {
                        break;
                    }
                    self.hidden = 0.0;
                    Phase::Shown
                }
                _ => break,
            };
            self.phase = next;
        }
    }
}

fn progress(elapsed: Duration, total: Duration) -> f32 {
    if total.is_zero() {
        1.0
    } else {
        (elapsed.as_secs_f32() / total.as_secs_f32()).min(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: Timing = Timing {
        show_delay: Duration::from_millis(200),
        hide_delay: Duration::from_millis(500),
        slide: Duration::from_millis(280),
    };

    fn ms(v: u64) -> Duration {
        Duration::from_millis(v)
    }

    fn input(inside: bool, held: bool) -> Inputs {
        Inputs {
            enabled: true,
            pointer_inside: inside,
            held,
        }
    }

    /// Drives a fresh Dock from shown to hidden with the pointer away.
    fn hidden_at(start: u64) -> AutoHide {
        let mut a = AutoHide::default();
        a.update(ms(start), input(false, false), T);
        a.update(ms(start + 500), input(false, false), T);
        a.update(ms(start + 780), input(false, false), T);
        assert_eq!(a.phase(), Phase::Hidden);
        a
    }

    #[test]
    fn full_cycle_with_delays_and_slides() {
        let mut a = AutoHide::default();
        a.update(ms(0), input(true, false), T);
        assert_eq!(a.phase(), Phase::Shown);
        a.update(ms(100), input(false, false), T);
        assert_eq!(a.phase(), Phase::HidePending { since: ms(100) });
        assert_eq!(a.wake_in(ms(300), T), Some(ms(300)));
        a.update(ms(599), input(false, false), T);
        assert!(matches!(a.phase(), Phase::HidePending { .. }));
        a.update(ms(600), input(false, false), T);
        assert!(a.sliding());
        a.update(ms(740), input(false, false), T);
        assert!(a.hidden() > 0.5 && a.hidden() < 1.0, "{}", a.hidden());
        a.update(ms(880), input(false, false), T);
        assert_eq!((a.phase(), a.hidden()), (Phase::Hidden, 1.0));
        assert!(!a.sliding());
        assert_eq!(a.wake_in(ms(900), T), None);
        // Pointer touches the bottom edge.
        a.update(ms(1000), input(true, false), T);
        assert_eq!(a.phase(), Phase::ShowPending { since: ms(1000) });
        assert_eq!(a.wake_in(ms(1050), T), Some(ms(150)));
        a.update(ms(1200), input(true, false), T);
        assert!(matches!(a.phase(), Phase::SlidingIn { .. }));
        a.update(ms(1480), input(true, false), T);
        assert_eq!((a.phase(), a.hidden()), (Phase::Shown, 0.0));
    }

    #[test]
    fn pointer_back_cancels_pending_hide_and_reverses_a_slide() {
        let mut a = AutoHide::default();
        a.update(ms(0), input(false, false), T);
        a.update(ms(200), input(true, false), T);
        assert_eq!(a.phase(), Phase::Shown);
        a.update(ms(300), input(false, false), T);
        a.update(ms(800), input(false, false), T);
        a.update(ms(900), input(false, false), T);
        let mid = a.hidden();
        assert!(mid > 0.0 && mid < 1.0);
        a.update(ms(910), input(true, false), T);
        let Phase::SlidingIn { since, from } = a.phase() else {
            panic!("{:?}", a.phase());
        };
        assert_eq!(since, ms(910));
        assert!(
            from >= mid && from < 1.0 && a.hidden() == from,
            "{from} {mid}"
        );
        // The way back is shorter than a full slide.
        a.update(ms(910) + T.slide.mul_f32(from), input(true, false), T);
        assert_eq!(a.phase(), Phase::Shown);
    }

    #[test]
    fn edge_touch_shorter_than_show_delay_does_not_reveal() {
        let mut a = hidden_at(0);
        a.update(ms(1000), input(true, false), T);
        a.update(ms(1100), input(false, false), T);
        assert_eq!(a.phase(), Phase::Hidden);
        assert_eq!(a.hidden(), 1.0);
    }

    #[test]
    fn holds_keep_it_shown_and_reveal_it() {
        let mut a = AutoHide::default();
        a.update(ms(0), input(false, true), T);
        a.update(ms(5000), input(false, true), T);
        assert_eq!(a.phase(), Phase::Shown);
        // Hold ends (menu closed, launch finished): the hide delay starts then.
        a.update(ms(6000), input(false, false), T);
        assert_eq!(a.phase(), Phase::HidePending { since: ms(6000) });

        // A launch, keyboard focus or the Control Center while hidden brings it back at once.
        let mut b = hidden_at(0);
        b.update(ms(1000), input(false, true), T);
        assert!(matches!(b.phase(), Phase::SlidingIn { .. }));
        let mut c = hidden_at(0);
        c.update(ms(1000), input(true, false), T);
        c.update(ms(1010), input(true, true), T);
        assert!(matches!(c.phase(), Phase::SlidingIn { .. }));

        // A hold during a slide-out reverses it.
        let mut d = AutoHide::default();
        d.update(ms(0), input(false, false), T);
        d.update(ms(500), input(false, false), T);
        d.update(ms(600), input(false, true), T);
        assert!(matches!(d.phase(), Phase::SlidingIn { from, .. } if from > 0.5));
    }

    #[test]
    fn zero_delays_and_reduced_motion_jump_in_one_update() {
        let t = Timing {
            show_delay: Duration::ZERO,
            hide_delay: Duration::ZERO,
            slide: Duration::ZERO,
        };
        let mut a = AutoHide::default();
        a.update(ms(0), input(false, false), t);
        assert_eq!((a.phase(), a.hidden()), (Phase::Hidden, 1.0));
        a.update(ms(1), input(true, false), t);
        assert_eq!((a.phase(), a.hidden()), (Phase::Shown, 0.0));
    }

    #[test]
    fn disabling_shows_at_once() {
        let mut a = hidden_at(0);
        a.update(ms(800), Inputs::default(), T);
        assert_eq!(a, AutoHide::default());
    }
}
