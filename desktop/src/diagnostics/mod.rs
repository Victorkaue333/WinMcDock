//! Local diagnostics (ADR-006): `tracing` to a rotating file, panic hook, crash cleanups.
//! No telemetry. The log directory is injected by `application`.

mod logging;
mod panic;

use thiserror::Error;

pub use logging::{LOG_FILE_NAME, init_logging, parse_level};
pub use panic::{install_panic_hook, register_crash_cleanup};

#[derive(Debug, Error)]
pub enum DiagnosticsError {
    #[error("could not open the log file")]
    LogFile(#[source] std::io::Error),
    #[error("a global tracing subscriber is already installed")]
    AlreadyInitialized,
}
