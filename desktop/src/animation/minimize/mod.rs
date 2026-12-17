//! Minimize into the Dock icon (PoC-22): a window's live thumbnail moves and scales between
//! its window rectangle and the icon over [`DURATION`], eased in and out.

use std::time::Duration;

use super::motion::{ease_in_out_cubic, lerp};

/// Total time of the scale effect, both directions (DESIGN.md).
pub const DURATION: Duration = Duration::from_millis(250);
/// Going into the icon, the thumbnail fades over this last share of the effect.
const FADE_FROM: f32 = 0.8;

/// Screen rectangle in physical px, as `f32` so the interpolation keeps sub-pixel steps.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn lerp(self, to: Rect, t: f32) -> Rect {
        Rect {
            x: lerp(self.x, to.x, t),
            y: lerp(self.y, to.y, t),
            w: lerp(self.w, to.w, t),
            h: lerp(self.h, to.h, t),
        }
    }

    /// The largest `src_w`×`src_h` rectangle centred inside `self` (aspect kept).
    pub fn fit(self, src_w: f32, src_h: f32) -> Rect {
        if src_w <= 0.0 || src_h <= 0.0 {
            return self;
        }
        let k = (self.w / src_w).min(self.h / src_h);
        let (w, h) = (src_w * k, src_h * k);
        Rect {
            x: self.x + (self.w - w) / 2.0,
            y: self.y + (self.h - h) / 2.0,
            w,
            h,
        }
    }
}

/// Which way the window travels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    IntoIcon,
    OutOfIcon,
}

/// One running effect.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flight {
    pub window: Rect,
    pub icon: Rect,
    pub direction: Direction,
}

/// Where the thumbnail is at `elapsed`, and its opacity (0..=255).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlightFrame {
    pub rect: Rect,
    pub opacity: u8,
    pub done: bool,
}

impl Flight {
    pub fn frame_at(&self, elapsed: Duration) -> FlightFrame {
        let t = (elapsed.as_secs_f32() / DURATION.as_secs_f32()).clamp(0.0, 1.0);
        let k = ease_in_out_cubic(t);
        let (from, to) = match self.direction {
            Direction::IntoIcon => (self.window, self.icon),
            Direction::OutOfIcon => (self.icon, self.window),
        };
        // Into the icon it fades at the end; out of it, the real window takes over at full opacity.
        let opacity = match self.direction {
            Direction::IntoIcon if t > FADE_FROM => ((1.0 - t) / (1.0 - FADE_FROM) * 255.0) as u8,
            _ => 255,
        };
        FlightFrame {
            rect: from.lerp(to, k),
            opacity,
            done: t >= 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { x, y, w, h }
    }

    const WIN: Rect = Rect {
        x: 100.0,
        y: 100.0,
        w: 800.0,
        h: 600.0,
    };
    const ICON: Rect = Rect {
        x: 900.0,
        y: 1000.0,
        w: 48.0,
        h: 48.0,
    };

    #[test]
    fn into_icon_starts_at_the_window_and_ends_at_the_icon_faded() {
        let f = Flight {
            window: WIN,
            icon: ICON,
            direction: Direction::IntoIcon,
        };
        let start = f.frame_at(Duration::ZERO);
        assert_eq!((start.rect, start.opacity, start.done), (WIN, 255, false));
        let end = f.frame_at(DURATION);
        assert_eq!((end.rect, end.opacity, end.done), (ICON, 0, true));
        assert_eq!(f.frame_at(DURATION * 3), end);
        assert_eq!(f.frame_at(DURATION / 2).opacity, 255);
    }

    #[test]
    fn out_of_icon_is_the_reverse_at_full_opacity() {
        let f = Flight {
            window: WIN,
            icon: ICON,
            direction: Direction::OutOfIcon,
        };
        assert_eq!(f.frame_at(Duration::ZERO).rect, ICON);
        let end = f.frame_at(DURATION);
        assert_eq!((end.rect, end.opacity, end.done), (WIN, 255, true));
    }

    #[test]
    fn the_curve_is_eased_and_monotonic() {
        let f = Flight {
            window: WIN,
            icon: ICON,
            direction: Direction::IntoIcon,
        };
        let xs: Vec<f32> = (0..=25)
            .map(|i| f.frame_at(Duration::from_millis(i * 10)).rect.x)
            .collect();
        assert!(xs.windows(2).all(|w| w[1] >= w[0]));
        // Eased: the first 10% of the time covers far less than 10% of the way.
        let early = (xs[2] - WIN.x) / (ICON.x - WIN.x);
        assert!(early < 0.05, "{early}");
        let mid = f.frame_at(DURATION / 2).rect;
        assert!((mid.x - (WIN.x + ICON.x) / 2.0).abs() < 0.5);
    }

    #[test]
    fn fit_keeps_the_aspect_and_centres() {
        let slot = r(0.0, 0.0, 48.0, 48.0);
        assert_eq!(slot.fit(1600.0, 900.0), r(0.0, 10.5, 48.0, 27.0));
        assert_eq!(slot.fit(0.0, 10.0), slot);
        assert_eq!(
            r(10.0, 0.0, 100.0, 50.0).fit(1.0, 1.0),
            r(35.0, 0.0, 50.0, 50.0)
        );
    }
}
