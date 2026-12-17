//! Itens da Dock: the system items, the pin list (move, remove), the "Adicionar à Dock" catalog
//! and "Importar da barra do Windows". Pin edit rules live in `core::pins`.

use std::rc::Rc;

use slint::{ComponentHandle, Model};

use super::super::ui::{CatalogItem, ControlCenterWindow, PinnedItem, Settings};
use super::super::{Shared, matches_query, to_image};
use crate::config::Config;
use crate::core::{LaunchTarget, PinnedApp, pins};

#[derive(Debug, Clone, PartialEq)]
pub struct ItemsPage {
    pub show_start: bool,
    pub show_search: bool,
    pub show_task_view: bool,
    pub show_trash: bool,
}

impl ItemsPage {
    pub fn from_config(c: &Config) -> Self {
        Self {
            show_start: c.system_items.start,
            show_search: c.system_items.search,
            show_task_view: c.system_items.task_view,
            show_trash: c.system_items.trash,
        }
    }

    pub fn apply(&self, c: &mut Config) {
        c.system_items.start = self.show_start;
        c.system_items.search = self.show_search;
        c.system_items.task_view = self.show_task_view;
        c.system_items.trash = self.show_trash;
    }

    pub(crate) fn read(s: &Settings) -> Self {
        Self {
            show_start: s.get_show_start(),
            show_search: s.get_show_search(),
            show_task_view: s.get_show_task_view(),
            show_trash: s.get_show_trash(),
        }
    }

    pub(crate) fn write(&self, s: &Settings) {
        s.set_show_start(self.show_start);
        s.set_show_search(self.show_search);
        s.set_show_task_view(self.show_task_view);
        s.set_show_trash(self.show_trash);
    }
}

/// What the user knows a pin by: the file with launch arguments, or the AppUserModelID.
/// Empty for a packaged app (`Family_hash!App`): that ID means nothing to a person, so the
/// page shows a translated label instead (`items.slint`).
pub fn pin_target_text(pin: &PinnedApp) -> String {
    match &pin.target {
        LaunchTarget::Executable { path, args } if !args.is_empty() => {
            format!("{} {}", path.display(), args.join(" "))
        }
        LaunchTarget::Executable { path, .. } | LaunchTarget::Shortcut { path } => {
            path.display().to_string()
        }
        LaunchTarget::AppUserModelId { id } if id.contains('!') => String::new(),
        LaunchTarget::AppUserModelId { id } => id.clone(),
    }
}

impl Shared {
    /// Applies a pin edit from the "Itens da Dock" page; emits only when something changed.
    fn edit_pins(
        &self,
        window: &ControlCenterWindow,
        edit: impl FnOnce(&mut Vec<PinnedApp>) -> bool,
    ) {
        let changed = edit(&mut self.config.borrow_mut().pinned);
        if changed {
            self.sync_pins();
            self.emit_change(window);
        }
    }

    /// Rebuilds the pin rows from the config and the icons.
    pub(crate) fn sync_pins(&self) {
        let icons = self.icons.borrow();
        let rows: Vec<PinnedItem> = self
            .config
            .borrow()
            .pinned
            .iter()
            .map(|p| PinnedItem {
                name: p.display_name.as_str().into(),
                target: pin_target_text(p).into(),
                icon: icons
                    .get(&p.app_id)
                    .map(|i| to_image(i))
                    .unwrap_or_default(),
            })
            .collect();
        if rows.len() == self.pins.row_count() {
            for (i, row) in rows.into_iter().enumerate() {
                self.pins.set_row_data(i, row);
            }
        } else {
            self.pins.set_vec(rows);
        }
        drop(icons);
        self.sync_catalog();
    }

    /// Rebuilds the catalog rows: apps whose name matches the query, marked when pinned.
    pub(crate) fn sync_catalog(&self) {
        let config = self.config.borrow();
        let icons = self.icons.borrow();
        let query = self.catalog_query.borrow();
        let rows: Vec<CatalogItem> = self
            .catalog
            .borrow()
            .iter()
            .enumerate()
            .filter(|(_, a)| matches_query(&a.name, &query))
            .map(|(i, a)| CatalogItem {
                name: a.name.as_str().into(),
                icon: icons
                    .get(&a.app_id)
                    .map(|i| to_image(i))
                    .unwrap_or_default(),
                pinned: config.pinned.iter().any(|p| p.app_id == a.app_id),
                index: i as i32,
            })
            .collect();
        self.catalog_rows.set_vec(rows);
    }
}

/// The page's callbacks: move, remove, add from the catalog, search it, import the taskbar pins.
pub(crate) fn connect(window: &ControlCenterWindow, shared: &Rc<Shared>) {
    let settings = window.global::<Settings>();
    let weak = window.as_weak();
    let s = shared.clone();
    settings.on_pin_move(move |from, to| {
        if let Some(w) = weak.upgrade() {
            s.edit_pins(&w, |p| pins::move_pin(p, from, to));
        }
    });
    let weak = window.as_weak();
    let s = shared.clone();
    settings.on_pin_remove(move |i| {
        if let Some(w) = weak.upgrade() {
            s.edit_pins(&w, |p| pins::remove_pin(p, i));
        }
    });
    let weak = window.as_weak();
    let s = shared.clone();
    settings.on_catalog_add(move |i| {
        let Some(w) = weak.upgrade() else { return };
        let app = usize::try_from(i)
            .ok()
            .and_then(|i| s.catalog.borrow().get(i).cloned());
        if let Some(app) = app {
            s.edit_pins(&w, |p| {
                pins::add_pin(
                    p,
                    PinnedApp {
                        app_id: app.app_id,
                        display_name: app.name,
                        target: app.target,
                    },
                )
            });
        }
    });
    let s = shared.clone();
    settings.on_catalog_search(move |query| {
        *s.catalog_query.borrow_mut() = query.to_string();
        s.sync_catalog();
    });
    let s = shared.clone();
    settings.on_import_taskbar(move || (s.hooks.on_import_taskbar_pins)());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::AppId;
    use std::path::PathBuf;

    #[test]
    fn pin_target_text_per_kind() {
        let mut p = PinnedApp {
            app_id: AppId::from_executable_path("C:\\A.exe"),
            display_name: "C:\\A.exe".into(),
            target: LaunchTarget::Executable {
                path: PathBuf::from("C:\\A.exe"),
                args: Vec::new(),
            },
        };
        assert_eq!(pin_target_text(&p), "C:\\A.exe");
        p.target = LaunchTarget::Executable {
            path: PathBuf::from("C:\\A.exe"),
            args: vec!["-x".into(), "y".into()],
        };
        assert_eq!(pin_target_text(&p), "C:\\A.exe -x y");
        p.target = LaunchTarget::AppUserModelId {
            id: "Foo_8wekyb3d8bbwe!App".into(),
        };
        assert_eq!(pin_target_text(&p), "");
        p.target = LaunchTarget::AppUserModelId {
            id: "Contoso.Editor".into(),
        };
        assert_eq!(pin_target_text(&p), "Contoso.Editor");
    }
}
