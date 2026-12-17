//! Loading with recovery, version migration and atomic saving (ADR-005, RNF-016).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;
use tracing::{info, warn};

use super::ConfigError;
use super::schema::{Config, SCHEMA_VERSION};

pub const FILE_NAME: &str = "config.json";
const BACKUP_NAME: &str = "config.json.bak";
const TEMP_NAME: &str = "config.json.tmp";

/// Where the loaded config came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadSource {
    Primary,
    Backup,
    Defaults,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    pub config: Config,
    pub source: LoadSource,
    /// `schema_version` found in the file, when one was read.
    pub file_version: Option<u32>,
}

/// Loads `config.json` from `dir`, falling back to `config.json.bak` and then to
/// defaults. Never fails: unreadable files are moved aside as `config.json.corrupt-<unix>`
/// so a later save cannot copy them over a good backup.
pub fn load(dir: &Path) -> Loaded {
    let primary = dir.join(FILE_NAME);
    match read_json(&primary) {
        Ok(Some(value)) => return loaded(value, LoadSource::Primary),
        Ok(None) => {}
        Err(reason) => {
            warn!(%reason, "config.json is unreadable, trying backup");
            preserve_corrupt(&primary);
        }
    }
    match read_json(&dir.join(BACKUP_NAME)) {
        Ok(Some(value)) => {
            warn!("config restored from config.json.bak");
            loaded(value, LoadSource::Backup)
        }
        Ok(None) => {
            info!("no config found, using defaults");
            defaults()
        }
        Err(reason) => {
            warn!(%reason, "config.json.bak is unreadable, using defaults");
            defaults()
        }
    }
}

/// Atomically replaces `config.json` in `dir`: write temp file, flush to disk, keep the
/// previous valid file as `.bak`, then rename. A file from a newer schema version is
/// first preserved once as `config.json.v<N>.bak`.
pub fn save(dir: &Path, config: &Config) -> Result<(), ConfigError> {
    fs::create_dir_all(dir).map_err(|e| ConfigError::io(dir, e))?;
    let primary = dir.join(FILE_NAME);
    let temp = dir.join(TEMP_NAME);

    let mut bytes = serde_json::to_vec_pretty(config)?;
    bytes.push(b'\n');
    let mut file = fs::File::create(&temp).map_err(|e| ConfigError::io(&temp, e))?;
    file.write_all(&bytes)
        .and_then(|()| file.sync_all())
        .map_err(|e| ConfigError::io(&temp, e))?;
    drop(file);

    // Only a parseable current file may become the backup.
    if let Ok(Some(current)) = read_json(&primary) {
        if let Some(v) = version_of(&current).filter(|v| *v > SCHEMA_VERSION) {
            let keep = dir.join(format!("{FILE_NAME}.v{v}.bak"));
            if !keep.exists() {
                fs::copy(&primary, &keep).map_err(|e| ConfigError::io(&keep, e))?;
                warn!(
                    version = v,
                    "preserved newer-version config before overwriting"
                );
            }
        }
        let backup = dir.join(BACKUP_NAME);
        fs::copy(&primary, &backup).map_err(|e| ConfigError::io(&backup, e))?;
    }

    fs::rename(&temp, &primary).map_err(|e| ConfigError::io(&primary, e))
}

/// Turns any stored JSON value into a current, sanitized [`Config`].
///
/// Extension point: add one arm per old version, each upgrading the raw value by one
/// step. Unknown newer versions are read best-effort: known fields are kept, new ones
/// ignored, missing ones defaulted.
pub fn migrate(mut value: Value) -> Config {
    let Some(obj) = value.as_object_mut() else {
        warn!("config root is not an object, using defaults");
        return Config::default();
    };
    // A file without a version predates nothing (v1 is the first schema): treat as v1.
    let version = obj
        .remove("schema_version")
        .and_then(|v| v.as_u64())
        .map_or(SCHEMA_VERSION, |v| u32::try_from(v).unwrap_or(u32::MAX));
    match version {
        SCHEMA_VERSION => {}
        v if v > SCHEMA_VERSION => {
            warn!(
                version = v,
                "config is from a newer version, reading known fields only"
            );
        }
        v => warn!(
            version = v,
            "unknown old config version, reading known fields only"
        ),
    }
    let mut config: Config = serde_json::from_value(value).unwrap_or_else(|e| {
        warn!(error = %e, "config does not match the schema, using defaults");
        Config::default()
    });
    config.schema_version = SCHEMA_VERSION;
    config.sanitize();
    config
}

fn loaded(value: Value, source: LoadSource) -> Loaded {
    Loaded {
        file_version: version_of(&value),
        config: migrate(value),
        source,
    }
}

fn defaults() -> Loaded {
    Loaded {
        config: Config::default(),
        source: LoadSource::Defaults,
        file_version: None,
    }
}

fn version_of(value: &Value) -> Option<u32> {
    value
        .get("schema_version")?
        .as_u64()
        .and_then(|v| u32::try_from(v).ok())
}

/// `Ok(None)` if the file does not exist; `Err` if it exists but is not a JSON object.
fn read_json(path: &Path) -> Result<Option<Value>, String> {
    let bytes = match fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    // Notepad and PowerShell 5.1 save UTF-8 with a BOM, which serde_json rejects.
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    match serde_json::from_slice::<Value>(bytes) {
        Ok(v) if v.is_object() => Ok(Some(v)),
        Ok(_) => Err("root is not an object".into()),
        Err(e) => Err(e.to_string()),
    }
}

fn preserve_corrupt(path: &Path) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let mut target = path.as_os_str().to_owned();
    target.push(format!(".corrupt-{secs}"));
    let target = PathBuf::from(target);
    match fs::rename(path, &target) {
        // File name only: the full path contains the user's profile name.
        Ok(()) => warn!(file = ?target.file_name(), "corrupt config preserved"),
        Err(e) => warn!(error = %e, "could not move corrupt config aside"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::schema::{Preset, Theme};
    use crate::core::{AppId, LaunchTarget, PinnedApp};
    use std::sync::atomic::{AtomicU32, Ordering};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("winmcdock-config-test-{}-{n}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn write(&self, name: &str, content: &str) {
            fs::write(self.0.join(name), content).unwrap();
        }

        fn read(&self, name: &str) -> String {
            fs::read_to_string(self.0.join(name)).unwrap()
        }

        fn names(&self) -> Vec<String> {
            let mut v: Vec<String> = fs::read_dir(&self.0)
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            v.sort();
            v
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn sample() -> Config {
        let mut c = Config::default();
        c.appearance.theme = Theme::Light;
        c.appearance.preset = Preset::Solid;
        c.layout.icon_size = 40.0;
        c.pinned.push(PinnedApp {
            app_id: AppId::from_executable_path("C:\\Windows\\notepad.exe"),
            display_name: "Notepad".into(),
            target: LaunchTarget::Executable {
                path: "C:\\Windows\\notepad.exe".into(),
                args: vec!["--x".into()],
            },
        });
        c
    }

    #[test]
    fn roundtrip() {
        let dir = TempDir::new();
        let c = sample();
        save(&dir.0, &c).unwrap();
        let l = load(&dir.0);
        assert_eq!(l.source, LoadSource::Primary);
        assert_eq!(l.file_version, Some(SCHEMA_VERSION));
        assert_eq!(l.config, c);
        assert_eq!(
            dir.names(),
            [FILE_NAME],
            "no temp or backup left after first save"
        );
    }

    #[test]
    fn missing_dir_gives_defaults() {
        let dir = TempDir::new();
        let l = load(&dir.0.join("nope"));
        assert_eq!(l.source, LoadSource::Defaults);
        assert_eq!(l.config, Config::default());
    }

    #[test]
    fn second_save_keeps_previous_as_backup() {
        let dir = TempDir::new();
        save(&dir.0, &Config::default()).unwrap();
        save(&dir.0, &sample()).unwrap();
        let bak: Config = serde_json::from_str(&dir.read(BACKUP_NAME)).unwrap();
        assert_eq!(bak, Config::default());
        assert_eq!(load(&dir.0).config, sample());
    }

    #[test]
    fn out_of_range_values_are_clamped_on_load() {
        let dir = TempDir::new();
        dir.write(
            FILE_NAME,
            r#"{"schema_version":1,"layout":{"icon_size":500},"magnification":{"max_scale":9}}"#,
        );
        let l = load(&dir.0);
        assert_eq!(l.source, LoadSource::Primary);
        assert_eq!(l.config.layout.icon_size, 64.0);
        assert_eq!(l.config.magnification.max_scale, 2.0);
    }

    #[test]
    fn corrupt_file_falls_back_to_backup_and_is_preserved() {
        let dir = TempDir::new();
        save(&dir.0, &sample()).unwrap();
        save(&dir.0, &sample()).unwrap();
        dir.write(FILE_NAME, "{ not json");
        let l = load(&dir.0);
        assert_eq!(l.source, LoadSource::Backup);
        assert_eq!(l.config, sample());
        assert!(
            dir.names()
                .iter()
                .any(|n| n.starts_with("config.json.corrupt-"))
        );

        // The next save must not copy the corrupt file over the good backup.
        save(&dir.0, &Config::default()).unwrap();
        let bak: Config = serde_json::from_str(&dir.read(BACKUP_NAME)).unwrap();
        assert_eq!(bak, sample());
    }

    #[test]
    fn corrupt_file_without_backup_gives_defaults() {
        let dir = TempDir::new();
        dir.write(FILE_NAME, "[1,2,3]");
        let l = load(&dir.0);
        assert_eq!(l.source, LoadSource::Defaults);
        assert_eq!(l.config, Config::default());
        assert!(!dir.0.join(FILE_NAME).exists());
        assert!(
            dir.names()
                .iter()
                .any(|n| n.starts_with("config.json.corrupt-"))
        );
    }

    #[test]
    fn future_version_loads_known_fields_and_is_preserved_on_save() {
        let dir = TempDir::new();
        let future =
            r#"{"schema_version":99,"appearance":{"theme":"light"},"new_section":{"x":1}}"#;
        dir.write(FILE_NAME, future);
        let l = load(&dir.0);
        assert_eq!(l.source, LoadSource::Primary);
        assert_eq!(l.file_version, Some(99));
        assert_eq!(l.config.appearance.theme, Theme::Light);
        assert_eq!(l.config.schema_version, SCHEMA_VERSION);

        save(&dir.0, &l.config).unwrap();
        save(&dir.0, &l.config).unwrap();
        assert_eq!(dir.read("config.json.v99.bak"), future);
    }

    #[test]
    fn utf8_bom_is_not_corruption() {
        let dir = TempDir::new();
        let json = r#"{"schema_version":1,"appearance":{"theme":"light"}}"#;
        fs::write(
            dir.0.join(FILE_NAME),
            [b"\xEF\xBB\xBF".as_slice(), json.as_bytes()].concat(),
        )
        .unwrap();
        let l = load(&dir.0);
        assert_eq!(l.source, LoadSource::Primary);
        assert_eq!(l.config.appearance.theme, Theme::Light);
        assert_eq!(dir.names(), [FILE_NAME], "nothing moved aside as corrupt");
    }

    #[test]
    fn migrate_tolerates_odd_roots_and_versions() {
        assert_eq!(migrate(Value::Null), Config::default());
        let c = migrate(serde_json::json!({ "schema_version": "x", "language": "pt_br" }));
        assert_eq!(c.language, crate::config::Language::PtBr);
        assert_eq!(c.schema_version, SCHEMA_VERSION);
    }
}
