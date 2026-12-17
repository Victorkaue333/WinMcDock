//! Sobre e atualizações: the opt-in check at start and the update buttons (ADR-019). The
//! update status itself arrives through `ControlCenter::set_update`.

use std::rc::Rc;

use slint::ComponentHandle;

use super::super::Shared;
use super::super::ui::{ControlCenterWindow, Settings};
use crate::config::Config;

#[derive(Debug, Clone, PartialEq)]
pub struct AboutPage {
    pub update_check_on_start: bool,
}

impl AboutPage {
    pub fn from_config(c: &Config) -> Self {
        Self {
            update_check_on_start: c.updates.check_on_start,
        }
    }

    pub fn apply(&self, c: &mut Config) {
        c.updates.check_on_start = self.update_check_on_start;
    }

    pub(crate) fn read(s: &Settings) -> Self {
        Self {
            update_check_on_start: s.get_update_check_on_start(),
        }
    }

    pub(crate) fn write(&self, s: &Settings) {
        s.set_update_check_on_start(self.update_check_on_start);
    }
}

/// "Verificar atualizações" and "Atualizar e reiniciar".
pub(crate) fn connect(window: &ControlCenterWindow, shared: &Rc<Shared>) {
    let settings = window.global::<Settings>();
    let s = shared.clone();
    settings.on_check_update(move || (s.hooks.on_check_update)());
    let s = shared.clone();
    settings.on_install_update(move || (s.hooks.on_install_update)());
}
