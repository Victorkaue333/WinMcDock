//! `AppCatalog`: installed apps from the Shell `AppsFolder` (Start menu shortcuts and
//! packaged apps in one list). Blocking; call from a worker thread.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, KF_FLAG_DEFAULT,
    SHGetKnownFolderItem, SHGetKnownFolderPath, SIGDN, SIGDN_NORMALDISPLAY,
    SIGDN_PARENTRELATIVEPARSING,
};
use windows::core::GUID;

use super::WindowsPlatform;
use super::{ensure_com, is_file_path, os_err};
use crate::core::{AppId, LaunchTarget};
use crate::platform::{AppCatalog, CatalogEntry, PlatformResult};

impl AppCatalog for WindowsPlatform {
    fn installed_apps(&self) -> PlatformResult<Vec<CatalogEntry>> {
        ensure_com();
        // SAFETY: known folder id constant; no impersonation token.
        let folder: IShellItem =
            unsafe { SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None) }
                .map_err(os_err("SHGetKnownFolderItem"))?;
        // SAFETY: BHID_EnumItems on a folder item yields IEnumShellItems.
        let items: IEnumShellItems = unsafe { folder.BindToHandler(None, &BHID_EnumItems) }
            .map_err(os_err("IShellItem::BindToHandler"))?;

        let mut raw = Vec::new();
        loop {
            let mut slot = [None];
            let mut fetched = 0u32;
            // SAFETY: one-element output slot; S_FALSE (end) comes back as Ok with 0 fetched.
            unsafe { items.Next(&mut slot, Some(&mut fetched)) }
                .map_err(os_err("IEnumShellItems::Next"))?;
            let Some(item) = slot[0].take().filter(|_| fetched == 1) else {
                break;
            };
            match (
                display_name(&item, SIGDN_NORMALDISPLAY),
                display_name(&item, SIGDN_PARENTRELATIVEPARSING),
            ) {
                (Some(name), Some(parsing)) => {
                    let parsing = known_folder_exe(&parsing).unwrap_or(parsing);
                    raw.push((name, parsing));
                }
                _ => tracing::debug!("AppsFolder item without a name; skipped"),
            }
        }
        Ok(build_entries(raw))
    }
}

fn display_name(item: &IShellItem, kind: SIGDN) -> Option<String> {
    // SAFETY: on success the Shell allocates the string with CoTaskMemAlloc; freed below.
    let p = unsafe { item.GetDisplayName(kind) }.ok()?;
    // SAFETY: `p` is a valid NUL-terminated wide string until freed.
    let s = unsafe { p.to_string() }.ok();
    // SAFETY: `p` came from the Shell allocator and is not used after this.
    unsafe { CoTaskMemFree(Some(p.0 as *const _)) };
    s
}

/// `{KNOWNFOLDERID}\rel\path` → (folder id, relative path). Packaged AUMIDs (`PFN!App`)
/// and anything else → `None`.
fn split_known_folder(aumid: &str) -> Option<(GUID, &str)> {
    let rest = aumid.strip_prefix('{')?;
    let (id, rel) = rest.split_once("}\\")?;
    if rel.is_empty() || aumid.contains('!') {
        return None;
    }
    Some((GUID::try_from(id).ok()?, rel))
}

/// Full path of a `{KNOWNFOLDERID}\…\x.exe` AUMID when it names an existing `.exe`, so
/// the entry gets the same identity as the window of that exe (`window_manager`).
fn known_folder_exe(aumid: &str) -> Option<String> {
    let (id, rel) = split_known_folder(aumid)?;
    if !Path::new(rel)
        .extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("exe"))
    {
        return None;
    }
    // SAFETY: valid folder id; no impersonation token. The string is freed below.
    let p = unsafe { SHGetKnownFolderPath(&id, KF_FLAG_DEFAULT, None) }
        .inspect_err(|e| tracing::debug!(aumid, code = e.code().0, "known folder unresolved"))
        .ok()?;
    // SAFETY: `p` is a valid NUL-terminated wide string until freed.
    let dir = unsafe { p.to_string() }.ok();
    // SAFETY: `p` came from the Shell allocator and is not used after this.
    unsafe { CoTaskMemFree(Some(p.0 as *const _)) };
    let full = Path::new(&dir?).join(rel);
    full.is_file().then(|| full.to_string_lossy().into_owned())
}

/// One entry per app identity, sorted by name. The AppsFolder parsing name is either an
/// absolute file path or an AppUserModelID (packaged `PFN!App`, or `{KNOWNFOLDER}\rel\path`).
fn build_entries(raw: Vec<(String, String)>) -> Vec<CatalogEntry> {
    let mut seen = HashSet::new();
    let mut out: Vec<CatalogEntry> = raw
        .into_iter()
        .filter_map(|(name, parsing)| entry(name.trim(), parsing.trim()))
        .filter(|e| seen.insert(e.app_id.as_str().to_lowercase()))
        .collect();
    out.sort_by_key(|e| e.name.to_lowercase());
    out
}

fn entry(name: &str, parsing: &str) -> Option<CatalogEntry> {
    if name.is_empty() || parsing.is_empty() {
        return None;
    }
    let (target, app_id) = if is_file_path(parsing) {
        let path = PathBuf::from(parsing);
        let is_exe = path
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("exe"));
        let target = if is_exe {
            LaunchTarget::Executable {
                path,
                args: Vec::new(),
            }
        } else {
            // .lnk, .url, documents: opened by the Shell like a shortcut.
            LaunchTarget::Shortcut { path }
        };
        (target, AppId::from_executable_path(parsing))
    } else {
        (
            LaunchTarget::AppUserModelId {
                id: parsing.to_owned(),
            },
            AppId::from_app_user_model_id(parsing),
        )
    };
    Some(CatalogEntry {
        name: name.to_owned(),
        target,
        app_id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(items: &[(&str, &str)]) -> Vec<(String, String)> {
        items
            .iter()
            .map(|(a, b)| ((*a).into(), (*b).into()))
            .collect()
    }

    #[test]
    fn classifies_and_dedups() {
        let out = build_entries(raw(&[
            (
                "Notepad",
                r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\notepad.exe",
            ),
            (
                "Calculator",
                "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App",
            ),
            (
                "Calculator",
                "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App",
            ),
            ("Tool", r"C:\Tools\Tool.exe"),
            ("Tool dup", r"c:\tools\tool.exe"),
            ("Guide", r"C:\Docs\guide.lnk"),
            ("", "Empty!Name"),
        ]));
        let names: Vec<_> = out.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["Calculator", "Guide", "Notepad", "Tool"]);
        assert!(matches!(out[0].target, LaunchTarget::AppUserModelId { .. }));
        assert!(matches!(out[1].target, LaunchTarget::Shortcut { .. }));
        assert!(matches!(out[2].target, LaunchTarget::AppUserModelId { .. }));
        assert!(matches!(out[3].target, LaunchTarget::Executable { .. }));
        assert_eq!(out[3].app_id.as_str(), r"c:\tools\tool.exe");
    }

    #[test]
    fn splits_known_folder_aumids() {
        let (id, rel) =
            split_known_folder(r"{6D809377-6AF0-444B-8957-A3773F02200E}\WinRAR\WinRAR.exe")
                .unwrap();
        assert_eq!(id, GUID::from_u128(0x6D809377_6AF0_444B_8957_A3773F02200E));
        assert_eq!(rel, r"WinRAR\WinRAR.exe");
        for not_known_folder in [
            "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App",
            "Microsoft.AutoGenerated.{3F15AA6F-1190-B245-3B25-60EFE2893280}",
            r"C:\Tools\Tool.exe",
            r"{6D809377-6AF0-444B-8957-A3773F02200E}\",
            r"{not-a-guid}\x.exe",
            r"{6D809377-6AF0-444B-8957-A3773F02200E}x.exe",
        ] {
            assert!(
                split_known_folder(not_known_folder).is_none(),
                "{not_known_folder}"
            );
        }
    }

    #[test]
    fn known_folder_non_exe_stays_aumid() {
        assert!(
            known_folder_exe(r"{6D809377-6AF0-444B-8957-A3773F02200E}\WinRAR\WinRAR.chm").is_none()
        );
        assert!(known_folder_exe("Contoso.App_abc!Main").is_none());
    }

    #[test]
    #[ignore = "real Shell AppsFolder; run with --ignored"]
    fn real_catalog() {
        let t0 = std::time::Instant::now();
        let apps = WindowsPlatform.installed_apps().unwrap();
        let elapsed = t0.elapsed();
        let packaged = apps
            .iter()
            .filter(|e| e.app_id.as_str().contains('!'))
            .count();
        let exes = apps
            .iter()
            .filter(|e| matches!(e.target, LaunchTarget::Executable { .. }))
            .count();
        let known_folder = apps
            .iter()
            .filter(|e| split_known_folder(e.app_id.as_str()).is_some())
            .count();
        println!(
            "catalog: {} apps in {elapsed:?} (packaged {packaged}, executable {exes}, other {}; \
             unresolved {{KNOWNFOLDER}} AUMIDs {known_folder})",
            apps.len(),
            apps.len() - packaged - exes
        );
        for e in apps.iter().take(8) {
            println!("  {} -> {:?}", e.name, e.target);
        }
        assert!(!apps.is_empty());
    }
}
