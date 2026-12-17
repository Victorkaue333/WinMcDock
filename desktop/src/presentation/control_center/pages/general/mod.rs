//! Geral: autostart and language. Its folder buttons and "Restaurar padrões" go through the
//! window-wide hooks in `control_center/mod.rs`.

use super::super::mapping::{idx, pick};
use super::super::ui::Settings;
use crate::config::{Behavior, Config, DockHotkey, Language};

pub(crate) const LANGUAGES: [Language; 3] = [Language::System, Language::PtBr, Language::En];
/// Order of the "Atalho para focar a Dock" options (ADR-022).
pub(crate) const DOCK_HOTKEYS: [DockHotkey; 4] = [
    DockHotkey::Off,
    DockHotkey::WinShiftD,
    DockHotkey::CtrlAltD,
    DockHotkey::CtrlF3,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GeneralPage {
    pub autostart: bool,
    pub language: i32,
    /// Dock auto-hide (RF-013) and its delays in ms.
    pub auto_hide: bool,
    pub auto_hide_show_delay: f32,
    pub auto_hide_hide_delay: f32,
    /// Index in `DOCK_HOTKEYS`.
    pub dock_hotkey: i32,
}

impl GeneralPage {
    pub fn from_config(c: &Config) -> Self {
        Self {
            autostart: c.behavior.autostart,
            language: idx(&LANGUAGES, c.language),
            auto_hide: c.behavior.auto_hide,
            auto_hide_show_delay: c.behavior.auto_hide_show_delay_ms as f32,
            auto_hide_hide_delay: c.behavior.auto_hide_hide_delay_ms as f32,
            dock_hotkey: idx(&DOCK_HOTKEYS, c.accessibility.dock_hotkey),
        }
    }

    pub fn apply(&self, c: &mut Config) {
        c.behavior.autostart = self.autostart;
        c.language = pick(&LANGUAGES, self.language, c.language);
        c.accessibility.dock_hotkey =
            pick(&DOCK_HOTKEYS, self.dock_hotkey, c.accessibility.dock_hotkey);
        c.behavior.auto_hide = self.auto_hide;
        let (show, hide) = (Behavior::SHOW_DELAY_MS, Behavior::HIDE_DELAY_MS);
        c.behavior.auto_hide_show_delay_ms =
            (self.auto_hide_show_delay.max(0.0).round() as u32).clamp(show.0, show.1);
        c.behavior.auto_hide_hide_delay_ms =
            (self.auto_hide_hide_delay.max(0.0).round() as u32).clamp(hide.0, hide.1);
    }

    pub(crate) fn read(s: &Settings) -> Self {
        Self {
            autostart: s.get_autostart(),
            language: s.get_language(),
            auto_hide: s.get_auto_hide(),
            auto_hide_show_delay: s.get_auto_hide_show_delay(),
            auto_hide_hide_delay: s.get_auto_hide_hide_delay(),
            dock_hotkey: s.get_dock_hotkey(),
        }
    }

    pub(crate) fn write(&self, s: &Settings) {
        s.set_autostart(self.autostart);
        s.set_language(self.language);
        s.set_auto_hide(self.auto_hide);
        s.set_auto_hide_show_delay(self.auto_hide_show_delay);
        s.set_auto_hide_hide_delay(self.auto_hide_hide_delay);
        s.set_dock_hotkey(self.dock_hotkey);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dock_hotkey_round_trips_and_bad_index_keeps_the_value() {
        for (i, h) in DOCK_HOTKEYS.iter().enumerate() {
            let mut c = Config::default();
            c.accessibility.dock_hotkey = *h;
            let page = GeneralPage::from_config(&c);
            assert_eq!(page.dock_hotkey, i as i32);
            let mut back = Config::default();
            page.apply(&mut back);
            assert_eq!(back.accessibility.dock_hotkey, *h);
        }
        let mut c = Config::default();
        let mut page = GeneralPage::from_config(&c);
        page.dock_hotkey = 99;
        page.apply(&mut c);
        assert_eq!(c.accessibility.dock_hotkey, DockHotkey::WinShiftD);
    }

    #[test]
    fn auto_hide_round_trips_and_delays_stay_in_range() {
        let mut c = Config::default();
        c.behavior.auto_hide = true;
        c.behavior.auto_hide_show_delay_ms = 150;
        c.behavior.auto_hide_hide_delay_ms = 800;
        let page = GeneralPage::from_config(&c);
        let mut back = Config::default();
        page.apply(&mut back);
        assert_eq!(back.behavior, c.behavior);

        let mut wild = page.clone();
        wild.auto_hide_show_delay = -5.0;
        wild.auto_hide_hide_delay = 1.0e9;
        wild.apply(&mut back);
        assert_eq!(back.behavior.auto_hide_show_delay_ms, 0);
        assert_eq!(back.behavior.auto_hide_hide_delay_ms, 3000);
    }
}
