//! `animations`: launch animation and reduced motion (Animações page).

use serde::{Deserialize, Serialize};

use super::lenient;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReduceMotion {
    #[default]
    FollowSystem,
    On,
    Off,
}

/// "Ao abrir um app": what the icon does while the app starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LaunchStyle {
    #[default]
    Bounce,
    Pulse,
    Shake,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Animations {
    /// Launch animation on ("Nenhuma" when off); `launch_style` picks it. Name kept from v1.
    pub launch_bounce: bool,
    #[serde(deserialize_with = "lenient")]
    pub launch_style: LaunchStyle,
    #[serde(deserialize_with = "lenient")]
    pub reduce_motion: ReduceMotion,
}

impl Default for Animations {
    fn default() -> Self {
        Self {
            launch_bounce: true,
            launch_style: LaunchStyle::default(),
            reduce_motion: ReduceMotion::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;

    #[test]
    fn motion_choices_migrate_from_v1_files() {
        // v1: magnification on/off and launch bounce on/off only.
        let off: Config = serde_json::from_str(
            r#"{ "magnification": { "enabled": false, "max_scale": 1.4 },
                 "animations": { "launch_bounce": false } }"#,
        )
        .unwrap();
        assert!(!off.magnification.enabled && !off.animations.launch_bounce);
        assert_eq!(off.magnification.max_scale, 1.4);
        let on: Config = serde_json::from_str(
            r#"{ "magnification": { "enabled": true }, "animations": { "launch_bounce": true } }"#,
        )
        .unwrap();
        assert_eq!(on.magnification.style, MagnifyStyle::Lens);
        assert_eq!(on.animations.launch_style, LaunchStyle::Bounce);
        assert!(on.windows.wheel_cycles_windows && on.system_items.settings);
        let new: Config = serde_json::from_str(
            r#"{ "magnification": { "style": "grow" }, "animations": { "launch_style": "shake" } }"#,
        )
        .unwrap();
        assert_eq!(new.magnification.style, MagnifyStyle::Grow);
        assert_eq!(new.animations.launch_style, LaunchStyle::Shake);
        let bad: Config =
            serde_json::from_str(r#"{ "magnification": { "enabled": true, "style": "zoom" } }"#)
                .unwrap();
        assert!(bad.magnification.enabled);
        assert_eq!(bad.magnification.style, MagnifyStyle::Lens);
    }
}
