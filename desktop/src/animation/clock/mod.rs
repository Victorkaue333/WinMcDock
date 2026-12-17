//! Aggregates active animations so the renderer asks for frames only when needed (ADR-007).

use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Animation {
    /// Runs until `AnimationClock::clear` (e.g. an attention bounce).
    Continuous,
    /// Runs until the given instant (same timeline as `now` below).
    Until(Duration),
}

#[derive(Debug, Clone)]
pub struct AnimationClock {
    frame_interval: Duration,
    active: Vec<(u32, Animation)>,
}

impl Default for AnimationClock {
    fn default() -> Self {
        Self::new(Duration::from_micros(16_667))
    }
}

impl AnimationClock {
    pub fn new(frame_interval: Duration) -> Self {
        Self {
            frame_interval,
            active: Vec::new(),
        }
    }

    /// Registers or replaces animation `id`.
    pub fn set(&mut self, id: u32, animation: Animation) {
        match self.active.iter_mut().find(|(i, _)| *i == id) {
            Some(slot) => slot.1 = animation,
            None => self.active.push((id, animation)),
        }
    }

    pub fn clear(&mut self, id: u32) {
        self.active.retain(|(i, _)| *i != id);
    }

    /// Drops timed animations that ended at or before `now`.
    pub fn prune(&mut self, now: Duration) {
        self.active
            .retain(|(_, a)| !matches!(a, Animation::Until(end) if *end <= now));
    }

    pub fn needs_frame(&self) -> bool {
        !self.active.is_empty()
    }

    /// Instant of the next frame to render, or `None` at rest (render nothing).
    pub fn next_deadline(&self, now: Duration) -> Option<Duration> {
        if self.active.is_empty() {
            return None;
        }
        let next = now + self.frame_interval;
        let earliest_end = self.active.iter().filter_map(|(_, a)| match a {
            Animation::Until(end) => Some(*end),
            Animation::Continuous => None,
        });
        // A timed animation gets a final frame exactly at its end.
        Some(earliest_end.filter(|e| *e > now).fold(next, Duration::min))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rest_means_no_frame_no_deadline() {
        let c = AnimationClock::default();
        assert!(!c.needs_frame());
        assert_eq!(c.next_deadline(Duration::ZERO), None);
    }

    #[test]
    fn timed_animation_ends_and_prunes() {
        let mut c = AnimationClock::new(Duration::from_millis(16));
        c.set(1, Animation::Until(Duration::from_millis(600)));
        assert!(c.needs_frame());
        assert_eq!(
            c.next_deadline(Duration::ZERO),
            Some(Duration::from_millis(16))
        );
        assert_eq!(
            c.next_deadline(Duration::from_millis(595)),
            Some(Duration::from_millis(600))
        );
        c.prune(Duration::from_millis(600));
        assert!(!c.needs_frame());
    }

    #[test]
    fn continuous_until_cleared() {
        let mut c = AnimationClock::default();
        c.set(7, Animation::Continuous);
        c.prune(Duration::from_secs(999));
        assert!(c.needs_frame());
        c.clear(7);
        assert!(!c.needs_frame());
    }
}
