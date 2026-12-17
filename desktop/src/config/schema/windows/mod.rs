//! `windows`: open-window handling (Janelas page).

use serde::{Deserialize, Serialize};

/// Janelas page: how the Dock shows and handles open windows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Windows {
    /// Click on the app whose only window is in front minimizes it (taskbar). Off: it stays focused.
    pub click_minimizes: bool,
    /// Running apps that are not pinned get their own items after the pins.
    pub show_unpinned: bool,
    /// Divider between the pins and the running unpinned apps (off: maintainer asked).
    pub pinned_separator: bool,
    /// Window thumbnails on hover (RF-019).
    pub previews_enabled: bool,
    /// Hover time before the preview opens, 200..=800 ms.
    pub preview_delay_ms: u32,
    /// "Roda sobre um app": the wheel over an app with several windows brings the next one forward.
    pub wheel_cycles_windows: bool,
    /// Effect when the Dock minimizes or restores a window (PoC-22).
    pub minimize_effect: MinimizeEffect,
    /// Minimized windows get their own items before the Lixeira (macOS opt-in, off).
    pub minimized_section: bool,
}

/// "Efeito ao minimizar" on the Janelas page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MinimizeEffect {
    /// Windows' own animation only.
    None,
    /// The window shrinks into its Dock icon and grows back out of it.
    #[default]
    Scale,
}

impl Default for Windows {
    fn default() -> Self {
        Self {
            click_minimizes: true,
            show_unpinned: true,
            pinned_separator: false,
            previews_enabled: true,
            preview_delay_ms: 400,
            wheel_cycles_windows: true,
            minimize_effect: MinimizeEffect::Scale,
            minimized_section: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;

    #[test]
    fn windows_defaults_partial_files_and_delay_clamp() {
        let old: Config =
            serde_json::from_str(r#"{ "indicators": { "show_running": false } }"#).unwrap();
        assert_eq!(old.windows, Windows::default());
        assert_eq!(old.indicators.style, IndicatorStyle::Dot);
        let w = Windows::default();
        assert!(w.click_minimizes && w.show_unpinned && !w.pinned_separator && w.previews_enabled);
        assert_eq!(w.preview_delay_ms, 400);
        let mut c: Config = serde_json::from_str(
            r#"{ "windows": { "click_minimizes": false, "preview_delay_ms": 5000 },
                 "indicators": { "style": "line" } }"#,
        )
        .unwrap();
        assert!(!c.windows.click_minimizes && c.windows.show_unpinned);
        assert_eq!(c.indicators.style, IndicatorStyle::Line);
        assert_eq!(c.sanitize(), ["windows.preview_delay_ms"]);
        assert_eq!(c.windows.preview_delay_ms, 800);
        let bad: Config = serde_json::from_str(r#"{ "indicators": { "style": "star" } }"#).unwrap();
        assert_eq!(bad.indicators, Indicators::default());
    }

    #[test]
    fn minimize_settings_default_to_scale_without_section() {
        let w = Windows::default();
        assert_eq!(w.minimize_effect, MinimizeEffect::Scale);
        assert!(!w.minimized_section);
        let c: Config = serde_json::from_str(
            r#"{ "windows": { "minimize_effect": "none", "minimized_section": true } }"#,
        )
        .unwrap();
        assert_eq!(c.windows.minimize_effect, MinimizeEffect::None);
        assert!(c.windows.minimized_section && c.windows.click_minimizes);
    }
}
