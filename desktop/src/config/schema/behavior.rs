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
}

impl Default for Behavior {
    fn default() -> Self {
        Self {
            autostart: false,
            show_dock: true,
            show_desktop_button: true,
            hide_native_taskbar: true,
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
}
