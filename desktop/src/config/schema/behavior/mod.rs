//! `behavior`: autostart, visibility and the "barra principal" (Geral and Sistema pages).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Behavior {
    pub autostart: bool,
    pub show_dock: bool,
    /// Show Desktop button after the clock (RF-025).
    pub show_desktop_button: bool,
    /// "Barra principal": hide the native taskbar and reserve the Dock's strip (RF-016, ADR-020).
    /// On by default (maintainer, 17/dez/2026); a file that says `false` keeps it off.
    pub hide_native_taskbar: bool,
    /// Slide the Dock out of view when the pointer leaves it; back when the pointer touches
    /// the bottom edge (RF-013). Its AppBar strip is not reserved meanwhile.
    pub auto_hide: bool,
    /// Rest on the bottom edge before the Dock comes back.
    pub auto_hide_show_delay_ms: u32,
    /// Time after the pointer leaves before the Dock slides away.
    pub auto_hide_hide_delay_ms: u32,
}

impl Behavior {
    pub const SHOW_DELAY_MS: (u32, u32) = (0, 1000);
    pub const HIDE_DELAY_MS: (u32, u32) = (0, 3000);

    /// Clamps the auto-hide delays (end of `Config::sanitize`).
    pub(super) fn clamp_delays(&mut self, fixed: &mut Vec<&'static str>) {
        for (field, value, (lo, hi)) in [
            (
                "behavior.auto_hide_show_delay_ms",
                &mut self.auto_hide_show_delay_ms,
                Self::SHOW_DELAY_MS,
            ),
            (
                "behavior.auto_hide_hide_delay_ms",
                &mut self.auto_hide_hide_delay_ms,
                Self::HIDE_DELAY_MS,
            ),
        ] {
            let next = (*value).clamp(lo, hi);
            if next != *value {
                tracing::warn!(field, from = *value, to = next, "config value out of range");
                *value = next;
                fixed.push(field);
            }
        }
    }
}

impl Default for Behavior {
    fn default() -> Self {
        Self {
            autostart: false,
            show_dock: true,
            show_desktop_button: true,
            hide_native_taskbar: true,
            auto_hide: false,
            auto_hide_show_delay_ms: 200,
            auto_hide_hide_delay_ms: 500,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Config;

    /// First run (no file) and files written before the default changed both hide the
    /// taskbar; only an explicit `false` keeps it.
    #[test]
    fn primary_bar_defaults_on_unless_the_file_says_false() {
        assert!(Config::default().behavior.hide_native_taskbar);
        for text in [
            r#"{}"#,
            r#"{ "behavior": {} }"#,
            r#"{ "behavior": { "autostart": true } }"#,
        ] {
            let c: Config = serde_json::from_str(text).unwrap();
            assert!(c.behavior.hide_native_taskbar, "{text}");
        }
        let off: Config =
            serde_json::from_str(r#"{ "behavior": { "hide_native_taskbar": false } }"#).unwrap();
        assert!(!off.behavior.hide_native_taskbar);
    }

    #[test]
    fn auto_hide_defaults_off_and_delays_are_clamped() {
        let c: Config = serde_json::from_str(r#"{ "behavior": {} }"#).unwrap();
        assert!(!c.behavior.auto_hide);
        assert_eq!(c.behavior.auto_hide_show_delay_ms, 200);
        assert_eq!(c.behavior.auto_hide_hide_delay_ms, 500);
        let mut c: Config = serde_json::from_str(
            r#"{ "behavior": { "auto_hide_show_delay_ms": 99999, "auto_hide_hide_delay_ms": 4000000000 } }"#,
        )
        .unwrap();
        let fixed = c.sanitize();
        assert!(fixed.contains(&"behavior.auto_hide_show_delay_ms"));
        assert!(fixed.contains(&"behavior.auto_hide_hide_delay_ms"));
        assert_eq!(c.behavior.auto_hide_show_delay_ms, 1000);
        assert_eq!(c.behavior.auto_hide_hide_delay_ms, 3000);
    }
}
