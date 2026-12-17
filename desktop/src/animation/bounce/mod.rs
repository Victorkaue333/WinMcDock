//! Launch bounce and attention bounce: pure functions of elapsed time.

use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BounceParams {
    /// Peak height of the first hop, in logical px.
    pub height_px: f32,
    pub duration: Duration,
    /// Number of hops; each is half as high as the previous one.
    pub hops: u32,
}

impl Default for BounceParams {
    fn default() -> Self {
        Self {
            height_px: 16.0,
            duration: Duration::from_millis(600),
            hops: 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounce {
    params: BounceParams,
    /// `Some(pause)` repeats forever (attention) with `pause` between cycles.
    repeat_pause: Option<Duration>,
}

impl Bounce {
    /// One-shot launch bounce.
    pub fn launch(params: BounceParams) -> Self {
        Self {
            params,
            repeat_pause: None,
        }
    }

    /// Repeats until the caller drops it (cancel = stop asking for frames).
    pub fn attention(params: BounceParams, pause: Duration) -> Self {
        Self {
            params,
            repeat_pause: Some(pause),
        }
    }

    pub fn is_done(&self, elapsed: Duration) -> bool {
        self.repeat_pause.is_none() && elapsed >= self.params.duration
    }

    /// Upward displacement in px (>= 0) at `elapsed`.
    pub fn offset_at(&self, elapsed: Duration) -> f32 {
        let p = &self.params;
        let total = p.duration.as_secs_f32();
        if p.hops == 0 || total <= 0.0 {
            return 0.0;
        }
        let mut t = elapsed.as_secs_f32();
        if let Some(pause) = self.repeat_pause {
            t %= total + pause.as_secs_f32();
        }
        if t >= total {
            return 0.0;
        }
        // Hop k has height h/2^k and, being a parabola under constant gravity,
        // a duration proportional to sqrt(height).
        let weights: f32 = (0..p.hops).map(|k| 0.5f32.powi(k as i32).sqrt()).sum();
        let mut start = 0.0;
        for k in 0..p.hops {
            let h = p.height_px * 0.5f32.powi(k as i32);
            let len = total * 0.5f32.powi(k as i32).sqrt() / weights;
            if t < start + len {
                let u = (t - start) / len;
                return 4.0 * h * u * (1.0 - u);
            }
            start += len;
        }
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn launch_terminates_and_stays_in_range() {
        let b = Bounce::launch(BounceParams::default());
        assert!(!b.is_done(ms(599)));
        assert!(b.is_done(ms(600)));
        let mut peak = 0.0f32;
        for t in 0..600 {
            let o = b.offset_at(ms(t));
            assert!((0.0..=16.0 + 1e-3).contains(&o));
            peak = peak.max(o);
        }
        assert!(peak > 15.0);
        assert_eq!(b.offset_at(ms(700)), 0.0);
    }

    #[test]
    fn attention_never_finishes_and_repeats() {
        let b = Bounce::attention(BounceParams::default(), ms(400));
        assert!(!b.is_done(ms(1_000_000)));
        assert!((b.offset_at(ms(100)) - b.offset_at(ms(1100))).abs() < 1e-3);
        assert_eq!(b.offset_at(ms(800)), 0.0);
    }
}
