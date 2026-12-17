//! Headless page renders: Slint software renderer on a `MinimalSoftwareWindow`, so nothing
//! appears on screen. It installs its own Slint platform, so run it alone in the process:
//! `WINMCDOCK_RENDER_DIR=<dir> cargo test --lib control_center::render_test -- --ignored --nocapture`
//! Optional filters: `WINMCDOCK_RENDER_PAGES=general,system` (ids from `PAGE_IDS`) and
//! `WINMCDOCK_RENDER_THEMES=dark,light`, `WINMCDOCK_RENDER_HEIGHT=1100` (see below the fold). Output: `<dir>/cc-<page>-<theme>.png`,
//! plus `cc-items-empty-<theme>.png` (no pins) when `items` is rendered.

use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use slint::ComponentHandle;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};

use super::ui::Settings;
use super::ui_test::write_png;
use super::{
    CatalogApp, ControlCenter, ControlCenterHooks, MonitorRow, PAGE_IDS, ProcessSample,
    UpdateFailure, UpdateView,
};
use crate::config::{Config, Theme};
use crate::core::{AppId, Capabilities, CapabilityLevel, LaunchTarget, PinnedApp};

struct Headless(Rc<MinimalSoftwareWindow>);

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

fn filter(var: &str) -> Option<Vec<String>> {
    std::env::var(var)
        .ok()
        .map(|v| v.split(',').map(|s| s.trim().to_owned()).collect())
}

#[test]
#[ignore = "installs its own Slint platform; run alone, on purpose"]
fn render_pages_headless() {
    let dir: PathBuf = std::env::var_os("WINMCDOCK_RENDER_DIR")
        .map(Into::into)
        .unwrap_or_else(std::env::temp_dir);
    std::fs::create_dir_all(&dir).expect("render dir");
    let pages = filter("WINMCDOCK_RENDER_PAGES");
    let themes =
        filter("WINMCDOCK_RENDER_THEMES").unwrap_or_else(|| vec!["dark".into(), "light".into()]);

    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Headless(window.clone())))
        .expect("no other Slint platform in this process");

    let mut cfg = Config::default();
    cfg.appearance.theme = Theme::Dark;
    // One pin per launch kind, plus a long path to check eliding.
    cfg.pinned = vec![
        PinnedApp {
            app_id: AppId::from_executable_path("C:\\Windows\\explorer.exe"),
            display_name: "Explorador de Arquivos".into(),
            target: LaunchTarget::Executable {
                path: "C:\\Windows\\explorer.exe".into(),
                args: Vec::new(),
            },
        },
        PinnedApp {
            app_id: AppId::from_executable_path("notepad"),
            display_name: "Bloco de Notas".into(),
            target: LaunchTarget::AppUserModelId {
                id: "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App".into(),
            },
        },
        PinnedApp {
            app_id: AppId::from_executable_path("code"),
            display_name: "Editor com um nome bem comprido para testar o corte".into(),
            target: LaunchTarget::Shortcut {
                path: "C:\\Users\\Exemplo\\AppData\\Roaming\\Microsoft\\Windows\\Start Menu\\Programs\\Ferramentas de desenvolvimento\\Editor.lnk".into(),
            },
        },
        PinnedApp {
            app_id: AppId::from_executable_path("C:\\Tools\\app.exe"),
            display_name: "App com argumentos".into(),
            target: LaunchTarget::Executable {
                path: "C:\\Tools\\app.exe".into(),
                args: vec!["--perfil".into(), "trabalho".into()],
            },
        },
    ];
    let mut caps = Capabilities::none("not provided by the platform");
    caps.volume = CapabilityLevel::Supported;
    caps.show_desktop = CapabilityLevel::Supported;
    caps.backdrop_blur = CapabilityLevel::Degraded("tint only, no blur radius");

    let cc = ControlCenter::open(
        &cfg,
        &caps,
        ControlCenterHooks {
            on_change: Box::new(|_| {}),
            on_restore_defaults: Box::new(|_| {}),
            on_open: Box::new(|_| {}),
            on_check_update: Box::new(|| {}),
            on_install_update: Box::new(|| {}),
            on_closed: Box::new(|| {}),
            on_preview_request: Box::new(|_, _, _| {}),
            on_import_taskbar_pins: Box::new(|| {}),
            on_quit: Box::new(|| {}),
        },
    )
    .expect("open");
    // Fake installed-apps catalog; the first entry is also pinned above ("Na Dock").
    let catalog: Vec<CatalogApp> = [
        "Explorador de Arquivos",
        "Calculadora",
        "Câmera",
        "Configurações",
        "Editor de vídeo",
        "Ferramenta de Captura",
        "Fotos",
        "Mapas",
        "Paint",
        "Relógio",
        "Terminal",
        "Visualizador de PDF com um nome bem comprido para testar o corte",
    ]
    .iter()
    .enumerate()
    .map(|(i, name)| {
        let path = if i == 0 {
            "C:\\Windows\\explorer.exe".to_owned()
        } else {
            format!("C:\\Apps\\app{i}.exe")
        };
        CatalogApp {
            app_id: AppId::from_executable_path(&path),
            name: (*name).into(),
            target: LaunchTarget::Executable {
                path: path.into(),
                args: Vec::new(),
            },
        }
    })
    .collect();
    cc.set_catalog(&catalog);
    // Monitores: two monitors, one named by Windows. Desempenho: fixed process numbers.
    cc.set_monitors(vec![
        MonitorRow {
            id: 1,
            name: String::new(),
            width: 1920,
            height: 1080,
            scale_percent: 100,
            primary: true,
        },
        MonitorRow {
            id: 2,
            name: "Monitor PnP genérico".into(),
            width: 2560,
            height: 1440,
            scale_percent: 125,
            primary: false,
        },
    ]);
    cc.set_perf_source(Box::new(|| {
        Some(ProcessSample {
            working_set: 38 * 1024 * 1024 + 300 * 1024,
            private_bytes: 29 * 1024 * 1024,
            cpu_time: Duration::ZERO,
            threads: Some(17),
            handles: 412,
        })
    }));
    // Monitores notes: "bar" = barra principal on, "missing" = chosen monitor unplugged.
    match std::env::var("WINMCDOCK_RENDER_MONITORS").as_deref() {
        Ok("bar") => cc.window.global::<Settings>().set_primary_bar(true),
        Ok("missing") => cc.window.global::<Settings>().set_monitor_current(-1),
        _ => {}
    }
    // Taller window to see content below the fold (pages scroll at the default 600).
    if let Some(h) = std::env::var("WINMCDOCK_RENDER_HEIGHT")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
    {
        cc.window
            .window()
            .set_size(slint::LogicalSize::new(820.0, h));
    }
    // Sobre: update state to draw (available, installing, failed, norelease, uptodate, checking).
    if let Ok(state) = std::env::var("WINMCDOCK_RENDER_UPDATE") {
        let version = "0.2.0".to_owned();
        cc.set_update(&match state.as_str() {
            "available" => UpdateView::Available { version },
            "installing" => UpdateView::Installing { version },
            "failed" => UpdateView::Failed {
                failure: UpdateFailure::NotWritable,
                version: Some(version),
            },
            "norelease" => UpdateView::NoRelease,
            "uptodate" => UpdateView::UpToDate,
            "checking" => UpdateView::Checking,
            _ => UpdateView::Idle,
        });
    }
    let settings = cc.window.global::<Settings>();

    for theme in &themes {
        settings.set_theme(if theme == "light" { 1 } else { 0 });
        for (i, id) in PAGE_IDS.iter().enumerate() {
            if pages.as_ref().is_some_and(|p| !p.iter().any(|x| x == id)) {
                continue;
            }
            settings.set_page(i as i32);
            // Let property animations (motion tokens, ≤200 ms) settle before capturing.
            std::thread::sleep(Duration::from_millis(260));
            slint::platform::update_timers_and_animations();
            let buf = cc.window.window().take_snapshot().expect("snapshot");
            let name = format!("cc-{id}-{theme}.png");
            write_png(&dir.join(&name), buf.width(), buf.height(), buf.as_bytes());
            println!("render {name}: {}x{}", buf.width(), buf.height());
        }
        if pages
            .as_ref()
            .is_none_or(|p| p.iter().any(|x| x == "items"))
        {
            let mut empty = cfg.clone();
            empty.pinned.clear();
            empty.appearance.theme = if theme == "light" {
                Theme::Light
            } else {
                Theme::Dark
            };
            empty.control_center.last_page = Some("items".into());
            cc.update_config(&empty);
            std::thread::sleep(Duration::from_millis(260));
            slint::platform::update_timers_and_animations();
            let buf = cc.window.window().take_snapshot().expect("snapshot");
            let name = format!("cc-items-empty-{theme}.png");
            write_png(&dir.join(&name), buf.width(), buf.height(), buf.as_bytes());
            println!("render {name}: {}x{}", buf.width(), buf.height());
            cc.update_config(&cfg);
        }
    }
    cc.close();
}
