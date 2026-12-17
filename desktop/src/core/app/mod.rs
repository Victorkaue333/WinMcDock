//! Application and window identity.

use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Stable identity of an application, used to group windows and match pins.
///
/// Normalized form: an executable path in lowercase, or an AppUserModelID kept verbatim.
/// Lowercasing paths matches Windows' case-insensitive file system; the Linux adapter
/// (Phase 7) will use desktop-entry ids instead of raw paths.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub struct AppId(String);

impl AppId {
    /// Identity of a classic desktop app, from the full path of its executable.
    /// Lowercased, without the `\\?\` long-path prefix, so the same file always compares equal.
    pub fn from_executable_path(path: &str) -> Self {
        let p = path.trim();
        let p = p.strip_prefix(r"\\?\").unwrap_or(p);
        Self(p.to_lowercase())
    }

    /// Identity of a packaged/registered app, from its AppUserModelID.
    pub fn from_app_user_model_id(id: &str) -> Self {
        Self(id.trim().to_owned())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Human-readable name used until the catalog provides a real one:
    /// the executable file stem, or the application part of an AppUserModelID.
    pub fn fallback_name(&self) -> &str {
        let s = self.0.as_str();
        if let Some((_, app)) = s.rsplit_once('!') {
            return app;
        }
        let file = s.rsplit(['\\', '/']).next().unwrap_or(s);
        file.strip_suffix(".exe").unwrap_or(file)
    }
}

impl From<String> for AppId {
    /// Persisted ids were normalized when created, so they are only trimmed here: guessing
    /// the kind would lowercase AppUserModelIDs that look like paths (`{GUID}\App.exe`).
    fn from(s: String) -> Self {
        Self(s.trim().to_owned())
    }
}

impl From<AppId> for String {
    fn from(id: AppId) -> Self {
        id.0
    }
}

impl fmt::Display for AppId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// How the platform starts an application.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LaunchTarget {
    Executable {
        path: PathBuf,
        #[serde(default)]
        args: Vec<String>,
    },
    Shortcut {
        path: PathBuf,
    },
    AppUserModelId {
        id: String,
    },
}

/// A user-pinned application, persisted in the config in user order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinnedApp {
    pub app_id: AppId,
    pub display_name: String,
    pub target: LaunchTarget,
}

impl PinnedApp {
    /// Whether `window` belongs to this pin by identity: the same AppId (AppUserModelID, or
    /// the exe path of a window without one). This is how the taskbar groups.
    pub fn owns_by_identity(&self, window: &WindowInfo) -> bool {
        self.app_id == window.app_id
    }

    /// Weaker match through the pin's executable (its exe-path id or its target): the same
    /// exe, or a launcher-style pin (Squirrel's `Update.exe --processStart Discord.exe`)
    /// whose folder holds the window's exe and whose arguments name it.
    /// `DockState::owner_of` limits this to one AppUserModelID group per pin, so browser
    /// profiles with their own ids stay apart.
    pub fn owns_by_exe(&self, window: &WindowInfo) -> bool {
        let win_exe = window.exe.as_ref().unwrap_or(&window.app_id);
        if *win_exe == self.app_id {
            return true;
        }
        let LaunchTarget::Executable { path, args } = &self.target else {
            return false;
        };
        let pin_exe = AppId::from_executable_path(&path.to_string_lossy());
        pin_exe == *win_exe
            || pin_exe == window.app_id
            || launched_by(pin_exe.as_str(), args, win_exe.as_str())
    }

    /// Either kind of match (see `owns_by_identity`, `owns_by_exe`).
    pub fn owns(&self, window: &WindowInfo) -> bool {
        self.owns_by_identity(window) || self.owns_by_exe(window)
    }
}

/// A launcher in `dir\launcher.exe` (Squirrel stub) starts `dir\...\app.exe`: the window
/// exe lies under the launcher's folder and either has the launcher's file name
/// (`GitHubDesktop.exe` -> `app-4.0.0\GitHubDesktop.exe`) or is named in its arguments
/// (`--processStart Discord.exe`). Both conditions, so a pin never takes an unrelated app
/// that merely lives in the same folder (e.g. everything under `C:\Windows`).
fn launched_by(launcher: &str, args: &[String], window_exe: &str) -> bool {
    let (Some((dir, own)), Some((_, file))) =
        (launcher.rsplit_once('\\'), window_exe.rsplit_once('\\'))
    else {
        return false;
    };
    let under = window_exe
        .strip_prefix(dir)
        .is_some_and(|rest| rest.starts_with('\\'));
    under
        && (own == file
            || args.iter().any(|a| {
                let a = a.trim_matches('"').to_lowercase();
                a == file || a.ends_with(&format!("\\{file}"))
            }))
}

/// Opaque platform window handle. Only the adapter knows what it maps to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowId(pub u64);

/// A top-level application window as reported by the platform.
#[derive(Clone, PartialEq, Eq)]
pub struct WindowInfo {
    pub id: WindowId,
    pub app_id: AppId,
    /// Personal data: never log at info level or above.
    pub title: String,
    pub is_minimized: bool,
    pub is_foreground: bool,
    /// Exe-path identity of the owning process when readable, also when `app_id` is an
    /// AppUserModelID (pin matching and icon fallback).
    pub exe: Option<AppId>,
}

impl fmt::Debug for WindowInfo {
    // The title is redacted so `?window` in a log line cannot leak it.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WindowInfo")
            .field("id", &self.id)
            .field("app_id", &self.app_id)
            .field("title_len", &self.title.chars().count())
            .field("is_minimized", &self.is_minimized)
            .field("is_foreground", &self.is_foreground)
            .field("exe", &self.exe)
            .finish()
    }
}

impl WindowInfo {
    /// The window carries an explicit AppUserModelID (its id is not its exe path).
    pub fn has_own_aumid(&self) -> bool {
        let id = self.app_id.as_str();
        let is_path = id.as_bytes().get(1) == Some(&b':') || id.starts_with(r"\\");
        !is_path && self.exe.as_ref() != Some(&self.app_id)
    }
}

/// An application with at least one window, as in a full platform snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningApp {
    pub app_id: AppId,
    pub windows: Vec<WindowInfo>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn executable_ids_are_lowercased_and_trimmed() {
        let id = AppId::from_executable_path("  C:\\Program Files\\App\\App.EXE ");
        assert_eq!(id.as_str(), "c:\\program files\\app\\app.exe");
        assert_eq!(id.fallback_name(), "app");
    }

    #[test]
    fn aumid_is_kept_verbatim() {
        let id = AppId::from_app_user_model_id("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App");
        assert_eq!(id.as_str(), "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App");
        assert_eq!(id.fallback_name(), "App");
    }

    #[test]
    fn serde_roundtrip_is_identity() {
        for id in [
            AppId::from_executable_path("C:\\Tools\\X.exe"),
            AppId::from_app_user_model_id("{6D809377-6AF0-444B-8957-A3773F02200E}\\App\\App.EXE"),
            AppId::from_app_user_model_id("Contoso.App_abc!Main"),
        ] {
            let json = serde_json::to_string(&id).unwrap();
            assert_eq!(serde_json::from_str::<AppId>(&json).unwrap(), id);
        }
    }

    #[test]
    fn window_debug_redacts_title() {
        let w = WindowInfo {
            id: WindowId(1),
            app_id: AppId::from_executable_path("a.exe"),
            title: "secret document.txt".into(),
            is_minimized: false,
            is_foreground: false,
            exe: None,
        };
        assert!(!format!("{w:?}").contains("secret"));
    }
}
