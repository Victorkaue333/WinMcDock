//! User-initiated update (ADR-019) for the Sobre page. Network and file work run on workers;
//! results come back via `post`.

use tracing::{info, warn};

use super::{App, background, post};
use crate::core::update::{self, UpdateError, UpdateOffer, Version};
use crate::platform::windows::updater;
use crate::presentation::control_center::UpdateView;

impl App {
    /// "Verificar atualizações", or the opt-in check at start. Ignored while work runs.
    pub(super) fn check_update(&mut self) {
        if self.update.view.busy() {
            return;
        }
        self.update.view = UpdateView::Checking;
        self.push_update();
        background("update-check", || {
            let result = check();
            post(move |a| a.finish_check(result));
        });
    }

    pub(super) fn finish_check(&mut self, result: Result<Option<UpdateOffer>, UpdateError>) {
        self.update.view = UpdateView::after_check(&result);
        match result {
            Ok(offer) => {
                info!(newer = ?offer.as_ref().map(|o| o.version.to_string()), "update check done");
                self.update.offer = offer;
            }
            Err(UpdateError::NotFound) => info!("update check: no published release"),
            Err(e) => warn!(error = %e, "update check failed"),
        }
        self.push_update();
    }

    /// "Atualizar e reiniciar": only for an offer the user has seen.
    pub(super) fn install_update(&mut self) {
        if self.update.view.busy() {
            return;
        }
        let Some(offer) = self.update.offer.clone() else {
            return;
        };
        self.update.view = UpdateView::Installing {
            version: offer.version.to_string(),
        };
        self.push_update();
        background("update-install", move || {
            let result = install(&offer);
            post(move |a| match result {
                // The new process waits for this one to exit before it starts.
                Ok(pid) => {
                    info!(pid, "update installed; restarting");
                    a.quit();
                }
                Err(e) => {
                    warn!(error = %e, "update not installed");
                    a.update.view = UpdateView::Failed {
                        failure: (&e).into(),
                        version: a.update.offer.as_ref().map(|o| o.version.to_string()),
                    };
                    a.push_update();
                }
            });
        });
    }

    pub(super) fn push_update(&self) {
        if let Some(cc) = &self.cc {
            cc.set_update(&self.update.view);
        }
    }

    /// After the Dock is visible: drop leftovers of an update, then the opt-in check.
    pub(super) fn start_update_tasks(&mut self) {
        background("update-cleanup", || match std::env::current_exe() {
            Ok(exe) => updater::cleanup_after_update(&exe),
            Err(e) => warn!(error = %e, "exe path unknown; update leftovers kept"),
        });
        if self.config.updates.check_on_start {
            self.check_update();
        }
    }
}

/// Update state; lives in `App` on the UI thread.
#[derive(Default)]
pub(super) struct Updater {
    pub(super) view: UpdateView,
    pub(super) offer: Option<UpdateOffer>,
}

/// Worker: one request to GitHub, then the pure selection.
pub(super) fn check() -> Result<Option<UpdateOffer>, UpdateError> {
    let current: Version = env!("CARGO_PKG_VERSION").parse()?;
    let release = updater::fetch_latest_release()?;
    update::select_update(&release, &current)
}

/// Worker: writable probe, verified download, swap and relaunch. `Ok` is the new PID.
pub(super) fn install(offer: &UpdateOffer) -> Result<u32, UpdateError> {
    let exe = std::env::current_exe()?;
    let dir = exe.parent().ok_or(UpdateError::NotWritable)?;
    updater::ensure_writable(dir)?;
    let staged = updater::download_verified(offer, &exe)?;
    updater::install_and_relaunch(&exe, &staged)
}
