//! `indicators`: the running-app mark (Aparência page, "Personalizar este tema").

use serde::{Deserialize, Serialize};

use super::lenient;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Indicators {
    pub show_running: bool,
    #[serde(deserialize_with = "lenient")]
    pub style: IndicatorStyle,
}

impl Default for Indicators {
    fn default() -> Self {
        Self {
            show_running: true,
            style: IndicatorStyle::default(),
        }
    }
}

/// Shape of the running-app mark under an icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IndicatorStyle {
    #[default]
    Dot,
    Line,
}
