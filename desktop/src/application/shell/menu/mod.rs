//! The Dock's context menu (right click), shown by the platform thread.

use super::{App, background, log_err};
use crate::application::view;
use crate::application::view::{MenuAction, MenuLine};
use crate::core::{AppId, Command, DockItem, SystemSurface, WindowId};
use crate::platform::windows::events::PlatformCommand;
use crate::platform::windows::{app_autostart, launcher, process_control};
use tracing::{debug, info, warn};

impl App {
    pub(super) fn show_menu(&mut self, hit: Option<usize>, x: i32, y: i32) {
        let item = hit.and_then(|i| self.scene.items.get(i).cloned());
        let facts = match &item {
            Some(DockItem::App(a)) => self.app_menu_facts(&a.app_id, &a.display_name),
            _ => view::AppMenuFacts::default(),
        };
        let lines = view::context_menu(item.as_ref().unwrap_or(&DockItem::Divider), &facts);
        self.present_menu(lines, self.bounds.x + x, self.bounds.y + y);
    }

    fn app_menu_facts(&self, id: &AppId, name: &str) -> view::AppMenuFacts {
        let exe = self.state.windows_of(id).find_map(|w| w.exe.clone());
        let pinned_target = self
            .state
            .pinned()
            .iter()
            .find(|p| &p.app_id == id)
            .map(|p| p.target.clone());
        let file = view::app_file(id, pinned_target.as_ref(), exe.as_ref());
        // A registry read: fast enough for the moment the menu opens.
        let open_at_login =
            file.as_deref().filter(|f| view::is_exe(f)).and_then(
                |f| match app_autostart::is_enabled(f) {
                    Ok(on) => Some(on),
                    Err(e) => {
                        warn!(error = %e, "sign-in entry unreadable; option hidden");
                        None
                    }
                },
            );
        view::AppMenuFacts {
            pinned: self
                .state
                .pinned_index(id)
                .map(|i| (i, self.state.pinned().len())),
            windows: self
                .state
                .windows_of(id)
                .map(|w| (w.id, w.title.clone()))
                .collect(),
            pin: Some(view::pin_for_running(id, name, exe.as_ref())),
            file,
            open_at_login,
            force: process_control::shift_held(),
        }
    }

    /// Shows `lines` at screen (`x`, `y`); the pick comes back to `menu_picked`.
    fn present_menu(&mut self, lines: Vec<MenuLine>, x: i32, y: i32) {
        let Some(p) = &self.platform else { return };
        let (entries, actions): (Vec<_>, Vec<_>) = lines
            .into_iter()
            .map(|l| match l {
                Some((label, enabled, checked, action)) => {
                    (Some((label, enabled, checked)), Some(action))
                }
                None => (None, None),
            })
            .unzip();
        self.menu_actions = actions;
        self.scene.tooltip = None;
        log_err(
            "context menu",
            p.post_command(PlatformCommand::ShowMenu { x, y, entries }),
        );
    }

    fn window_ids(&self, app_id: &AppId) -> Vec<WindowId> {
        self.state.windows_of(app_id).map(|w| w.id).collect()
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
            MenuAction::FocusWindow(window) => self.focus(window),
            MenuAction::CloseWindow(window) => self.command(Command::CloseWindow { window }),
            MenuAction::Minimize(app_id) => {
                for window in self.window_ids(&app_id) {
                    self.command(Command::MinimizeWindow { window });
                }
            }
            MenuAction::Close(app_id) => {
                for window in self.window_ids(&app_id) {
                    self.command(Command::CloseWindow { window });
                }
            }
            MenuAction::SetOpenAtLogin { exe, enabled } => {
                match app_autostart::set_enabled(&exe, enabled) {
                    Ok(()) => info!(enabled, "app sign-in entry changed"),
                    Err(e) => warn!(error = %e, enabled, "app sign-in entry not changed"),
                }
            }
            MenuAction::ShowInExplorer(path) => background("reveal", move || {
                if let Err(e) = launcher::reveal_in_explorer(&path) {
                    warn!(error = %e, "show in Explorer failed");
                }
            }),
            MenuAction::ConfirmForceQuit(app_id) => {
                let name = self.scene.items.iter().find_map(|it| match it {
                    DockItem::App(a) if a.app_id == app_id => Some(a.display_name.clone()),
                    _ => None,
                });
                let (x, y) = process_control::cursor_pos();
                let lines = view::force_quit_confirm(&app_id, name.as_deref().unwrap_or(""));
                self.present_menu(lines, x, y);
            }
            MenuAction::ForceQuit(app_id) => {
                let windows = self.window_ids(&app_id);
                info!(app = %app_id, windows = windows.len(), "force quit confirmed");
                background("force-quit", move || {
                    match process_control::force_quit(&windows) {
                        Ok(n) => info!(processes = n, "force quit done"),
                        Err(e) => warn!(error = %e, "force quit refused"),
                    }
                });
            }
            MenuAction::Cancel => {}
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
