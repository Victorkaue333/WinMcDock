//! `monitors`: which monitor shows the Dock (Monitores page).

use serde::{Deserialize, Serialize};

use super::lenient;

/// Which monitor shows the Dock. A chosen monitor that is not connected falls back to the
/// primary at runtime; the choice is kept for when it comes back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MonitorTarget {
    /// One Dock per monitor; with a single monitor it is the same as `Primary`.
    #[default]
    All,
    Primary,
    /// `MonitorId` of the platform (hash of the Windows device name, e.g. `\\.\DISPLAY2`).
    Monitor(u64),
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Monitors {
    #[serde(deserialize_with = "lenient")]
    pub target: MonitorTarget,
}

#[cfg(test)]
mod tests {
    use super::super::*;

    #[test]
    fn monitor_target_roundtrips_and_falls_back() {
        assert_eq!(Config::default().monitors.target, MonitorTarget::All);
        let mut c = Config::default();
        c.monitors.target = MonitorTarget::Monitor(u64::MAX);
        let back: Config = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back.monitors.target, MonitorTarget::Monitor(u64::MAX));
        let bad: Config = serde_json::from_str(r#"{ "monitors": { "target": 7 } }"#).unwrap();
        assert_eq!(bad.monitors.target, MonitorTarget::All);
        let primary: Config =
            serde_json::from_str(r#"{ "monitors": { "target": "primary" } }"#).unwrap();
        assert_eq!(primary.monitors.target, MonitorTarget::Primary);
    }
}
