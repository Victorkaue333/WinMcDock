//! `magnification`: "Movimento" on hover (Animações page).

use serde::{Deserialize, Serialize};

use super::lenient;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Magnification {
    /// `false` = "Nenhum"; `style` picks the effect when on (v1 files map on→Lente).
    pub enabled: bool,
    #[serde(deserialize_with = "lenient")]
    pub style: MagnifyStyle,
    /// Scale of the icon under the cursor, 1.0..=2.0.
    pub max_scale: f32,
    /// Reach of the effect, in icon widths, 1.0..=5.0.
    pub influence_radius: f32,
}

impl Default for Magnification {
    fn default() -> Self {
        Self {
            enabled: true,
            style: MagnifyStyle::default(),
            max_scale: 1.6,
            influence_radius: 2.5,
        }
    }
}

/// "Movimento" on hover.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MagnifyStyle {
    /// "Lente": the icon and its neighbours grow and spread.
    #[default]
    Lens,
    /// "Crescer": only the icon under the pointer grows; neighbours stay put.
    Grow,
}
