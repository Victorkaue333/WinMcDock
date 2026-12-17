//! Reduced-motion policy and easing helpers.

use crate::config::ReduceMotion;

/// User preference for reduced motion (`Follow` defers to the OS setting).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReducedMotion {
    #[default]
    Follow,
    On,
    Off,
}

impl From<ReduceMotion> for ReducedMotion {
    fn from(value: ReduceMotion) -> Self {
        match value {
            ReduceMotion::FollowSystem => Self::Follow,
            ReduceMotion::On => Self::On,
            ReduceMotion::Off => Self::Off,
        }
    }
}

/// How magnification behaves while motion is reduced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReducedMagnify {
    /// Scale jumps to the target without smoothing or ramp.
    #[default]
    Snap,
    Disabled,
}

/// How magnification is animated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MagnifyMode {
    Smooth,
    Snap,
    Disabled,
}

/// Resolved decision the animation code follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotionPolicy {
    pub bounce: bool,
    pub magnify: MagnifyMode,
}

impl ReducedMotion {
    /// `system_prefers_reduced` is injected by the platform adapter.
    pub fn resolve(
        self,
        system_prefers_reduced: bool,
        reduced_magnify: ReducedMagnify,
    ) -> MotionPolicy {
        let reduced = match self {
            Self::Follow => system_prefers_reduced,
            Self::On => true,
            Self::Off => false,
        };
        if !reduced {
            return MotionPolicy {
                bounce: true,
                magnify: MagnifyMode::Smooth,
            };
        }
        MotionPolicy {
            bounce: false,
            magnify: match reduced_magnify {
                ReducedMagnify::Snap => MagnifyMode::Snap,
                ReducedMagnify::Disabled => MagnifyMode::Disabled,
            },
        }
    }
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

pub fn ease_in_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// Frame-rate independent exponential approach: the result after `dt` is the same
/// whether it is taken in one step or many (for a constant target).
pub fn exp_smooth(current: f32, target: f32, rate: f32, dt: f32) -> f32 {
    target + (current - target) * (-rate * dt.max(0.0)).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_resolution() {
        let s = ReducedMagnify::Snap;
        assert_eq!(
            ReducedMotion::Follow.resolve(false, s).magnify,
            MagnifyMode::Smooth
        );
        assert!(ReducedMotion::Follow.resolve(false, s).bounce);
        let p = ReducedMotion::Follow.resolve(true, s);
        assert!(!p.bounce);
        assert_eq!(p.magnify, MagnifyMode::Snap);
        assert!(!ReducedMotion::On.resolve(false, s).bounce);
        assert!(ReducedMotion::Off.resolve(true, s).bounce);
        assert_eq!(
            ReducedMotion::On
                .resolve(false, ReducedMagnify::Disabled)
                .magnify,
            MagnifyMode::Disabled
        );
    }

    #[test]
    fn easings_hit_endpoints() {
        for f in [ease_out_cubic, ease_in_out_cubic] {
            assert_eq!(f(0.0), 0.0);
            assert!((f(1.0) - 1.0).abs() < 1e-6);
        }
        assert_eq!(lerp(2.0, 4.0, 0.5), 3.0);
    }

    #[test]
    fn exp_smooth_is_step_independent() {
        let one = exp_smooth(1.0, 2.0, 24.0, 0.1);
        let mut many = 1.0;
        for _ in 0..10 {
            many = exp_smooth(many, 2.0, 24.0, 0.01);
        }
        assert!((one - many).abs() < 1e-5);
    }
}
