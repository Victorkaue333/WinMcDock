//! Process lifecycle and composition: the only module that sees every other one and
//! picks the platform adapter.

#[cfg(target_os = "windows")]
mod island;
#[cfg(target_os = "windows")]
mod monitors;
#[cfg(target_os = "windows")]
mod multi_dock;
mod paths;
#[cfg(target_os = "windows")]
mod preview;
#[cfg(target_os = "windows")]
mod primary_bar;
#[cfg(target_os = "windows")]
mod shell;
mod view;

use std::path::PathBuf;
use std::time::Duration;

use tracing::{info, warn};

use crate::core::{Capabilities, CapabilityLevel};
use crate::{config, diagnostics, platform};

pub use paths::{cache_dir, config_dir, log_dir};

/// Name of the per-session single-instance mutex (`Local\...`).
#[cfg(target_os = "windows")]
const INSTANCE_NAME: &str = "WinMcDock.Instance";

/// How long an updated exe waits for the old process to exit and free the mutex.
#[cfg(target_os = "windows")]
const AFTER_UPDATE_WAIT: Duration = Duration::from_secs(10);

/// Everything the composition needs after the process-level setup.
struct Boot {
    config: config::Config,
    /// No config file was found: the first-run pins are added.
    first_run: bool,
    config_dir: Option<PathBuf>,
    cache_dir: Option<PathBuf>,
    caps: Capabilities,
    /// `WINMCDOCK_EXIT_AFTER_MS`: clean auto-quit for smoke tests and measurements.
    exit_after: Option<Duration>,
    /// `WINMCDOCK_OPEN_CC=<page id>`: opens the Control Center at startup (tests).
    open_cc: Option<String>,
}

/// Entry point of `windock`. Returns the process exit code.
pub fn run() -> i32 {
    let env = |key: &str| std::env::var(key).ok();

    let log_error = match log_dir(env) {
        Some(dir) => {
            diagnostics::init_logging(&dir, std::env::var("WINMCDOCK_LOG").ok().as_deref()).err()
        }
        None => Some(diagnostics::DiagnosticsError::LogFile(
            std::io::Error::other("no log directory could be resolved"),
        )),
    };
    if let Some(e) = log_error {
        // No subscriber means tracing is a no-op; stderr is the only channel left.
        eprintln!("windock: file logging disabled: {e}");
    }
    diagnostics::install_panic_hook();
    #[cfg(target_os = "windows")]
    diagnostics::register_crash_cleanup(platform::windows::tray::remove_tray_icon_on_crash);
    info!(version = env!("CARGO_PKG_VERSION"), "starting");

    // Manual repair works even while another instance runs (RF-016, ADR-020).
    #[cfg(target_os = "windows")]
    if std::env::args().any(|a| a == "--restore-taskbar") {
        return primary_bar::restore_cli(config_dir(env).as_deref());
    }

    // Started by the updater (ADR-019): the old process still holds the instance mutex.
    #[cfg(target_os = "windows")]
    if let Some(pid) = crate::core::update::after_update_pid(
        std::env::args_os().map(|a| a.to_string_lossy().into_owned()),
    ) {
        let gone = platform::windows::updater::wait_for_exit(pid, AFTER_UPDATE_WAIT);
        info!(pid, gone, "started by the updater");
    }

    // Held for the whole run; dropping it releases the instance mutex.
    #[cfg(target_os = "windows")]
    // `WINMCDOCK_INSTANCE`: a test copy runs beside the user's Dock without asking it to open.
    let instance_name = env("WINMCDOCK_INSTANCE").unwrap_or_else(|| INSTANCE_NAME.to_owned());
    #[cfg(target_os = "windows")]
    let _instance = match platform::windows::instance::acquire_single_instance(&instance_name) {
        Ok(Some(guard)) => Some(guard),
        Ok(None) => {
            info!("another instance is running; asked it to open the Control Center");
            return 0;
        }
        Err(e) => {
            warn!(error = %e, "single-instance check failed; continuing");
            None
        }
    };

    let config_dir = config_dir(env);
    // After the instance lock: only the owner of a hide may repair it.
    #[cfg(target_os = "windows")]
    primary_bar::prepare(config_dir.as_deref());
    let (config, first_run) = match &config_dir {
        Some(dir) => {
            let loaded = config::load(dir);
            info!(source = ?loaded.source, file_version = ?loaded.file_version, "config loaded");
            let first = loaded.source == config::LoadSource::Defaults;
            (loaded.config, first)
        }
        None => {
            warn!("no config directory could be resolved, using defaults in memory");
            (config::Config::default(), false)
        }
    };

    #[cfg(target_os = "windows")]
    platform::windows::keep_com_alive();
    // The probe uses COM; a short-lived thread keeps the UI thread's apartment untouched.
    let caps = std::thread::spawn(platform::capabilities)
        .join()
        .unwrap_or_else(|_| Capabilities::none("capability probe failed"));
    for (name, level) in caps.entries() {
        match level {
            CapabilityLevel::Supported => info!(capability = name, "supported"),
            CapabilityLevel::Degraded(why) => info!(capability = name, reason = why, "degraded"),
            CapabilityLevel::Unavailable(why) => {
                info!(capability = name, reason = why, "unavailable")
            }
        }
    }

    let boot = Boot {
        config,
        first_run,
        config_dir,
        cache_dir: cache_dir(env),
        caps,
        exit_after: env("WINMCDOCK_EXIT_AFTER_MS")
            .and_then(|v| v.trim().parse::<u64>().ok())
            .map(Duration::from_millis),
        open_cc: env("WINMCDOCK_OPEN_CC").filter(|p| !p.trim().is_empty()),
    };
    compose(boot)
}

#[cfg(target_os = "windows")]
fn compose(boot: Boot) -> i32 {
    shell::run(boot)
}

/// No adapter on this platform yet (Phase 7): build the state, log it and exit.
#[cfg(not(target_os = "windows"))]
fn compose(boot: Boot) -> i32 {
    let state = crate::core::DockState::new(boot.config.pinned, &boot.caps);
    info!(items = state.items().len(), "no platform adapter; exiting");
    0
}
