//! Config schema v1: only the user's choices. Visual tokens and palettes live in
//! `presentation`/`ui`. Every field has a default, so older or partial files load.
//! Sizes are in DIP; ranges and working values follow DESIGN §4.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use tracing::warn;

use crate::core::PinnedApp;

mod accessibility;
mod animations;
mod appearance;
mod behavior;
mod control_center;
mod icons;
mod indicators;
mod island;
mod layout;
mod magnification;
mod monitors;
mod system_items;
mod updates;
mod windows;

pub use accessibility::*;
pub use animations::*;
pub use appearance::*;
pub use behavior::*;
pub use control_center::*;
pub use icons::*;
pub use indicators::*;
pub use island::*;
pub use layout::*;
pub use magnification::*;
pub use monitors::*;
pub use system_items::*;
pub use updates::*;
pub use windows::*;

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub schema_version: u32,
    #[serde(deserialize_with = "lenient")]
    pub language: Language,
    #[serde(deserialize_with = "lenient")]
    pub appearance: Appearance,
    #[serde(deserialize_with = "lenient")]
    pub layout: Layout,
    #[serde(deserialize_with = "lenient")]
    pub icons: Icons,
    #[serde(deserialize_with = "lenient")]
    pub magnification: Magnification,
    #[serde(deserialize_with = "lenient")]
    pub indicators: Indicators,
    #[serde(deserialize_with = "lenient")]
    pub animations: Animations,
    #[serde(deserialize_with = "lenient")]
    pub behavior: Behavior,
    #[serde(deserialize_with = "lenient")]
    pub control_center: ControlCenter,
    #[serde(deserialize_with = "lenient")]
    pub island: Island,
    #[serde(deserialize_with = "lenient")]
    pub windows: Windows,
    #[serde(deserialize_with = "lenient")]
    pub system_items: SystemItems,
    #[serde(deserialize_with = "lenient")]
    pub updates: Updates,
    #[serde(deserialize_with = "lenient")]
    pub monitors: Monitors,
    #[serde(deserialize_with = "lenient")]
    pub accessibility: Accessibility,
    #[serde(deserialize_with = "lenient_vec")]
    pub pinned: Vec<PinnedApp>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            language: Language::default(),
            appearance: Appearance::default(),
            layout: Layout::default(),
            icons: Icons::default(),
            magnification: Magnification::default(),
            indicators: Indicators::default(),
            animations: Animations::default(),
            behavior: Behavior::default(),
            control_center: ControlCenter::default(),
            island: Island::default(),
            windows: Windows::default(),
            system_items: SystemItems::default(),
            updates: Updates::default(),
            monitors: Monitors::default(),
            accessibility: Accessibility::default(),
            pinned: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    System,
    PtBr,
    En,
}

impl Config {
    /// Clamps every out-of-range value into its allowed range (never fails) and logs
    /// a warning per adjusted field. Returns the names of the adjusted fields.
    pub fn sanitize(&mut self) -> Vec<&'static str> {
        let mut fixed = Vec::new();
        let mut clamp = |name: &'static str, v: &mut f32, min: f32, max: f32, default: f32| {
            let next = if v.is_finite() {
                v.clamp(min, max)
            } else {
                default
            };
            if next != *v {
                warn!(
                    field = name,
                    from = *v,
                    to = next,
                    "config value out of range"
                );
                *v = next;
                fixed.push(name);
            }
        };

        // Legacy flag from before dock themes: only "on" carries over, "off" must not mask a themed glow.
        if std::mem::take(&mut self.appearance.border_glow) {
            self.appearance.glow.get_or_insert(true);
        }
        let (a, l, m) = (
            Appearance::default(),
            Layout::default(),
            Magnification::default(),
        );
        clamp(
            "appearance.opacity",
            &mut self.appearance.opacity,
            0.0,
            1.0,
            a.opacity,
        );
        clamp(
            "appearance.corner_radius",
            &mut self.appearance.corner_radius,
            20.0,
            24.0,
            a.corner_radius,
        );
        clamp(
            "layout.icon_size",
            &mut self.layout.icon_size,
            Layout::ICON_SIZE.0,
            Layout::ICON_SIZE.1,
            l.icon_size,
        );
        // "Folga da barra": `Layout::BAR_PADDING` above and below the icons.
        clamp(
            "layout.dock_height",
            &mut self.layout.dock_height,
            self.layout.icon_size + 2.0 * Layout::BAR_PADDING.0,
            self.layout.icon_size + 2.0 * Layout::BAR_PADDING.1,
            l.dock_height,
        );
        clamp(
            "layout.icon_spacing",
            &mut self.layout.icon_spacing,
            Layout::ICON_SPACING.0,
            Layout::ICON_SPACING.1,
            l.icon_spacing,
        );
        clamp(
            "layout.padding",
            &mut self.layout.padding,
            10.0,
            14.0,
            l.padding,
        );
        clamp(
            "layout.bottom_margin",
            &mut self.layout.bottom_margin,
            Layout::BOTTOM_MARGIN.0,
            Layout::BOTTOM_MARGIN.1,
            l.bottom_margin,
        );
        clamp(
            "magnification.max_scale",
            &mut self.magnification.max_scale,
            1.0,
            2.0,
            m.max_scale,
        );
        clamp(
            "magnification.influence_radius",
            &mut self.magnification.influence_radius,
            1.0,
            5.0,
            m.influence_radius,
        );
        if let Some(size) = &mut self.control_center.window_size {
            let (d, min) = (
                ControlCenter::DEFAULT_WINDOW_SIZE,
                ControlCenter::MIN_WINDOW_SIZE,
            );
            clamp(
                "control_center.window_size.width",
                &mut size.width,
                min.width,
                f32::MAX,
                d.width,
            );
            clamp(
                "control_center.window_size.height",
                &mut size.height,
                min.height,
                f32::MAX,
                d.height,
            );
        }
        let delay = &mut self.windows.preview_delay_ms;
        let next = (*delay).clamp(200, 800);
        if next != *delay {
            warn!(
                field = "windows.preview_delay_ms",
                from = *delay,
                to = next,
                "config value out of range"
            );
            *delay = next;
            fixed.push("windows.preview_delay_ms");
        }
        self.behavior.clamp_delays(&mut fixed);
        fixed
    }
}

/// Deserializes a field, falling back to its default (with a warning) when the stored
/// value has the wrong shape, so one bad field never discards the whole file.
fn lenient<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + Default,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(T::deserialize(value).unwrap_or_else(|e| {
        warn!(error = %e, "invalid config value, using default");
        T::default()
    }))
}

/// Like [`lenient`] but per element: one malformed pin must not drop the others.
fn lenient_vec<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    let serde_json::Value::Array(items) = value else {
        warn!("config list is not an array, using empty list");
        return Ok(Vec::new());
    };
    Ok(items
        .into_iter()
        .filter_map(|item| {
            T::deserialize(item)
                .map_err(|e| warn!(error = %e, "dropping invalid config list entry"))
                .ok()
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_object_gives_defaults() {
        let c: Config = serde_json::from_str("{}").unwrap();
        assert_eq!(c, Config::default());
        assert_eq!(c.appearance.theme, Theme::System);
        assert_eq!(c.language, Language::System);
        assert_eq!(c.appearance.corner_radius_mode, CornerRadiusMode::Capsule);
        assert!(!c.updates.check_on_start);
    }

    #[test]
    fn bad_fields_fall_back_individually() {
        let json = r##"{
            "appearance": { "preset": "nope", "theme": "dark", "background": "red", "accent": "#11223344" },
            "layout": { "icon_size": "big" },
            "control_center": { "last_page": "audio", "window_size": 5 },
            "pinned": [
                { "app_id": "C:\\A.exe", "display_name": "A", "target": { "kind": "executable", "path": "C:\\A.exe" } },
                { "app_id": 42 },
                { "app_id": "b!App", "display_name": "B", "target": { "kind": "app_user_model_id", "id": "b!App" } }
            ]
        }"##;
        let c: Config = serde_json::from_str(json).unwrap();
        assert_eq!(c.appearance.preset, Preset::ModernGlass);
        assert_eq!(c.appearance.theme, Theme::Dark);
        assert_eq!(c.appearance.background, None);
        assert_eq!(
            c.appearance.accent.map(|a| a.to_string()).as_deref(),
            Some("#11223344")
        );
        // A wrongly typed number resets its whole section (section default is correct).
        assert_eq!(c.layout, Layout::default());
        assert_eq!(c.control_center.last_page.as_deref(), Some("audio"));
        assert_eq!(c.control_center.window_size, None);
        let names: Vec<&str> = c.pinned.iter().map(|p| p.display_name.as_str()).collect();
        assert_eq!(names, ["A", "B"]);
        assert_eq!(c.pinned[0].app_id.as_str(), "C:\\A.exe");
    }

    /// A file written before Dock themes: no `dock_theme`/`border`/`glow`, legacy `border_glow`.
    #[test]
    fn config_from_before_dock_themes_loads_as_standard() {
        let old = r##"{
            "schema_version": 1,
            "appearance": { "preset": "solid", "theme": "light", "accent": null, "background": null,
                "opacity": 0.8, "corner_radius_mode": "capsule", "corner_radius": 22.0, "border_glow": false }
        }"##;
        let c = crate::config::migrate(serde_json::from_str(old).unwrap());
        assert_eq!(c.appearance.dock_theme, DockTheme::Standard);
        assert_eq!(
            (c.appearance.preset, c.appearance.theme),
            (Preset::Solid, Theme::Light)
        );
        assert_eq!((c.appearance.border, c.appearance.glow), (None, None));
        assert_eq!(c.appearance.opacity, 0.8);

        // Only "on" carries over, as an explicit glow; the legacy key is never written back.
        let lit = old.replace("\"border_glow\": false", "\"border_glow\": true");
        let c = crate::config::migrate(serde_json::from_str(&lit).unwrap());
        assert_eq!(c.appearance.glow, Some(true));
        let saved = serde_json::to_string(&c).unwrap();
        assert!(!saved.contains("border_glow"), "{saved}");
        assert!(saved.contains("\"dock_theme\":\"standard\""), "{saved}");

        let unknown = old.replace("\"preset\"", "\"dock_theme\": \"nope\", \"preset\"");
        let c = crate::config::migrate(serde_json::from_str(&unknown).unwrap());
        assert_eq!(c.appearance.dock_theme, DockTheme::Standard);
        assert_eq!(c.appearance.preset, Preset::Solid);
    }

    #[test]
    fn sanitize_clamps_and_reports() {
        let mut c = Config::default();
        assert!(c.sanitize().is_empty());
        c.layout.icon_size = 500.0;
        c.layout.dock_height = -3.0;
        c.magnification.max_scale = 0.2;
        c.magnification.influence_radius = f32::NAN;
        c.appearance.opacity = 1.5;
        c.control_center.window_size = Some(DipSize {
            width: 100.0,
            height: 2000.0,
        });
        let fixed = c.sanitize();
        assert_eq!(fixed.len(), 6);
        assert_eq!(c.layout.icon_size, 64.0);
        // Bar padding floor (2 DIP) around the clamped 64 DIP icons.
        assert_eq!(c.layout.dock_height, 68.0);
        assert_eq!(c.magnification.max_scale, 1.0);
        assert_eq!(c.magnification.influence_radius, 2.5);
        assert_eq!(c.appearance.opacity, 1.0);
        assert_eq!(
            c.control_center.window_size,
            Some(DipSize {
                width: 640.0,
                height: 2000.0
            })
        );
        assert!(c.sanitize().is_empty());
    }

    /// Every section with non-default values, in the shape the store writes: loading and
    /// saving it again must give the same bytes (the format is a contract with old files).
    #[test]
    fn full_config_roundtrips_byte_identical() {
        let text = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/src/config/schema/full_config.json"
        ));
        let c: Config = serde_json::from_str(text).unwrap();
        assert_ne!(c, Config::default());
        let mut out = serde_json::to_string_pretty(&c).unwrap();
        out.push('\n');
        assert_eq!(out, text.replace("\r\n", "\n"));
    }
}
