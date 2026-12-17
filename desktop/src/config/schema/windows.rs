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
}
