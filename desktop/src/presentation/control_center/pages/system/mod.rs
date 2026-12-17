//! Sistema: Dock visibility, Show Desktop button, "barra principal" and the capability list
//! with its translated reasons. "Desligar a WinMcDock" goes through the window-wide hooks.

use super::super::ui::Settings;
use crate::config::Config;

#[derive(Debug, Clone, PartialEq)]
pub struct SystemPage {
    pub show_dock: bool,
    pub show_desktop_button: bool,
    pub primary_bar: bool,
}

impl SystemPage {
    pub fn from_config(c: &Config) -> Self {
        Self {
            show_dock: c.behavior.show_dock,
            show_desktop_button: c.behavior.show_desktop_button,
            primary_bar: c.behavior.hide_native_taskbar,
        }
    }

    pub fn apply(&self, c: &mut Config) {
        c.behavior.show_dock = self.show_dock;
        c.behavior.show_desktop_button = self.show_desktop_button;
        c.behavior.hide_native_taskbar = self.primary_bar;
    }

    pub(crate) fn read(s: &Settings) -> Self {
        Self {
            show_dock: s.get_show_dock(),
            show_desktop_button: s.get_show_desktop_button(),
            primary_bar: s.get_primary_bar(),
        }
    }

    pub(crate) fn write(&self, s: &Settings) {
        s.set_show_dock(self.show_dock);
        s.set_show_desktop_button(self.show_desktop_button);
        s.set_primary_bar(self.primary_bar);
    }
}

/// Capability reason as a code the UI translates (`system.slint`, `reason-texts`); the raw
/// English text stays in the log. 0 = no reason, `REASON_OTHER` = not known here.
pub fn reason_code(reason: &str) -> i32 {
    match reason {
        "" => 0,
        "layered window: tinted fallback" | "tint only, no blur radius" => 1,
        "requires Windows 11 22H2" => 2,
        "unknown Windows build" => 3,
        "foreground rules" => 4,
        "not in this version" | "not implemented" => 5,
        "no public API (PoC-14)" => 6,
        "no audio output device" => 7,
        "no public API; open ms-settings:sound" => 8,
        "network list manager unavailable" => 9,
        "power status unavailable" => 10,
        "no battery" => 11,
        "battery status unknown" => 12,
        "not provided by the platform"
        | "platform adapter not wired"
        | "capability probe failed" => 13,
        "system flyout via Win+B; icons not listed (PoC-14)" => 15,
        "no capture device" => 16,
        "undocumented API (ADR-021); falls back to Sound settings" => 17,
        "no Wi-Fi adapter" => 18,
        "no Bluetooth radio" => 19,
        "radio API unavailable" => 20,
        _ => REASON_OTHER,
    }
}

pub const REASON_OTHER: i32 = 14;

#[cfg(test)]
mod tests {
    use super::*;

    /// Every reason literal the Windows probe can emit has its own translated text.
    #[test]
    fn probe_reasons_are_all_translated() {
        let src = include_str!("../../../../platform/windows/probe/mod.rs");
        let mut seen = 0;
        for marker in ["Degraded(\"", "Unavailable(\""] {
            for part in src.split(marker).skip(1) {
                let reason = part.split('"').next().unwrap_or_default();
                assert_ne!(reason_code(reason), REASON_OTHER, "untranslated: {reason}");
                seen += 1;
            }
        }
        assert!(seen >= 10, "probe/mod.rs reasons not found ({seen})");
        assert_eq!(reason_code("something new"), REASON_OTHER);
        assert_eq!(reason_code(""), 0);
    }
}
