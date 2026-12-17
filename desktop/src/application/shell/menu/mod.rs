//! The Dock's context menu (right click), shown by the platform thread.

use super::{App, log_err};
use crate::application::view;
use crate::application::view::MenuAction;
use crate::core::{Command, DockItem, SystemSurface, WindowId};
use crate::platform::windows::events::PlatformCommand;
use tracing::debug;

impl App {
    pub(super) fn show_menu(&mut self, hit: Option<usize>, x: i32, y: i32) {
        let Some(p) = &self.platform else { return };
        let item = hit.and_then(|i| self.scene.items.get(i).cloned());
        let facts = match &item {
            Some(DockItem::App(a)) => view::AppMenuFacts {
                pinned: self
                    .state
                    .pinned_index(&a.app_id)
                    .map(|i| (i, self.state.pinned().len())),
                windows: a.windows.len(),
                pin: Some(view::pin_for_running(
                    &a.app_id,
                    &a.display_name,
                    self.state
                        .windows_of(&a.app_id)
                        .find_map(|w| w.exe.as_ref()),
                )),
            },
            _ => view::AppMenuFacts::default(),
        };
        let lines = view::context_menu(item.as_ref().unwrap_or(&DockItem::Divider), &facts);
        let (entries, actions): (Vec<_>, Vec<_>) = lines
            .into_iter()
            .map(|l| match l {
                Some((label, enabled, action)) => (Some((label, enabled)), Some(action)),
                None => (None, None),
            })
            .unzip();
        self.menu_actions = actions;
        self.scene.tooltip = None;
        let cmd = PlatformCommand::ShowMenu {
            x: self.bounds.x + x,
            y: self.bounds.y + y,
            entries,
        };
        log_err("context menu", p.post_command(cmd));
    }

    pub(super) fn menu_picked(&mut self, pick: Option<usize>) {
        let actions = std::mem::take(&mut self.menu_actions);
        let Some(action) = pick.and_then(|i| actions.into_iter().nth(i)).flatten() else {
            return;
        };
        debug!(?action, "context menu pick");
        match action {
            MenuAction::Pin(app) => self.command(Command::Pin(app)),
            MenuAction::Unpin(app_id) => self.command(Command::Unpin { app_id }),
            MenuAction::Launch(app_id) => self.launch(app_id, true),
            MenuAction::Show(app_id) => self.command(Command::FocusApp { app_id }),
            MenuAction::Minimize(app_id) => {
                let ids: Vec<WindowId> = self.state.windows_of(&app_id).map(|w| w.id).collect();
                for window in ids {
                    self.command(Command::MinimizeWindow { window });
                }
            }
            MenuAction::Close(app_id) => {
                let ids: Vec<WindowId> = self.state.windows_of(&app_id).map(|w| w.id).collect();
                for window in ids {
                    self.command(Command::CloseWindow { window });
                }
            }
            MenuAction::MoveLeft(app_id) => {
                if let Some(from) = self.state.pinned_index(&app_id).filter(|&i| i > 0) {
                    self.command(Command::Reorder { from, to: from - 1 });
                }
            }
            MenuAction::MoveRight(app_id) => {
                if let Some(from) = self.state.pinned_index(&app_id) {
                    self.command(Command::Reorder { from, to: from + 1 });
                }
            }
            MenuAction::OpenRecycleBin => self.command(Command::OpenRecycleBin),
            MenuAction::EmptyRecycleBin => self.command(Command::EmptyRecycleBin),
            MenuAction::System(SystemSurface::SoundOutput) => self.open_volume_panel(),
            MenuAction::System(surface) => self.command(Command::OpenSystemSurface(surface)),
            MenuAction::DockOptions => self.open_cc(None),
        }
    }
}
