//! Per-user directories, resolved from environment variables only (no `dirs` crate).
//! Takes a lookup function so tests never touch the process environment.

use std::path::PathBuf;

const APP_DIR: &str = "WinMcDock";
const XDG_APP_DIR: &str = "winmcdock";

/// `WINMCDOCK_CONFIG_DIR`, else `%APPDATA%\WinMcDock`, else `$XDG_CONFIG_HOME/winmcdock`,
/// else `~/.config/winmcdock`.
pub fn config_dir(env: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let get = |k: &str| env(k).filter(|v| !v.trim().is_empty()).map(PathBuf::from);
    get("WINMCDOCK_CONFIG_DIR")
        .or_else(|| get("APPDATA").map(|p| p.join(APP_DIR)))
        .or_else(|| get("XDG_CONFIG_HOME").map(|p| p.join(XDG_APP_DIR)))
        .or_else(|| get("HOME").map(|p| p.join(".config").join(XDG_APP_DIR)))
}

/// `WINMCDOCK_LOG_DIR`, else `%LOCALAPPDATA%\WinMcDock\logs`, else
/// `$XDG_STATE_HOME/winmcdock/logs`, else `~/.local/state/winmcdock/logs`.
pub fn log_dir(env: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let get = |k: &str| env(k).filter(|v| !v.trim().is_empty()).map(PathBuf::from);
    get("WINMCDOCK_LOG_DIR")
        .or_else(|| get("LOCALAPPDATA").map(|p| p.join(APP_DIR).join("logs")))
        .or_else(|| get("XDG_STATE_HOME").map(|p| p.join(XDG_APP_DIR).join("logs")))
        .or_else(|| {
            get("HOME").map(|p| {
                p.join(".local")
                    .join("state")
                    .join(XDG_APP_DIR)
                    .join("logs")
            })
        })
}

/// `WINMCDOCK_CACHE_DIR`, else `<WINMCDOCK_CONFIG_DIR>/cache` (test override), else
/// `%LOCALAPPDATA%\WinMcDock\cache`, else `$XDG_CACHE_HOME/winmcdock`, else `~/.cache/winmcdock`.
pub fn cache_dir(env: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let get = |k: &str| env(k).filter(|v| !v.trim().is_empty()).map(PathBuf::from);
    get("WINMCDOCK_CACHE_DIR")
        .or_else(|| get("WINMCDOCK_CONFIG_DIR").map(|p| p.join("cache")))
        .or_else(|| get("LOCALAPPDATA").map(|p| p.join(APP_DIR).join("cache")))
        .or_else(|| get("XDG_CACHE_HOME").map(|p| p.join(XDG_APP_DIR)))
        .or_else(|| get("HOME").map(|p| p.join(".cache").join(XDG_APP_DIR)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |k| {
            pairs
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| (*v).to_owned())
        }
    }

    #[test]
    fn override_wins_and_empty_is_unset() {
        let e = env(&[("WINMCDOCK_CONFIG_DIR", "/o"), ("APPDATA", "/a")]);
        assert_eq!(config_dir(e), Some(PathBuf::from("/o")));
        let e = env(&[("WINMCDOCK_CONFIG_DIR", " "), ("APPDATA", "/a")]);
        assert_eq!(config_dir(e), Some(PathBuf::from("/a").join("WinMcDock")));
    }

    #[test]
    fn xdg_fallbacks() {
        let e = env(&[("HOME", "/h")]);
        assert_eq!(config_dir(&e), Some(PathBuf::from("/h/.config/winmcdock")));
        assert_eq!(
            log_dir(&e),
            Some(PathBuf::from("/h/.local/state/winmcdock/logs"))
        );
        assert_eq!(config_dir(env(&[])), None);
    }

    #[test]
    fn cache_dir_follows_config_override() {
        let e = env(&[("WINMCDOCK_CONFIG_DIR", "/o"), ("LOCALAPPDATA", "/l")]);
        assert_eq!(cache_dir(e), Some(PathBuf::from("/o").join("cache")));
        let e = env(&[("LOCALAPPDATA", "/l")]);
        assert_eq!(
            cache_dir(e),
            Some(PathBuf::from("/l").join("WinMcDock").join("cache"))
        );
    }

    #[test]
    fn windows_log_dir() {
        let e = env(&[("LOCALAPPDATA", "/l")]);
        assert_eq!(
            log_dir(e),
            Some(PathBuf::from("/l").join("WinMcDock").join("logs"))
        );
    }
}
