//! "Ao abrir um app": looping launch curves (Pulo, Pulso, Tremor), pure functions of elapsed
//! time. The caller ends a loop with [`LaunchAnim::end_after`], so a cycle never stops mid-way.

use std::f32::consts::PI;
use std::time::Duration;

use super::bounce::{Bounce, BounceParams};
use crate::config::LaunchStyle;

/// Pause between two bounce cycles.
const BOUNCE_PAUSE: Duration = Duration::from_millis(150);
const PULSE_CYCLE: Duration = Duration::from_millis(900);
/// Extra scale at the top of a pulse.
const PULSE_GAIN: f32 = 0.08;
/// Shake: three swings in `SHAKE_ACTIVE`, then still until the cycle ends.
const SHAKE_ACTIVE: Duration = Duration::from_millis(420);
const SHAKE_CYCLE: Duration = Duration::from_millis(900);
const SHAKE_SWINGS: f32 = 3.0;
/// Peak horizontal offset, logical px.
const SHAKE_PX: f32 = 3.0;

/// Transform of the icon at one instant; identity is `{ lift: 0, scale: 1, dx: 0 }`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LaunchFrame {
    /// Upward displacement, logical px (>= 0).
    pub lift: f32,
    /// Size multiplier around the icon centre.
    pub scale: f32,
    /// Horizontal displacement, logical px.
    pub dx: f32,
}

/// Icon size (DIP) the px amplitudes above are tuned for.
const REFERENCE_ICON: f32 = 44.0;

impl LaunchFrame {
    const REST: Self = Self {
        lift: 0.0,
        scale: 1.0,
        dx: 0.0,
    };

    /// Same motion for an icon of `icon` DIP: lift and shake grow with the icon, so a 24 DIP
    /// icon does not jump most of its own height and a 64 DIP one still visibly moves.
    pub fn for_icon(self, icon: f32) -> Self {
        let k = if icon.is_finite() && icon > 0.0 {
            icon / REFERENCE_ICON
        } else {
            1.0
        };
        Self {
            lift: self.lift * k,
            dx: self.dx * k,
            ..self
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LaunchAnim {
    style: LaunchStyle,
}

impl LaunchAnim {
    pub fn new(style: LaunchStyle) -> Self {
        Self { style }
    }

    /// Length of one loop; every curve is at rest at each multiple of it.
    pub fn cycle(&self) -> Duration {
        match self.style {
            LaunchStyle::Bounce => BounceParams::default().duration + BOUNCE_PAUSE,
            LaunchStyle::Pulse => PULSE_CYCLE,
            LaunchStyle::Shake => SHAKE_CYCLE,
        }
    }

    /// End of the cycle running at `stop`: the animation finishes the loop it is in.
    pub fn end_after(&self, stop: Duration) -> Duration {
        let c = self.cycle().as_nanos().max(1);
        let n = stop.as_nanos().div_ceil(c).max(1);
        Duration::from_nanos(u64::try_from(n * c).unwrap_or(u64::MAX))
    }

    pub fn frame_at(&self, elapsed: Duration) -> LaunchFrame {
        let cycle = self.cycle().as_secs_f32();
        let u = (elapsed.as_secs_f32() % cycle) / cycle;
        match self.style {
            LaunchStyle::Bounce => LaunchFrame {
                lift: Bounce::attention(BounceParams::default(), BOUNCE_PAUSE).offset_at(elapsed),
                ..LaunchFrame::REST
            },
            LaunchStyle::Pulse => LaunchFrame {
                scale: 1.0 + PULSE_GAIN * (1.0 - (2.0 * PI * u).cos()) / 2.0,
                ..LaunchFrame::REST
            },
            LaunchStyle::Shake => {
                let a = (u * cycle / SHAKE_ACTIVE.as_secs_f32()).min(1.0);
                // sin envelope: starts and ends at rest without a jump.
                LaunchFrame {
                    dx: SHAKE_PX * (2.0 * PI * SHAKE_SWINGS * a).sin() * (PI * a).sin(),
                    ..LaunchFrame::REST
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [LaunchStyle; 3] = [LaunchStyle::Bounce, LaunchStyle::Pulse, LaunchStyle::Shake];

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn every_curve_rests_at_cycle_boundaries_and_moves_inside() {
        for style in ALL {
            let a = LaunchAnim::new(style);
            let c = a.cycle();
            for k in 0..4 {
                let f = a.frame_at(c * k);
                assert!(f.lift.abs() < 1e-3 && (f.scale - 1.0).abs() < 1e-3 && f.dx.abs() < 1e-3);
            }
            let moved = (1..100).any(|i| {
                let f = a.frame_at(c * i / 100);
                f.lift > 1.0 || f.scale > 1.02 || f.dx.abs() > 1.0
            });
            assert!(moved, "{style:?} never moves");
        }
    }

    #[test]
    fn curves_stay_subtle_and_in_range() {
        for style in ALL {
            let a = LaunchAnim::new(style);
            for t in 0..3000 {
                let f = a.frame_at(ms(t));
                assert!((0.0..=16.0 + 1e-3).contains(&f.lift), "{style:?} lift");
                assert!(
                    (1.0..=1.0 + PULSE_GAIN + 1e-4).contains(&f.scale),
                    "{style:?} scale"
                );
                assert!(f.dx.abs() <= SHAKE_PX + 1e-4, "{style:?} dx");
            }
        }
    }

    #[test]
    fn amplitudes_follow_the_icon_size() {
        let f = LaunchFrame {
            lift: 16.0,
            scale: 1.05,
            dx: -3.0,
        };
        let small = f.for_icon(22.0);
        assert_eq!((small.lift, small.dx, small.scale), (8.0, -1.5, 1.05));
        assert_eq!(f.for_icon(88.0).lift, 32.0);
        assert_eq!(f.for_icon(f32::NAN), f);
        assert_eq!(f.for_icon(0.0), f);
    }

    #[test]
    fn end_after_finishes_the_running_cycle() {
        let a = LaunchAnim::new(LaunchStyle::Pulse);
        assert_eq!(a.end_after(ms(0)), ms(900));
        assert_eq!(a.end_after(ms(100)), ms(900));
        assert_eq!(a.end_after(ms(900)), ms(900));
        assert_eq!(a.end_after(ms(901)), ms(1800));
        let b = LaunchAnim::new(LaunchStyle::Bounce);
        assert_eq!(b.cycle(), ms(750));
        assert_eq!(b.end_after(ms(5000)), ms(5250));
    }
}
