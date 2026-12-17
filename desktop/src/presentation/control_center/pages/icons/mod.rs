//! Ícones: icon style.

use super::super::mapping::{idx, pick};
use super::super::ui::Settings;
use crate::config::{Config, IconStyle};

pub(crate) const ICON_STYLES: [IconStyle; 2] = [IconStyle::Native, IconStyle::Rounded];

#[derive(Debug, Clone, PartialEq)]
pub struct IconsPage {
    pub icon_style: i32,
}

impl IconsPage {
    pub fn from_config(c: &Config) -> Self {
        Self {
            icon_style: idx(&ICON_STYLES, c.icons.style),
        }
    }

    pub fn apply(&self, c: &mut Config) {
        c.icons.style = pick(&ICON_STYLES, self.icon_style, c.icons.style);
    }

    pub(crate) fn read(s: &Settings) -> Self {
        Self {
            icon_style: s.get_icon_style(),
        }
    }

    pub(crate) fn write(&self, s: &Settings) {
        s.set_icon_style(self.icon_style);
    }
}
