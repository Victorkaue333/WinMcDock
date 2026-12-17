//! `island`: the media pill (RF-033).

use serde::{Deserialize, Serialize};

/// Media pill at the top centre of the primary monitor (RF-033).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Island {
    pub enabled: bool,
    /// Shows what is playing (GSMTC). With nothing else to show, `false` hides the pill.
    pub show_media: bool,
    /// Keeps the bare pill on screen with nothing playing and no notice.
    pub always_show: bool,
    /// Shows new notifications for ~3 s and the recent-notices part of the card (PoC-11).
    pub show_notifications: bool,
    /// Shows which apps are using the microphone: a 4 s line, then a dot while it lasts.
    pub show_mic: bool,
}

impl Default for Island {
    fn default() -> Self {
        Self {
            enabled: true,
            show_media: true,
            always_show: false,
            show_notifications: true,
            show_mic: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;

    #[test]
    fn island_defaults_on_and_survives_old_files() {
        let old: Config = serde_json::from_str(r#"{ "behavior": { "show_dock": true } }"#).unwrap();
        assert_eq!(old.island, Island::default());
        assert!(old.island.enabled && old.island.show_media);
        let partial: Config =
            serde_json::from_str(r#"{ "island": { "show_media": false } }"#).unwrap();
        assert!(partial.island.enabled && !partial.island.show_media);
        assert!(!partial.island.always_show && partial.island.show_notifications);
        assert!(partial.island.show_mic);
        let bad: Config = serde_json::from_str(r#"{ "island": "off" }"#).unwrap();
        assert_eq!(bad.island, Island::default());
    }
}
