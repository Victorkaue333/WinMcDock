//! Actions of the Geral and Sobre pages: open folders and links (the Shell runs on a worker).
//! The update itself lives in `updater.rs`.

use std::path::{Path, PathBuf};

use tracing::warn;

use super::{App, background};
use crate::core::update::{GITHUB_OWNER, GITHUB_REPO};
use crate::platform::windows::launcher;
use crate::presentation::control_center::OpenTarget;

impl App {
    pub(super) fn open_target(&mut self, target: OpenTarget) {
        let repo = format!("https://github.com/{GITHUB_OWNER}/{GITHUB_REPO}");
        let path = match target {
            OpenTarget::ConfigFolder => self.config_dir.clone(),
            OpenTarget::LogFolder => crate::application::log_dir(|k| std::env::var(k).ok()),
            OpenTarget::Repository => Some(PathBuf::from(repo)),
            OpenTarget::Issues => Some(PathBuf::from(format!("{repo}/issues"))),
            OpenTarget::ReleasePage => self
                .update
                .offer
                .as_ref()
                .map(|o| PathBuf::from(&o.page_url)),
        };
        let Some(path) = path else {
            warn!(?target, "nothing to open");
            return;
        };
        let is_folder = matches!(target, OpenTarget::ConfigFolder | OpenTarget::LogFolder);
        background("shell-open", move || open(&path, is_folder));
    }
}

fn open(path: &Path, is_folder: bool) {
    // A folder not written yet (no save, no log) still opens, empty.
    if is_folder && let Err(e) = std::fs::create_dir_all(path) {
        warn!(error = %e, "folder could not be created");
    }
    if let Err(e) = launcher::shell_open(path) {
        warn!(error = %e, is_folder, "could not open with the Shell");
    }
}
