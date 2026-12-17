//! Janelas: click behaviour, unpinned apps, running indicator, previews, the wheel over an
//! app and the gear at the end of the Dock.

use super::super::mapping::{idx, pick};
use super::super::ui::Settings;
use crate::config::{Config, IndicatorStyle, MinimizeEffect};

const INDICATOR_STYLES: [IndicatorStyle; 2] = [IndicatorStyle::Dot, IndicatorStyle::Line];
const MINIMIZE_EFFECTS: [MinimizeEffect; 2] = [MinimizeEffect::None, MinimizeEffect::Scale];

#[derive(Debug, Clone, PartialEq)]
pub struct WindowsPage {
    pub show_running: bool,
    pub click_minimizes: bool,
    pub show_unpinned: bool,
    pub pinned_separator: bool,
    /// 0 dot, 1 line; "off" is `show_running == false`.
    pub indicator_style: i32,
    pub previews_enabled: bool,
    /// Milliseconds, 200..=800.
    pub preview_delay: f32,
    pub wheel_cycle: bool,
    pub show_settings_button: bool,
    /// 0 Nenhum, 1 Escala.
    pub minimize_effect: i32,
    pub minimized_section: bool,
}

impl WindowsPage {
    pub fn from_config(c: &Config) -> Self {
        Self {
            show_running: c.indicators.show_running,
            click_minimizes: c.windows.click_minimizes,
            show_unpinned: c.windows.show_unpinned,
            pinned_separator: c.windows.pinned_separator,
            indicator_style: idx(&INDICATOR_STYLES, c.indicators.style),
            previews_enabled: c.windows.previews_enabled,
            preview_delay: c.windows.preview_delay_ms as f32,
            wheel_cycle: c.windows.wheel_cycles_windows,
            show_settings_button: c.system_items.settings,
            minimize_effect: idx(&MINIMIZE_EFFECTS, c.windows.minimize_effect),
            minimized_section: c.windows.minimized_section,
        }
    }

    pub fn apply(&self, c: &mut Config) {
        c.indicators.show_running = self.show_running;
        c.windows.click_minimizes = self.click_minimizes;
        c.windows.show_unpinned = self.show_unpinned;
        c.windows.pinned_separator = self.pinned_separator;
        c.indicators.style = pick(&INDICATOR_STYLES, self.indicator_style, c.indicators.style);
        c.windows.previews_enabled = self.previews_enabled;
        // NaN/negative saturate to 0 and `sanitize` lifts them to the 200 ms floor.
        c.windows.preview_delay_ms = self.preview_delay.round() as u32;
        c.windows.wheel_cycles_windows = self.wheel_cycle;
        c.system_items.settings = self.show_settings_button;
        c.windows.minimize_effect = pick(
            &MINIMIZE_EFFECTS,
            self.minimize_effect,
            c.windows.minimize_effect,
        );
        c.windows.minimized_section = self.minimized_section;
    }

    pub(crate) fn read(s: &Settings) -> Self {
        Self {
            show_running: s.get_show_running(),
            click_minimizes: s.get_click_minimizes(),
            show_unpinned: s.get_show_unpinned(),
            pinned_separator: s.get_pinned_separator(),
            indicator_style: s.get_indicator_style(),
            previews_enabled: s.get_previews_enabled(),
            preview_delay: s.get_preview_delay(),
            wheel_cycle: s.get_wheel_cycle(),
            show_settings_button: s.get_show_settings_button(),
            minimize_effect: s.get_minimize_effect(),
            minimized_section: s.get_minimized_section(),
        }
    }

    pub(crate) fn write(&self, s: &Settings) {
        s.set_show_running(self.show_running);
        s.set_click_minimizes(self.click_minimizes);
        s.set_show_unpinned(self.show_unpinned);
        s.set_pinned_separator(self.pinned_separator);
        s.set_indicator_style(self.indicator_style);
        s.set_previews_enabled(self.previews_enabled);
        s.set_preview_delay(self.preview_delay);
        s.set_wheel_cycle(self.wheel_cycle);
        s.set_show_settings_button(self.show_settings_button);
        s.set_minimize_effect(self.minimize_effect);
        s.set_minimized_section(self.minimized_section);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::UiState;
    use super::*;

    #[test]
    fn windows_page_roundtrips_and_clamps_delay() {
        let base = Config::default();
        let mut c = base.clone();
        c.windows.click_minimizes = false;
        c.windows.show_unpinned = false;
        c.windows.pinned_separator = true;
        c.windows.previews_enabled = false;
        c.windows.preview_delay_ms = 650;
        c.indicators.style = IndicatorStyle::Line;
        c.system_items.task_view = true;
        c.windows.minimize_effect = MinimizeEffect::None;
        c.windows.minimized_section = true;
        let s = UiState::from_config(&c);
        assert_eq!(s.windows.indicator_style, 1);
        assert_eq!(s.windows.minimize_effect, 0);
        let out = s.apply(&base);
        assert_eq!(out.windows, c.windows);
        assert_eq!(out.indicators, c.indicators);
        assert!(out.system_items.task_view);
        for (ui, stored) in [(5.0, 200), (900.0, 800), (f32::NAN, 200), (437.0, 437)] {
            let mut s = UiState::from_config(&base);
            s.windows.preview_delay = ui;
            assert_eq!(s.apply(&base).windows.preview_delay_ms, stored, "{ui}");
        }
    }
}
