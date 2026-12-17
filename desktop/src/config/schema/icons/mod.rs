//! `icons`: icon style (Ícones page).

use serde::{Deserialize, Serialize};

use super::lenient;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IconStyle {
    Native,
    #[default]
    Rounded,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Icons {
    #[serde(deserialize_with = "lenient")]
    pub style: IconStyle,
}
