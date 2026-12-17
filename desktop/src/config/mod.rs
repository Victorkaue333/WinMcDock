//! Versioned JSON configuration (ADR-005): schema, validation, migration, atomic save.
//! The directory is injected by `application`; this module knows no OS paths.

mod schema;
mod store;

use std::path::{Path, PathBuf};

use thiserror::Error;

pub use schema::{Accessibility, DockHotkey};
pub use schema::{
    Animations, Appearance, Behavior, Config, ControlCenter, CornerRadiusMode, DipSize, DockTheme,
    IconStyle, Icons, IndicatorStyle, Indicators, Language, LaunchStyle, Layout, Magnification,
    MagnifyStyle, MonitorTarget, Preset, ReduceMotion, Rgba, SCHEMA_VERSION, Theme,
};
pub use store::{FILE_NAME, LoadSource, Loaded, load, migrate, save};

pub use schema::MinimizeEffect;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("config I/O failed on {path}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("config could not be serialized")]
    Serialize(#[from] serde_json::Error),
}

impl ConfigError {
    fn io(path: &Path, source: std::io::Error) -> Self {
        Self::Io {
            path: path.to_owned(),
            source,
        }
    }
}
