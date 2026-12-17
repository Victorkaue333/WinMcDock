//! Control Center glue: open it, take its changes, feed it pins, catalog and preview.

use super::{App, CC_CHANGES, background, post, with_app};
use crate::application::view;
use crate::config::{self, Config};
use crate::core::RgbaImage;
use crate::platform::AppCatalog;
use crate::platform::windows::WindowsPlatform;
use crate::presentation::control_center::{CatalogApp, ControlCenter, ControlCenterHooks};
use crate::presentation::dock_painter::{DockScene, preferred_size};
use slint::Timer;
use std::time::Duration;
use tracing::{error, info, warn};

impl App {
    /// A Control Center emit. Its `pinned` is taken only when it differs from what the
    /// Control Center was last given (an edit on its "Itens da Dock" page); otherwise it is a
    /// possibly stale copy and the Dock's pins stay.
    pub(super) fn apply_cc_change(&mut self, next: Config) {
        if next.pinned != self.cc_pins_sent {
            info!(
                pins = next.pinned.len(),
                "pins edited in the Control Center"
            );
            self.state.set_pinned(next.pinned.clone());
            self.cc_pins_sent = self.state.pinned().to_vec();
            self.config.pinned = self.cc_pins_sent.clone();
            self.refresh_items();
            self.schedule_save();
        }
        self.apply_config(next);
    }

    pub(super) fn drain_cc_changes(&mut self) {
        for cfg in CC_CHANGES.with(|q| std::mem::take(&mut *q.borrow_mut())) {
            self.apply_cc_change(cfg);
        }
    }

    /// Autostart is only reset when the user also ticked it in the Geral page.
    pub(super) fn restore_defaults(&mut self, autostart_too: bool) {
        let mut next = Config {
            control_center: self.config.control_center.clone(),
            ..Config::default()
        };
        if !autostart_too {
            next.behavior.autostart = self.config.behavior.autostart;
        }
        self.apply_config(next);
        self.sync_cc();
    }

    pub(super) fn open_cc(&mut self, page: Option<String>) {
        if self.cc.is_some() {
            info!("Control Center already open");
            return;
        }
        let mut initial = self.config.clone();
        if page.is_some() {
            initial.control_center.last_page = page;
        }
        self.cc_pins_sent = self.config.pinned.clone();
        let hooks = ControlCenterHooks {
            on_change: Box::new(|cfg| {
                CC_CHANGES.with(|q| q.borrow_mut().push(cfg));
                with_app(App::drain_cc_changes);
            }),
            on_restore_defaults: Box::new(|all| with_app(move |a| a.restore_defaults(all))),
            on_open: Box::new(|t| with_app(move |a| a.open_target(t))),
            on_check_update: Box::new(|| with_app(App::check_update)),
            on_install_update: Box::new(|| with_app(App::install_update)),
            // Deferred: the handle must not be dropped inside its own close callback.
            on_closed: Box::new(|| {
                Timer::single_shot(Duration::ZERO, || {
                    with_app(|a| {
                        a.cc = None;
                        info!("Control Center closed");
                    });
                });
            }),
            on_preview_request: Box::new(|cfg, w, h| {
                let cfg = cfg.clone();
                with_app(move |a| a.render_preview(&cfg, w, h));
            }),
            on_import_taskbar_pins: Box::new(|| with_app(App::import_taskbar_pins)),
            // Deferred: quitting closes this Control Center from inside its own callback.
            on_quit: Box::new(|| Timer::single_shot(Duration::ZERO, || with_app(App::quit))),
        };
        match ControlCenter::open(&initial, &self.caps, hooks) {
            Ok(cc) => {
                info!("Control Center opened");
                cc.set_pin_icons(&self.scene.icons);
                if let Some(apps) = &self.catalog {
                    cc.set_catalog(apps);
                }
                cc.set_update(&self.update.view);
                cc.set_perf_source(Box::new(crate::application::monitors::perf_sample));
                self.cc = Some(cc);
                self.refresh_monitor();
                self.load_catalog();
            }
            Err(e) => error!(error = %e, "Control Center not opened"),
        }
    }

    /// Loads the installed apps once, off the UI thread, for the "Adicionar à Dock" picker.
    pub(super) fn load_catalog(&mut self) {
        if self.catalog.is_some() || self.catalog_loading {
            return;
        }
        self.catalog_loading = true;
        background("catalog", || {
            let apps: Vec<CatalogApp> = match WindowsPlatform.installed_apps() {
                Ok(list) => list
                    .into_iter()
                    .map(|e| CatalogApp {
                        app_id: e.app_id,
                        name: e.name,
                        target: e.target,
                    })
                    .collect(),
                Err(e) => {
                    warn!(error = %e, "catalog unavailable for the Control Center");
                    Vec::new()
                }
            };
            post(move |a| {
                a.catalog_loading = false;
                if let Some(cc) = &a.cc {
                    cc.set_catalog(&apps);
                }
                a.catalog = Some(apps);
            });
        });
    }

    pub(super) fn sync_cc(&mut self) {
        if let Some(cc) = &self.cc {
            self.cc_pins_sent = self.config.pinned.clone();
            cc.update_config(&self.config);
        }
    }

    /// Dock preview for the Control Center, drawn by the real painter at rest.
    pub(super) fn render_preview(&mut self, cfg: &Config, w: u32, h: u32) {
        let Some(cc) = &self.cc else { return };
        cc.set_pin_icons(&self.scene.icons);
        let mut scene = DockScene::new(
            self.scene.items.clone(),
            view::tokens_for(cfg, self.system_light),
            1.0,
        );
        scene.icons = self.scene.icons.clone();
        scene.clock = self.scene.clock.clone();
        scene.audio = self.scene.audio;
        scene.foreground = self.scene.foreground.clone();
        scene.show_running_indicator = cfg.indicators.show_running;
        scene.running_indicator_line = cfg.indicators.style == config::IndicatorStyle::Line;
        let (pw, ph) = preferred_size(&scene);
        if pw == 0 || ph == 0 {
            return;
        }
        scene.scale = (w as f32 / pw as f32)
            .min(h as f32 / ph as f32)
            .clamp(0.2, 4.0);
        let frame = self.painter.paint(&scene);
        match RgbaImage::new(
            frame.width(),
            frame.height(),
            view::bgra_premul_to_rgba(frame.pixels()),
        ) {
            Some(img) => cc.set_preview(Some(&img)),
            None => cc.set_preview(None),
        }
    }
}
