//! Pins of the native taskbar, for the first run and "Importar da barra do Windows": the
//! `.lnk` files Explorer keeps in `User Pinned\TaskBar`. The real order lives in the Taskband
//! registry blob, which is undocumented, so the order here is the files' creation time; the
//! user reorders by dragging.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree, IPersistFile, STGM_READ,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{
    IShellItem, IShellLinkW, SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY, ShellLink,
};
use windows::core::{HSTRING, Interface};

use super::is_file_path;
use super::window_manager::{ComApartment, PKEY_APP_USER_MODEL_ID};
use crate::core::{AppId, LaunchTarget, PinnedApp};

const EXPLORER_AUMID: &str = "Microsoft.Windows.Explorer";

/// What a pinned `.lnk` says about its app.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct Link {
    /// Target path (empty for links to shell items such as packaged apps).
    target: String,
    args: String,
    aumid: Option<String>,
}

/// Taskbar pins in creation order; empty when the folder is missing or empty. Blocking (COM
/// and file reads); call from a worker.
pub fn taskbar_pins() -> Vec<PinnedApp> {
    let Some(dir) = std::env::var_os("APPDATA").map(|a| {
        PathBuf::from(a).join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar")
    }) else {
        return Vec::new();
    };
    let mut links: Vec<(std::time::SystemTime, PathBuf)> = match std::fs::read_dir(&dir) {
        Ok(rd) => rd
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")))
            .filter_map(|p| {
                let created = std::fs::metadata(&p).and_then(|m| m.created()).ok()?;
                Some((created, p))
            })
            .collect(),
        Err(e) => {
            tracing::info!(error = %e, "no native taskbar pins folder");
            return Vec::new();
        }
    };
    links.sort();
    let _com = ComApartment::enter();
    let mut pins: Vec<PinnedApp> = Vec::new();
    for (_, lnk) in links {
        let Some(link) = read_link(&lnk) else {
            tracing::debug!("unreadable taskbar pin skipped");
            continue;
        };
        let name = display_name(&lnk).unwrap_or_else(|| {
            lnk.file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default()
        });
        if let Some(pin) = pin_from_link(&name, &link)
            && !pins.iter().any(|p| p.app_id == pin.app_id)
        {
            pins.push(pin);
        }
    }
    tracing::info!(pins = pins.len(), "native taskbar pins read");
    pins
}

/// Executable target for a pin saved without one, so its windows match it by exe too: a
/// `.lnk` target resolves to its exe (with arguments); an AppUserModelID target takes the exe
/// of the shortcut carrying that id (`by_aumid`); File Explorer's id becomes `explorer.exe`.
/// `None` when there is nothing better (Store apps, URLs). Blocking; call from a worker.
pub fn exe_target_for(
    target: &LaunchTarget,
    by_aumid: &HashMap<String, LaunchTarget>,
) -> Option<LaunchTarget> {
    let lnk = match target {
        LaunchTarget::Shortcut { path } => path,
        LaunchTarget::AppUserModelId { id } if id == EXPLORER_AUMID => {
            let link = Link {
                aumid: Some(id.clone()),
                ..Link::default()
            };
            return pin_from_link("x", &link).map(|p| p.target);
        }
        LaunchTarget::AppUserModelId { id } => return by_aumid.get(&id.to_lowercase()).cloned(),
        _ => return None,
    };
    let _com = ComApartment::enter();
    exe_target(&read_link(lnk)?)
}

/// AppUserModelID (lowercase) -> exe target, from the taskbar pins and the Start menu
/// shortcuts (user's, then all users'). Pins saved from the app catalog carry only the id;
/// this is where their exe comes from. Blocking (walks folders, reads links); call from a worker.
pub fn exe_targets_by_aumid() -> HashMap<String, LaunchTarget> {
    let start = r"Microsoft\Windows\Start Menu\Programs";
    let dirs: Vec<PathBuf> = [
        std::env::var_os("APPDATA").map(|a| {
            PathBuf::from(a).join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar")
        }),
        std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join(start)),
        std::env::var_os("PROGRAMDATA").map(|a| PathBuf::from(a).join(start)),
    ]
    .into_iter()
    .flatten()
    .collect();
    let _com = ComApartment::enter();
    let mut out = HashMap::new();
    let mut stack = dirs;
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for p in rd.filter_map(Result::ok).map(|e| e.path()) {
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk"))
                && let Some(link) = read_link(&p)
                && let (Some(id), Some(t)) = (link.aumid.as_deref(), exe_target(&link))
            {
                out.entry(id.to_lowercase()).or_insert(t);
            }
        }
    }
    tracing::debug!(ids = out.len(), "shortcut AppUserModelIDs indexed");
    out
}

fn exe_target(link: &Link) -> Option<LaunchTarget> {
    let exe = link.target.trim();
    (is_file_path(exe) && exe.to_lowercase().ends_with(".exe")).then(|| LaunchTarget::Executable {
        path: exe.into(),
        args: split_args(&link.args),
    })
}

/// Pure part: identity and launch target of one pinned link. The AppUserModelID is the
/// identity when present (it groups the app's windows, Store apps such as WhatsApp included);
/// an exe target is kept as the launch target so windows without that id still match.
fn pin_from_link(name: &str, link: &Link) -> Option<PinnedApp> {
    let name = name.trim();
    let exe =
        Some(link.target.trim()).filter(|t| is_file_path(t) && t.to_lowercase().ends_with(".exe"));
    let aumid = link
        .aumid
        .as_deref()
        .map(str::trim)
        .filter(|a| !a.is_empty());
    if name.is_empty() {
        return None;
    }
    // File Explorer's link points at a shell item, not an exe; its windows report explorer.exe.
    let explorer = std::env::var("WINDIR")
        .map(|w| format!(r"{w}\explorer.exe"))
        .unwrap_or_else(|_| r"C:\Windows\explorer.exe".into());
    let exe = exe.or_else(|| (aumid == Some(EXPLORER_AUMID)).then_some(explorer.as_str()));
    // The exe stays the target (not the .lnk) so its windows match the pin by executable
    // too, and the pin survives the user unpinning it from the taskbar later.
    let exe_target = |path: &str| LaunchTarget::Executable {
        path: path.into(),
        args: split_args(&link.args),
    };
    let (app_id, target) = match (aumid, exe) {
        (Some(id), Some(path)) => (AppId::from_app_user_model_id(id), exe_target(path)),
        (Some(id), None) => (
            AppId::from_app_user_model_id(id),
            LaunchTarget::AppUserModelId { id: id.to_owned() },
        ),
        (None, Some(path)) => (AppId::from_executable_path(path), exe_target(path)),
        (None, None) => return None,
    };
    Some(PinnedApp {
        app_id,
        display_name: name.to_owned(),
        target,
    })
}

/// Splits a shortcut's argument string: whitespace separates, double quotes group.
/// shortcut: backslash-before-quote escapes (CommandLineToArgvW rules) are not handled;
/// switch to `CommandLineToArgvW` if a pinned app needs them.
fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let (mut cur, mut quoted, mut any) = (String::new(), false, false);
    for c in s.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            c if c.is_whitespace() && !quoted => {
                if any {
                    out.push(std::mem::take(&mut cur));
                    any = false;
                }
            }
            c => {
                cur.push(c);
                any = true;
            }
        }
    }
    if any {
        out.push(cur);
    }
    out
}

fn read_link(lnk: &Path) -> Option<Link> {
    // SAFETY: COM activation of the documented ShellLink class on this STA thread; buffers
    // outlive the calls that fill them; the PROPVARIANT and the allocated string are freed
    // with the allocators that produced them.
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let file: IPersistFile = link.cast().ok()?;
        file.Load(&HSTRING::from(lnk.as_os_str()), STGM_READ).ok()?;
        let text = |buf: &[u16]| {
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            String::from_utf16_lossy(&buf[..len])
        };
        let mut path = [0u16; 1024];
        let target = match link.GetPath(&mut path, std::ptr::null_mut(), 0) {
            Ok(()) => text(&path),
            Err(_) => String::new(),
        };
        let mut args = [0u16; 2048];
        let args = match link.GetArguments(&mut args) {
            Ok(()) => text(&args),
            Err(_) => String::new(),
        };
        let aumid = link.cast::<IPropertyStore>().ok().and_then(|store| {
            let mut value = store.GetValue(&PKEY_APP_USER_MODEL_ID).ok()?;
            let s = PropVariantToStringAlloc(&value);
            let _ = PropVariantClear(&mut value);
            let s = s.ok()?;
            let out = s.to_string().ok();
            CoTaskMemFree(Some(s.0 as *const _));
            out.filter(|s| !s.is_empty())
        });
        Some(Link {
            target,
            args,
            aumid,
        })
    }
}

/// Localized name Explorer shows for the link ("Explorador de Arquivos", not the file name).
fn display_name(lnk: &Path) -> Option<String> {
    // SAFETY: plain shell calls on this STA thread; the returned string is freed after copying.
    unsafe {
        let item: IShellItem =
            SHCreateItemFromParsingName(&HSTRING::from(lnk.as_os_str()), None).ok()?;
        let name = item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?;
        let out = name.to_string().ok();
        CoTaskMemFree(Some(name.0 as *const _));
        out.filter(|s| !s.trim().is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(target: &str, args: &str, aumid: Option<&str>) -> Link {
        Link {
            target: target.into(),
            args: args.into(),
            aumid: aumid.map(Into::into),
        }
    }

    #[test]
    fn pins_from_links() {
        let plain = pin_from_link("Notepad++", &link(r"C:\npp\notepad++.exe", "", None)).unwrap();
        assert_eq!(plain.app_id.as_str(), r"c:\npp\notepad++.exe");
        assert!(matches!(plain.target, LaunchTarget::Executable { .. }));

        let edge = pin_from_link(
            "Microsoft Edge",
            &link(
                r"C:\Edge\msedge.exe",
                "--profile-directory=Default",
                Some("MSEdge"),
            ),
        )
        .unwrap();
        assert_eq!(edge.app_id.as_str(), "MSEdge");
        assert_eq!(
            edge.target,
            LaunchTarget::Executable {
                path: r"C:\Edge\msedge.exe".into(),
                args: vec!["--profile-directory=Default".into()]
            }
        );
        assert_eq!(
            split_args(r#"--processStart "Discord.exe"  --a="b c" "#),
            ["--processStart", "Discord.exe", "--a=b c"]
        );

        let store = pin_from_link(
            "WhatsApp",
            &link("", "", Some("5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App")),
        )
        .unwrap();
        assert_eq!(
            store.app_id.as_str(),
            "5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App"
        );
        assert!(matches!(store.target, LaunchTarget::AppUserModelId { .. }));

        let explorer = pin_from_link(
            "Explorador de Arquivos",
            &link(
                r"C:\Windows\explorer.exe",
                "",
                Some("Microsoft.Windows.Explorer"),
            ),
        )
        .unwrap();
        assert_eq!(explorer.app_id.as_str(), "Microsoft.Windows.Explorer");
        assert!(matches!(explorer.target, LaunchTarget::Executable { .. }));

        let shell_explorer = pin_from_link(
            "Explorador de Arquivos",
            &link("", "", Some("Microsoft.Windows.Explorer")),
        )
        .unwrap();
        assert!(
            matches!(&shell_explorer.target, LaunchTarget::Executable { path, .. }
                if path.to_string_lossy().to_lowercase().ends_with(r"\explorer.exe")),
            "{:?}",
            shell_explorer.target
        );
        assert!(pin_from_link("Doc", &link(r"C:\x\a.pdf", "", None)).is_none());
        assert!(pin_from_link(" ", &link(r"C:\x\a.exe", "", None)).is_none());
    }

    /// Reads the real folder (no writes). Run by hand: `cargo test taskbar_pins -- --ignored`.
    #[test]
    #[ignore = "reads the user's taskbar pins"]
    fn reads_the_native_pins() {
        let dir = PathBuf::from(std::env::var_os("APPDATA").unwrap())
            .join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar");
        let _com = ComApartment::enter();
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            println!("LNK {:?} | {:?}", e.file_name(), read_link(&e.path()));
        }
        for p in taskbar_pins() {
            println!("PIN {} | {} | {:?}", p.display_name, p.app_id, p.target);
        }
        let by_aumid = exe_targets_by_aumid();
        let windows = super::super::window_manager::app_windows(0).unwrap();
        for w in &windows {
            println!(
                "WIN {} | {:?} | icon {:?}",
                w.app_id,
                w.exe,
                super::super::icons::window_icon_resource(w.id)
            );
        }
        // The user's saved pins as the Dock will see them after the startup upgrade.
        let cfg =
            PathBuf::from(std::env::var_os("APPDATA").unwrap()).join(r"WinMcDock\config.json");
        let Ok(text) = std::fs::read_to_string(cfg) else {
            return;
        };
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        let pins: Vec<PinnedApp> = serde_json::from_value(v["pinned"].clone()).unwrap();
        let pins: Vec<PinnedApp> = pins
            .into_iter()
            .map(|mut p| {
                if let Some(t) = exe_target_for(&p.target, &by_aumid) {
                    p.target = t;
                }
                p
            })
            .collect();
        let mut state = crate::core::DockState::default();
        state.set_pinned(pins.clone());
        for w in &windows {
            state.apply(&crate::core::PlatformEvent::WindowCreated(w.clone()));
        }
        for i in state.items() {
            if let crate::core::DockItem::App(a) = i {
                let target = pins
                    .iter()
                    .find(|p| p.app_id == a.app_id)
                    .map(|p| &p.target);
                println!(
                    "ITEM pinned={} windows={} | {} | {:?}",
                    a.pinned,
                    a.windows.len(),
                    a.app_id,
                    target
                );
                // Same order as the Dock's icon worker: window, app/target, running exe.
                use crate::platform::IconSource;
                let wp = super::super::WindowsPlatform;
                let look = |r: crate::platform::PlatformResult<crate::core::RgbaImage>| match r {
                    Ok(i) if i.pixels().as_chunks::<4>().0.iter().all(|p| p[3] == 0) => {
                        "BLANK".to_owned()
                    }
                    Ok(i) => format!("ok {}x{}", i.width(), i.height()),
                    Err(e) => format!("err {e}"),
                };
                let win = state.windows_of(&a.app_id).next();
                let res = win.and_then(|w| super::super::icons::window_icon_resource(w.id));
                let window = res
                    .as_deref()
                    .map(|r| look(super::super::icons::icon_from_resource(r, 96)));
                let app = look(match target {
                    Some(t) => wp.icon_for_target(t, 96),
                    None => wp.icon_for_app(&a.app_id, 96),
                });
                let exe = win.and_then(|w| w.exe.clone()).map(|e| {
                    look(wp.icon_for_target(
                        &LaunchTarget::Executable {
                            path: e.as_str().into(),
                            args: Vec::new(),
                        },
                        96,
                    ))
                });
                println!("  ICON window={window:?} app={app} exe={exe:?}");
            }
        }
        let ts = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
            .join(r"Programs\Touch Speaker\Touch Speaker.exe");
        let lnk = PathBuf::from(std::env::var_os("APPDATA").unwrap())
            .join(r"Microsoft\Windows\Start Menu\Programs\Touch Speaker.lnk");
        println!("TOUCH lnk {:?}", read_link(&lnk));
        for t in [
            LaunchTarget::Executable {
                path: ts,
                args: Vec::new(),
            },
            LaunchTarget::Shortcut { path: lnk },
            LaunchTarget::AppUserModelId {
                id: "com.victoralves.touchspeaker".into(),
            },
        ] {
            let r = crate::platform::IconSource::icon_for_target(
                &super::super::WindowsPlatform,
                &t,
                96,
            );
            println!(
                "TOUCH {t:?} -> {:?}",
                r.map(|i| (
                    i.width(),
                    i.pixels()
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .filter(|p| p[3] > 0)
                        .count()
                ))
            );
        }
    }
}
