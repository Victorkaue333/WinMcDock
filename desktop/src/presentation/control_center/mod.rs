//! Control Center window (Slint, software renderer): created on demand, dropped on close.
//!
//! The window edits a `Config` and hands every change to `ControlCenterHooks::on_change`;
//! it neither persists nor draws the Dock. The caller must run the Slint event loop
//! (`slint::run_event_loop_until_quit`) on the thread that called [`ControlCenter::open`].
//!
//! Foreground: `show()` alone does not bring the window to the front (the foreground rule
//! blocks it). Open it from a context that holds foreground rights, such as the tray menu
//! click or a second instance handing over.
//!
//! Closing: `hide()` plus dropping the handle frees the window resources; the Dock keeps running.

mod mapping;
mod pages;
#[cfg(all(test, windows))]
mod render_test;
#[cfg(all(test, windows))]
mod ui_test;
mod update_view;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use slint::{ComponentHandle, LogicalSize, Model, ModelRc, SharedPixelBuffer, VecModel};
use tracing::{debug, warn};

use crate::config::{Config, DipSize, Language};
use crate::core::{AppId, Capabilities, CapabilityLevel, LaunchTarget, RgbaImage};

pub use mapping::{PAGE_IDS, UiState};
pub use pages::live::{MonitorRow, PerfSource, ProcessSample};
pub use update_view::{UpdateFailure, UpdateView};

mod ui {
    slint::include_modules!();
}
use ui::{CatalogItem, ControlCenterWindow, PinnedItem, Settings};

#[derive(Debug, thiserror::Error)]
pub enum ControlCenterError {
    #[error("could not create the Control Center window: {0}")]
    Create(#[source] slint::PlatformError),
    #[error("could not show the Control Center window: {0}")]
    Show(#[source] slint::PlatformError),
}

/// An installed app the "Itens da Dock" page offers to pin (from the platform catalog).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogApp {
    pub app_id: AppId,
    pub name: String,
    pub target: LaunchTarget,
}

/// Receives the config, then width and height in physical pixels.
pub type PreviewRequestHook = Box<dyn Fn(&Config, u32, u32)>;

/// Logical size asked for before the preview box has reported its own.
const PREVIEW_FALLBACK_SIZE: (f32, f32) = (560.0, 96.0);

pub struct ControlCenterHooks {
    /// Every change, applied at once; the application persists it.
    pub on_change: Box<dyn Fn(Config)>,
    /// `true`: the user also asked to turn "Iniciar com o sistema" off.
    pub on_restore_defaults: Box<dyn Fn(bool)>,
    /// Opens a folder or a web page with the Shell (Geral, Sobre).
    pub on_open: Box<dyn Fn(OpenTarget)>,
    /// "Verificar atualizações" and "Atualizar e reiniciar" (ADR-019); results come back
    /// through [`ControlCenter::set_update`].
    pub on_check_update: Box<dyn Fn()>,
    pub on_install_update: Box<dyn Fn()>,
    /// The user closed the window (X button); the application drops its handle.
    pub on_closed: Box<dyn Fn()>,
    /// Asks for a new Dock preview for the config at the given size in physical pixels.
    pub on_preview_request: PreviewRequestHook,
    /// "Importar da barra do Windows": the application adds the missing pins and sends them
    /// back through `update_config`.
    pub on_import_taskbar_pins: Box<dyn Fn()>,
    /// "Desligar a WinMcDock" (Sistema), after its confirmation: quit and restore the taskbar.
    pub on_quit: Box<dyn Fn()>,
}

/// What "Abrir" buttons on Geral and Sobre open (`Settings.open-target` codes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenTarget {
    ConfigFolder,
    LogFolder,
    Repository,
    Issues,
    /// Release page of the offered update ("Ver novidades").
    ReleasePage,
}

impl OpenTarget {
    fn from_code(code: i32) -> Option<Self> {
        Some(match code {
            0 => Self::ConfigFolder,
            1 => Self::LogFolder,
            2 => Self::Repository,
            3 => Self::Issues,
            4 => Self::ReleasePage,
            _ => return None,
        })
    }
}

struct Shared {
    config: RefCell<Config>,
    hooks: ControlCenterHooks,
    /// Dock icons by app, as the application last handed them over.
    icons: RefCell<HashMap<AppId, Arc<RgbaImage>>>,
    /// Rows of the "Itens da Dock" list; one model for the window's life, so rows are updated
    /// in place and keyboard focus stays on its row after a move.
    pins: Rc<VecModel<PinnedItem>>,
    /// Installed apps offered by "Adicionar à Dock", and the rows that match the query.
    catalog: RefCell<Vec<CatalogApp>>,
    catalog_query: RefCell<String>,
    catalog_rows: Rc<VecModel<CatalogItem>>,
    /// "Monitores" and "Desempenho" data.
    live: pages::live::LivePages,
}

impl Shared {
    /// Reads the UI, merges it into the current config and emits it.
    fn emit_change(&self, window: &ControlCenterWindow) {
        let next = UiState::read(&window.global::<Settings>()).apply(&self.config.borrow());
        *self.config.borrow_mut() = next.clone();
        apply_language(next.language);
        (self.hooks.on_change)(next);
        self.request_preview(window);
    }

    fn request_preview(&self, window: &ControlCenterWindow) {
        let settings = window.global::<Settings>();
        let scale = window.window().scale_factor();
        let (mut w, mut h) = (settings.get_preview_width(), settings.get_preview_height());
        // The preview box may not have reported its size yet (e.g. right after `show()`); the
        // image is drawn with `image-fit: contain`, so a typical box is enough.
        if w < 1.0 || h < 1.0 {
            (w, h) = PREVIEW_FALLBACK_SIZE;
        }
        (self.hooks.on_preview_request)(
            &self.config.borrow(),
            (w * scale).round() as u32,
            (h * scale).round() as u32,
        );
    }

    /// Persists the last page and the window size when the window goes away.
    fn emit_on_close(&self, window: &ControlCenterWindow) {
        let scale = window.window().scale_factor();
        let size = window.window().size();
        let mut next = UiState::read(&window.global::<Settings>()).apply(&self.config.borrow());
        next.control_center.window_size = Some(DipSize {
            width: size.width as f32 / scale,
            height: size.height as f32 / scale,
        });
        next.sanitize();
        if next != *self.config.borrow() {
            *self.config.borrow_mut() = next.clone();
            (self.hooks.on_change)(next);
        }
    }
}

pub struct ControlCenter {
    window: ControlCenterWindow,
    shared: Rc<Shared>,
}

impl ControlCenter {
    pub fn open(
        initial: &Config,
        caps: &Capabilities,
        hooks: ControlCenterHooks,
    ) -> Result<Self, ControlCenterError> {
        let window = ControlCenterWindow::new().map_err(ControlCenterError::Create)?;
        remember_system_translation(&window);
        let shared = Rc::new(Shared {
            config: RefCell::new(initial.clone()),
            hooks,
            icons: RefCell::new(HashMap::new()),
            pins: Rc::new(VecModel::default()),
            catalog: RefCell::new(Vec::new()),
            catalog_query: RefCell::new(String::new()),
            catalog_rows: Rc::new(VecModel::default()),
            live: pages::live::LivePages::default(),
        });

        let settings = window.global::<Settings>();
        settings.set_version(env!("CARGO_PKG_VERSION").into());
        let (levels, reasons): (Vec<i32>, Vec<i32>) = caps
            .entries()
            .iter()
            .map(|(name, level)| {
                let (lvl, reason) = match level {
                    CapabilityLevel::Supported => (0, ""),
                    CapabilityLevel::Degraded(r) => (1, *r),
                    CapabilityLevel::Unavailable(r) => (2, *r),
                };
                let code = pages::system::reason_code(reason);
                if code == pages::system::REASON_OTHER {
                    debug!(
                        capability = name,
                        reason, "capability reason has no translated text"
                    );
                }
                (lvl, code)
            })
            .unzip();
        settings.set_cap_levels(ModelRc::new(VecModel::from(levels)));
        settings.set_cap_reasons(ModelRc::new(VecModel::from(reasons)));
        settings.set_pinned_items(ModelRc::from(shared.pins.clone()));
        settings.set_catalog_items(ModelRc::from(shared.catalog_rows.clone()));
        shared.sync_pins();
        UiState::from_config(initial).write(&settings);
        apply_language(initial.language);

        let weak = window.as_weak();
        let s = shared.clone();
        settings.on_changed(move || {
            if let Some(w) = weak.upgrade() {
                s.emit_change(&w);
            }
        });
        let weak = window.as_weak();
        let s = shared.clone();
        settings.on_preview_resized(move || {
            if let Some(w) = weak.upgrade() {
                s.request_preview(&w);
            }
        });
        pages::items::connect(&window, &shared);
        pages::appearance::connect(&window, &shared);
        pages::about::connect(&window, &shared);
        pages::live::connect(&window, &shared);
        let s = shared.clone();
        settings.on_quit_app(move || (s.hooks.on_quit)());
        let s = shared.clone();
        let weak = window.as_weak();
        settings.on_restore_defaults(move || {
            let autostart_too = weak
                .upgrade()
                .is_some_and(|w| w.global::<Settings>().get_restore_autostart());
            (s.hooks.on_restore_defaults)(autostart_too);
        });
        let s = shared.clone();
        settings.on_open_target(move |code| match OpenTarget::from_code(code) {
            Some(t) => (s.hooks.on_open)(t),
            None => debug!(code, "unknown open target"),
        });
        let weak = window.as_weak();
        settings.on_search_edited(move |query| {
            if let Some(w) = weak.upgrade() {
                let found: Vec<_> = w
                    .get_search_entries()
                    .iter()
                    .filter(|e| matches_query(&e.title, &query))
                    .collect();
                w.global::<Settings>()
                    .set_search_results(ModelRc::new(VecModel::from(found)));
            }
        });
        let weak = window.as_weak();
        let s = shared.clone();
        window.window().on_close_requested(move || {
            if let Some(w) = weak.upgrade() {
                s.emit_on_close(&w);
            }
            (s.hooks.on_closed)();
            slint::CloseRequestResponse::HideWindow
        });

        let size = initial.control_center.window_size_or_default();
        window
            .window()
            .set_size(LogicalSize::new(size.width, size.height));
        window.show().map_err(ControlCenterError::Show)?;
        pages::appearance::set_cards(&window);
        // First real preview; later ones follow changes and resizes.
        shared.request_preview(&window);
        Ok(Self { window, shared })
    }

    /// External change (e.g. the tray switched the theme): UI follows, no `on_change` echo.
    pub fn update_config(&self, cfg: &Config) {
        *self.shared.config.borrow_mut() = cfg.clone();
        self.shared.sync_pins();
        UiState::from_config(cfg).write(&self.window.global::<Settings>());
        self.shared
            .live
            .sync_choice(&self.window, cfg.monitors.target);
        apply_language(cfg.language);
        self.shared.request_preview(&self.window);
    }

    /// Connected monitors for "Monitores", in the platform's order; call again on every change.
    pub fn set_monitors(&self, rows: Vec<MonitorRow>) {
        let target = self.shared.config.borrow().monitors.target;
        self.shared.live.set_monitors(&self.window, rows, target);
    }

    /// Where "Desempenho" reads WinMcDock's numbers; called only while that page is shown.
    pub fn set_perf_source(&self, source: PerfSource) {
        self.shared.live.set_source(source);
        // The page may already be open (window opened on it) before the source arrived.
        if pages::live::perf_page_shown(&self.window) {
            let lang = self.shared.config.borrow().language;
            pages::live::LivePages::start_perf(&self.shared, &self.window, lang);
        }
    }

    /// Installed apps for "Adicionar à Dock", in the order to list them.
    pub fn set_catalog(&self, apps: &[CatalogApp]) {
        *self.shared.catalog.borrow_mut() = apps.to_vec();
        self.window
            .global::<Settings>()
            .set_catalog_total(apps.len() as i32);
        self.shared.sync_catalog();
    }

    /// Icons for the "Itens da Dock" rows, by app; pins without one keep a neutral glyph.
    pub fn set_pin_icons(&self, icons: &HashMap<AppId, Arc<RgbaImage>>) {
        *self.shared.icons.borrow_mut() = icons.clone();
        self.shared.sync_pins();
    }

    /// Redraws the Dock preview with the current config (e.g. restyled icons arrived).
    pub fn refresh_preview(&self) {
        self.shared.request_preview(&self.window);
    }

    /// Update status for the "Sobre e atualizações" page.
    pub fn set_update(&self, view: &UpdateView) {
        let settings = self.window.global::<Settings>();
        let (state, version, error) = view.codes();
        settings.set_update_state(state);
        settings.set_update_version(version.into());
        settings.set_update_error(error);
    }

    /// Shows the Dock image rendered by the application; `None` goes back to the built-in mock.
    pub fn set_preview(&self, rgba: Option<&RgbaImage>) {
        let settings = self.window.global::<Settings>();
        match rgba {
            Some(img) => {
                settings.set_preview(to_image(img));
                settings.set_has_preview(true);
            }
            None => settings.set_has_preview(false),
        }
    }

    /// Closes programmatically: saves page and size, hides the window and frees it.
    pub fn close(self) {
        self.shared.emit_on_close(&self.window);
        if let Err(e) = self.window.hide() {
            warn!(error = %e, "could not hide the Control Center window");
        }
    }
}

fn to_image(img: &RgbaImage) -> slint::Image {
    slint::Image::from_rgba8(SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
        img.pixels(),
        img.width(),
        img.height(),
    ))
}

/// Bundled translation Slint picked from the Windows display language (sys-locale reads
/// `GetUserPreferredUILanguages`) when the first window was created: "en" or "" (pt-BR source).
static SYSTEM_TRANSLATION: OnceLock<&'static str> = OnceLock::new();

/// Records Slint's automatic pick once per process, before any `select_bundled_translation`
/// overrides it (the Slint context outlives each Control Center window). The pick is read back
/// through a translated string, since Slint does not expose the selected language.
fn remember_system_translation(window: &ControlCenterWindow) {
    SYSTEM_TRANSLATION.get_or_init(|| {
        let geral = window.get_page_names().row_data(0).unwrap_or_default();
        if geral == "Geral" { "" } else { "en" }
    });
}

/// The UI text is pt-BR (source language); "en" is a bundled translation. `System` goes back
/// to the language Slint picked for the Windows display language.
fn apply_language(lang: Language) {
    let code = match lang {
        Language::En => "en",
        Language::PtBr => "",
        Language::System => SYSTEM_TRANSLATION.get().copied().unwrap_or(""),
    };
    if let Err(e) = slint::select_bundled_translation(code) {
        debug!(error = %e, code, "translation not selected");
    }
}

/// Case- and accent-insensitive substring match.
fn matches_query(title: &str, query: &str) -> bool {
    fold(title).contains(&fold(query.trim()))
}

fn fold(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'ê' | 'è' => 'e',
            'í' | 'ì' => 'i',
            'ó' | 'ô' | 'õ' | 'ò' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_ignores_case_and_accents() {
        assert!(matches_query("Redução de movimento", "reducao"));
        assert!(matches_query("Magnificação ao passar o mouse", "MAGNIF"));
        assert!(matches_query("Tema", "  tema "));
        assert!(!matches_query("Tema", "opacidade"));
    }
}
