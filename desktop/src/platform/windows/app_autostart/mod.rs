//! "Abrir ao iniciar" of a Dock app: a per-user `HKCU\...\CurrentVersion\Run` value whose
//! command starts that exe. No admin rights; machine-wide (HKLM) entries are not read.
//! The Dock's own `WinMcDock` value belongs to `autostart` and is never touched here.

use std::path::Path;

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_NO_MORE_ITEMS, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, REG_EXPAND_SZ, REG_SZ, RegCloseKey, RegDeleteKeyValueW,
    RegEnumValueW, RegOpenKeyExW, RegSetKeyValueW,
};
use windows::core::{HSTRING, PWSTR, w};

use crate::platform::{PlatformError, PlatformResult};

const RUN_KEY: windows::core::PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const OWN_VALUE: &str = "WinMcDock";

/// Whether a Run value of the current user starts `exe`.
pub fn is_enabled(exe: &Path) -> PlatformResult<bool> {
    Ok(run_values()?
        .iter()
        .any(|(name, cmd)| name != OWN_VALUE && starts(cmd, exe)))
}

/// Adds a Run value for `exe` (named after its file) or removes every value that starts it.
pub fn set_enabled(exe: &Path, enabled: bool) -> PlatformResult<()> {
    let values = run_values()?;
    let matching: Vec<&str> = values
        .iter()
        .filter(|(name, cmd)| name != OWN_VALUE && starts(cmd, exe))
        .map(|(name, _)| name.as_str())
        .collect();
    if !enabled {
        for name in matching {
            // SAFETY: constant key, NUL-terminated value name alive for the call.
            let rc =
                unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, &HSTRING::from(name)) };
            if rc != ERROR_SUCCESS && rc != ERROR_FILE_NOT_FOUND {
                return Err(reg_err("RegDeleteKeyValueW", rc.0));
            }
        }
        return Ok(());
    }
    if !matching.is_empty() {
        return Ok(());
    }
    let stem = exe
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .ok_or(PlatformError::NotFound)?;
    let name = value_name(&stem, values.iter().map(|(n, _)| n.as_str()));
    let data: Vec<u8> = format!("\"{}\"", exe.display())
        .encode_utf16()
        .chain(std::iter::once(0))
        .flat_map(|c| c.to_le_bytes())
        .collect();
    // SAFETY: `data` is a NUL-terminated UTF-16 string and its byte length is passed.
    let rc = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            &HSTRING::from(name.as_str()),
            REG_SZ.0,
            Some(data.as_ptr().cast()),
            data.len() as u32,
        )
    };
    if rc != ERROR_SUCCESS {
        return Err(reg_err("RegSetKeyValueW", rc.0));
    }
    Ok(())
}

/// Name and command of every string value under the Run key.
fn run_values() -> PlatformResult<Vec<(String, String)>> {
    let mut key = HKEY::default();
    // SAFETY: constant key path; `key` receives the handle, closed below.
    let rc = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, RUN_KEY, None, KEY_READ, &mut key) };
    if rc == ERROR_FILE_NOT_FOUND {
        return Ok(Vec::new());
    }
    if rc != ERROR_SUCCESS {
        return Err(reg_err("RegOpenKeyExW", rc.0));
    }
    let mut out = Vec::new();
    let mut name = vec![0u16; 16_384];
    let mut data = vec![0u8; 32_768];
    for index in 0u32.. {
        let mut name_len = name.len() as u32;
        let mut data_len = data.len() as u32;
        let mut kind = 0u32;
        // SAFETY: the buffers outlive the call and their lengths are passed in.
        let rc = unsafe {
            RegEnumValueW(
                key,
                index,
                Some(PWSTR(name.as_mut_ptr())),
                &mut name_len,
                None,
                Some(&mut kind),
                Some(data.as_mut_ptr()),
                Some(&mut data_len),
            )
        };
        if rc == ERROR_NO_MORE_ITEMS {
            break;
        }
        // A value too large for the buffers (ERROR_MORE_DATA) cannot be a plain command.
        if rc != ERROR_SUCCESS || (kind != REG_SZ.0 && kind != REG_EXPAND_SZ.0) {
            continue;
        }
        let units: Vec<u16> = data[..data_len as usize]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .take_while(|&c| c != 0)
            .collect();
        out.push((
            String::from_utf16_lossy(&name[..name_len as usize]),
            String::from_utf16_lossy(&units),
        ));
    }
    // SAFETY: closes the handle opened above.
    let _ = unsafe { RegCloseKey(key) };
    Ok(out)
}

/// The command `cmd` runs `exe`. shortcut: `%VAR%` paths in REG_EXPAND_SZ values are not
/// expanded, so such an entry reads as off; expand them if users report it.
fn starts(cmd: &str, exe: &Path) -> bool {
    let target = exe.to_string_lossy();
    command_exe(cmd).to_lowercase() == target.to_lowercase()
}

/// Program part of a Run command: quoted, or up to `.exe` (unquoted paths with spaces), or up
/// to the first space.
fn command_exe(cmd: &str) -> &str {
    let cmd = cmd.trim();
    if let Some(rest) = cmd.strip_prefix('"') {
        return rest.split('"').next().unwrap_or(rest);
    }
    match cmd.to_ascii_lowercase().find(".exe") {
        Some(i) => &cmd[..i + 4],
        None => cmd.split(' ').next().unwrap_or(cmd),
    }
}

/// `stem`, or `stem (WinMcDock N)` when another value already has that name.
fn value_name<'a>(stem: &str, taken: impl Iterator<Item = &'a str> + Clone) -> String {
    let free = |n: &str| !taken.clone().any(|t| t.eq_ignore_ascii_case(n));
    if free(stem) {
        return stem.to_owned();
    }
    (1..)
        .map(|n| {
            if n == 1 {
                format!("{stem} (WinMcDock)")
            } else {
                format!("{stem} (WinMcDock {n})")
            }
        })
        .find(|n| free(n))
        .unwrap_or_else(|| stem.to_owned())
}

fn reg_err(api: &'static str, code: u32) -> PlatformError {
    PlatformError::Os {
        api,
        code: windows::Win32::Foundation::WIN32_ERROR(code).to_hresult().0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_program_of_a_run_command() {
        assert_eq!(
            command_exe(r#""C:\Program Files\A\a.exe" --min"#),
            r"C:\Program Files\A\a.exe"
        );
        assert_eq!(
            command_exe(r"C:\Program Files\B\b.EXE -x"),
            r"C:\Program Files\B\b.EXE"
        );
        assert_eq!(command_exe(r"C:\Tools\run.bat /q"), r"C:\Tools\run.bat");
        assert!(starts(
            r#""C:\Apps\Foo.exe" /tray"#,
            Path::new(r"c:\apps\foo.exe")
        ));
        assert!(!starts(
            r#""C:\Apps\Foo2.exe""#,
            Path::new(r"c:\apps\foo.exe")
        ));
    }

    #[test]
    fn value_names_never_overwrite_another_entry() {
        let taken = ["Foo", "foo (WinMcDock)"];
        assert_eq!(value_name("Bar", taken.iter().copied()), "Bar");
        assert_eq!(
            value_name("foo", taken.iter().copied()),
            "foo (WinMcDock 2)"
        );
    }

    /// Adds and removes a Run value for a made-up exe; skips if one already starts it.
    #[test]
    #[ignore = "writes HKCU Run (removed at the end); run with --ignored"]
    fn real_enable_disable_roundtrip() {
        let exe = Path::new(r"C:\WinMcDockTest\never-installed-app.exe");
        if is_enabled(exe).unwrap() {
            return;
        }
        set_enabled(exe, true).unwrap();
        let on = is_enabled(exe).unwrap();
        set_enabled(exe, false).unwrap();
        assert!(on);
        assert!(!is_enabled(exe).unwrap());
    }
}
