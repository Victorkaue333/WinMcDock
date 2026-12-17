//! `Autostart`: per-user `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` entry
//! `WinMcDock` = quoted path of the current executable. No admin rights (RF-014).

use std::path::Path;

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::core::w;

use super::WindowsPlatform;
use crate::platform::{Autostart, PlatformError, PlatformResult};

const RUN_KEY: windows::core::PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const VALUE_NAME: windows::core::PCWSTR = w!("WinMcDock");

impl Autostart for WindowsPlatform {
    /// shortcut: true when the value exists, even if it points to an older exe path;
    /// enabling again rewrites it with the current path.
    fn is_enabled(&self) -> PlatformResult<bool> {
        // SAFETY: constant key/value names; size-only query (no data buffer).
        let rc = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                RUN_KEY,
                VALUE_NAME,
                RRF_RT_REG_SZ,
                None,
                None,
                None,
            )
        };
        match rc {
            ERROR_SUCCESS => Ok(true),
            ERROR_FILE_NOT_FOUND => Ok(false),
            e => Err(reg_err("RegGetValueW", e)),
        }
    }

    fn set_enabled(&self, enabled: bool) -> PlatformResult<()> {
        if !enabled {
            // SAFETY: constant key/value names.
            return match unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, VALUE_NAME) } {
                ERROR_SUCCESS | ERROR_FILE_NOT_FOUND => Ok(()),
                e => Err(reg_err("RegDeleteKeyValueW", e)),
            };
        }
        let data = reg_sz_bytes(&run_value(&std::env::current_exe()?));
        // SAFETY: `data` is a NUL-terminated UTF-16 string, its byte length is passed.
        let rc = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN_KEY,
                VALUE_NAME,
                REG_SZ.0,
                Some(data.as_ptr().cast()),
                data.len() as u32,
            )
        };
        match rc {
            ERROR_SUCCESS => Ok(()),
            e => Err(reg_err("RegSetKeyValueW", e)),
        }
    }
}

/// Quoted so paths with spaces start the right file.
fn run_value(exe: &Path) -> String {
    format!("\"{}\"", exe.display())
}

/// REG_SZ payload: UTF-16LE bytes including the terminating NUL.
fn reg_sz_bytes(s: &str) -> Vec<u8> {
    s.encode_utf16()
        .chain(std::iter::once(0u16))
        .flat_map(|c| c.to_le_bytes())
        .collect()
}

fn reg_err(api: &'static str, e: WIN32_ERROR) -> PlatformError {
    tracing::warn!(api, code = e.0, "registry call failed");
    PlatformError::Os {
        api,
        code: e.to_hresult().0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_quoted_value_with_nul() {
        let v = run_value(Path::new(r"C:\Program Files\WinMcDock\windock.exe"));
        assert_eq!(v, r#""C:\Program Files\WinMcDock\windock.exe""#);
        let b = reg_sz_bytes("\"a\"");
        assert_eq!(b, vec![b'"', 0, b'a', 0, b'"', 0, 0, 0]);
    }

    /// Enables, reads, disables and checks the value is gone. Skips if the user already has
    /// a `WinMcDock` Run value, so a real setting is never overwritten or removed.
    #[test]
    #[ignore = "writes HKCU Run (removed at the end); run with --ignored"]
    fn real_enable_disable_roundtrip() {
        struct Cleanup;
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = WindowsPlatform.set_enabled(false);
            }
        }
        let p = WindowsPlatform;
        if p.is_enabled().unwrap() {
            println!("autostart: pre-existing WinMcDock Run value; test skipped");
            return;
        }
        let cleanup = Cleanup;
        p.set_enabled(true).unwrap();
        let on = p.is_enabled().unwrap();
        drop(cleanup);
        let off = p.is_enabled().unwrap();
        println!("autostart: after enable={on}, after disable={off}");
        assert!(on);
        assert!(!off);
    }
}
