//! Now-playing media, independent of the OS source (GSMTC on Windows). Title and artist are
//! user data: `Debug` prints their lengths only, and they never go to logs.

use std::fmt;
use std::time::{Duration, SystemTime};

/// What the current media session is playing.
#[derive(Clone, PartialEq, Eq)]
pub struct MediaSnapshot {
    /// AUMID (or exe name) of the app that owns the session.
    pub app_id: String,
    pub title: String,
    pub artist: String,
    pub playing: bool,
    /// Position as of `position_at`; extrapolate with [`MediaSnapshot::position_now`].
    pub position: Duration,
    pub duration: Duration,
    /// When the source app last reported the timeline; `None` if it never did.
    pub position_at: Option<SystemTime>,
    pub has_thumbnail: bool,
}

impl MediaSnapshot {
    /// Position at `now`: advances with the clock while playing, clamped to the duration
    /// (when known). A clock that went backwards counts as no time elapsed.
    pub fn position_now(&self, now: SystemTime) -> Duration {
        let elapsed = match (self.playing, self.position_at) {
            (true, Some(at)) => now.duration_since(at).unwrap_or_default(),
            _ => Duration::ZERO,
        };
        let p = self.position + elapsed;
        if self.duration.is_zero() {
            p
        } else {
            p.min(self.duration)
        }
    }

    /// Same track (cover art is refetched only when this changes).
    pub fn same_track(&self, other: &Self) -> bool {
        self.app_id == other.app_id
            && self.title == other.title
            && self.artist == other.artist
            && self.has_thumbnail == other.has_thumbnail
    }
}

impl fmt::Debug for MediaSnapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MediaSnapshot")
            .field("app_id_len", &self.app_id.len())
            .field("title_len", &self.title.len())
            .field("artist_len", &self.artist.len())
            .field("playing", &self.playing)
            .field("position", &self.position)
            .field("duration", &self.duration)
            .field("position_at", &self.position_at.is_some())
            .field("has_thumbnail", &self.has_thumbnail)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(playing: bool, at: Option<SystemTime>) -> MediaSnapshot {
        MediaSnapshot {
            app_id: "app".into(),
            title: "secret title".into(),
            artist: "secret artist".into(),
            playing,
            position: Duration::from_secs(10),
            duration: Duration::from_secs(60),
            position_at: at,
            has_thumbnail: false,
        }
    }

    #[test]
    fn debug_hides_text() {
        let d = format!("{:?}", snap(true, None));
        assert!(!d.contains("secret"));
        assert!(d.contains("title_len: 12"));
    }

    #[test]
    fn position_extrapolates_only_while_playing() {
        let t0 = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let now = t0 + Duration::from_secs(5);
        assert_eq!(
            snap(true, Some(t0)).position_now(now),
            Duration::from_secs(15)
        );
        assert_eq!(
            snap(false, Some(t0)).position_now(now),
            Duration::from_secs(10)
        );
        assert_eq!(snap(true, None).position_now(now), Duration::from_secs(10));
        // Clamped to the duration; a clock that went backwards adds nothing.
        let late = t0 + Duration::from_secs(500);
        assert_eq!(
            snap(true, Some(t0)).position_now(late),
            Duration::from_secs(60)
        );
        assert_eq!(
            snap(true, Some(now)).position_now(t0),
            Duration::from_secs(10)
        );
        let mut live = snap(true, Some(t0));
        live.duration = Duration::ZERO;
        assert_eq!(live.position_now(late), Duration::from_secs(510));
    }

    #[test]
    fn same_track_ignores_playback_state() {
        let a = snap(true, None);
        let mut b = snap(false, Some(SystemTime::now()));
        assert!(a.same_track(&b));
        b.title = "other".into();
        assert!(!a.same_track(&b));
    }
}
