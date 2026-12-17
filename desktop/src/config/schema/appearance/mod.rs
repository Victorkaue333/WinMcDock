//! `appearance`: dock theme, preset, theme, colours and corners (Aparência page).

use std::fmt;

use serde::{Deserialize, Serialize};

use super::lenient;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Preset {
    #[default]
    ModernGlass,
    ClassicFrosted,
    Minimal,
    Solid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    Dark,
    Light,
    #[default]
    System,
}

/// Named Dock theme (gallery in Aparência). `Standard` is the material `Preset` in the light or
/// dark `Theme`, as before themes existed; the others fix their own colours and backing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DockTheme {
    #[default]
    Standard,
    Dew,
    Slate,
    Halo,
    Amber,
    Linen,
    Mist,
    /// Especiais.
    Dusk,
    Solstice,
}

impl DockTheme {
    /// Gallery order: `Standard`, the regular themes, then the Especiais.
    pub const ALL: [Self; 9] = [
        Self::Standard,
        Self::Dew,
        Self::Slate,
        Self::Halo,
        Self::Amber,
        Self::Linen,
        Self::Mist,
        Self::Dusk,
        Self::Solstice,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CornerRadiusMode {
    /// Radius = half the dock height.
    #[default]
    Capsule,
    /// Uses `Appearance::corner_radius`.
    Fixed,
}

/// sRGB color with straight alpha, persisted as `#RRGGBBAA`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl TryFrom<String> for Rgba {
    type Error = String;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        let hex = s
            .strip_prefix('#')
            .filter(|h| h.len() == 8 && h.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or_else(|| format!("expected #RRGGBBAA, got {s:?}"))?;
        let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|e| e.to_string());
        Ok(Self {
            r: byte(0)?,
            g: byte(2)?,
            b: byte(4)?,
            a: byte(6)?,
        })
    }
}

impl From<Rgba> for String {
    fn from(c: Rgba) -> Self {
        c.to_string()
    }
}

impl fmt::Display for Rgba {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "#{:02X}{:02X}{:02X}{:02X}",
            self.r, self.g, self.b, self.a
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    #[serde(deserialize_with = "lenient")]
    pub dock_theme: DockTheme,
    #[serde(deserialize_with = "lenient")]
    pub preset: Preset,
    #[serde(deserialize_with = "lenient")]
    pub theme: Theme,
    /// `None` = brand accent (#0088F5), resolved by presentation.
    #[serde(deserialize_with = "lenient")]
    pub accent: Option<Rgba>,
    /// `None` = theme background, resolved by presentation.
    #[serde(deserialize_with = "lenient")]
    pub background: Option<Rgba>,
    /// Whole-dock opacity multiplier, 0..=1.
    pub opacity: f32,
    #[serde(deserialize_with = "lenient")]
    pub corner_radius_mode: CornerRadiusMode,
    /// DIP; used when `corner_radius_mode` is `Fixed`.
    pub corner_radius: f32,
    /// Outline on/off over the dock theme; `None` = the theme's own choice.
    #[serde(deserialize_with = "lenient")]
    pub border: Option<bool>,
    /// Outer glow on/off over the dock theme; `None` = the theme's own choice.
    #[serde(deserialize_with = "lenient")]
    pub glow: Option<bool>,
    /// Read-only legacy flag (never written): `true` becomes `glow = Some(true)` in `sanitize`.
    #[serde(skip_serializing)]
    pub border_glow: bool,
}

impl Appearance {
    /// "Restaurar" of "Personalizar este tema": drops every override, keeps theme and preset.
    pub fn reset_overrides(&mut self) {
        let d = Self::default();
        *self = Self {
            dock_theme: self.dock_theme,
            preset: self.preset,
            theme: self.theme,
            ..d
        };
    }
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            dock_theme: DockTheme::default(),
            preset: Preset::default(),
            theme: Theme::default(),
            accent: None,
            background: None,
            opacity: 1.0,
            corner_radius_mode: CornerRadiusMode::default(),
            corner_radius: 22.0,
            border: None,
            glow: None,
            border_glow: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;

    #[test]
    fn rgba_roundtrip_and_validation() {
        let c = Rgba::try_from("#0088f5ff".to_owned()).unwrap();
        assert_eq!(
            c,
            Rgba {
                r: 0,
                g: 0x88,
                b: 0xF5,
                a: 0xFF
            }
        );
        assert_eq!(c.to_string(), "#0088F5FF");
        for bad in ["0088F5FF", "#0088F5", "#0088F5FG", "#0088F5FF00", "#ééééé"] {
            assert!(Rgba::try_from(bad.to_owned()).is_err(), "{bad}");
        }
    }
}
