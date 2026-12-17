//! Geral: autostart and language. Its folder buttons and "Restaurar padrões" go through the
//! window-wide hooks in `control_center/mod.rs`.

use super::super::mapping::{idx, pick};
use super::super::ui::Settings;
use crate::config::{Config, Language};

pub(crate) const LANGUAGES: [Language; 3] = [Language::System, Language::PtBr, Language::En];

#[derive(Debug, Clone, PartialEq)]
pub struct GeneralPage {
    pub autostart: bool,
    pub language: i32,
}

impl GeneralPage {
    pub fn from_config(c: &Config) -> Self {
        Self {
            autostart: c.behavior.autostart,
            language: idx(&LANGUAGES, c.language),
        }
    }

    pub fn apply(&self, c: &mut Config) {
        c.behavior.autostart = self.autostart;
        c.language = pick(&LANGUAGES, self.language, c.language);
    }

    pub(crate) fn read(s: &Settings) -> Self {
        Self {
            autostart: s.get_autostart(),
            language: s.get_language(),
        }
    }

    pub(crate) fn write(&self, s: &Settings) {
        s.set_autostart(self.autostart);
        s.set_language(self.language);
    }
}
