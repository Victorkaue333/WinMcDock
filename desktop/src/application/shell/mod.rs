//! Windows composition (ADR-012, ADR-016): the UI thread runs the Slint loop, which also
//! dispatches the Dock's layered window; a platform thread owns hooks and the tray; short
//! worker threads do every blocking call (launch, Shell, Core Audio, catalog, icons).
//!
//! All UI state lives in one UI-thread `thread_local!` (`APP`). Other threads reach it only
//! through `slint::invoke_from_event_loop` with plain data. Re-entrant access (a callback
//! fired synchronously while `APP` is borrowed) is deferred to the next loop turn, never a
//! panic: a panic inside a window procedure aborts the process.

use super::{Boot, view};
use crate::animation::clock::{Animation, AnimationClock};
use crate::animation::magnify::{Magnifier, MagnifyParams};
use crate::config::{Config, Theme};
use crate::core::{
    AppId, BgraFrame, Command, DockItem, DockState, LaunchTarget, PinnedApp, PlatformEvent,
    SystemControlKind,
};
use crate::platform::windows::dock_window::DockWindow;
use crate::platform::windows::drop_target::TrashZone;
use crate::platform::windows::events::{self, PlatformThread};
use crate::platform::windows::shell_keys::ShellSurface;
use crate::platform::windows::{WindowsPlatform, audio, probe, recycle_bin, taskbar_pins};
use crate::platform::{
    AppCatalog, Autostart, DesktopToggle, DockSurface, MonitorInfo, PhysicalRect, PointerButton,
    SurfaceInput, SystemAudio, WindowManager,
};
use crate::presentation::control_center::{CatalogApp, ControlCenter};
use crate::presentation::dock_painter::{DockFonts, DockPainter, DockScene, HitTarget};
use drag::Drag;
use icons::{IconJob, spawn_icon_worker};
use motion::Launching;
use slint::{Timer, TimerMode};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};
use system::{Hud, open_shell, tray_chevron};
use tracing::{debug, error, info, warn};
use view::MenuAction;

mod cc_pages;
mod config_apply;
mod control_center;
mod dock;
mod drag;
mod icons;
mod island;
mod keyboard;
mod menu;
mod minimize;
mod monitors;
mod motion;
mod preview;
mod primary_bar;
mod system;
mod tray_panel;
mod updater;

pub(super) use preview::hide_tooltip;

const FRAME_INTERVAL: Duration = Duration::from_micros(16_667);
const SAVE_DELAY: Duration = Duration::from_millis(400);
const ANIM_MAGNIFY: u32 = 1;
const ANIM_BOUNCE: u32 = 2;
const ANIM_HUD: u32 = 3;
const ANIM_DRAG: u32 = 4;
/// Neighbours slide into a reordered slot over this time (reduced motion: instant).
const SHIFT_DURATION: Duration = Duration::from_millis(140);

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static EXIT_CODE: Cell<i32> = const { Cell::new(0) };
    /// Control Center changes waiting for `App`: the hook may fire while `APP` is borrowed
    /// (e.g. `cc.close()` inside `quit`), which then drains them synchronously.
    static CC_CHANGES: RefCell<Vec<Config>> = const { RefCell::new(Vec::new()) };
}

/// Runs `f` on the UI state now, or on the next loop turn if it is borrowed (re-entrancy).
fn with_app(f: impl FnOnce(&mut App) + 'static) {
    APP.with(|cell| match cell.try_borrow_mut() {
        Ok(mut guard) => {
            if let Some(app) = guard.as_mut() {
                f(app);
            }
        }
        Err(_) => Timer::single_shot(Duration::ZERO, move || with_app(f)),
    });
}

/// From any thread: queue `f` on the UI thread.
fn post(f: impl FnOnce(&mut App) + Send + 'static) {
    if let Err(e) = slint::invoke_from_event_loop(move || with_app(f)) {
        debug!(error = %e, "UI loop gone; message dropped");
    }
}

/// Fire-and-forget worker for a blocking OS call.
fn background(name: &str, f: impl FnOnce() + Send + 'static) {
    if let Err(e) = std::thread::Builder::new().name(name.into()).spawn(f) {
        error!(error = %e, worker = name, "could not start worker thread");
    }
}

/// Entry point on Windows; returns the process exit code.
pub(super) fn run(boot: Boot) -> i32 {
    let fonts = match load_fonts() {
        Ok(f) => f,
        Err(e) => {
            error!(error = %e, "system font not found; the Dock cannot draw text");
            return 1;
        }
    };
    // Setup runs inside the loop so cross-thread posts (initial window snapshot) are delivered.
    // The backend must exist before anything is posted to its loop.
    if let Err(e) = slint::BackendSelector::new().select() {
        error!(error = %e, "UI backend unavailable");
        return 1;
    }
    if let Err(e) = slint::invoke_from_event_loop(move || start(boot, fonts)) {
        error!(error = %e, "UI loop unavailable");
        return 1;
    }
    if let Err(e) = slint::run_event_loop_until_quit() {
        error!(error = %e, "UI event loop failed");
        EXIT_CODE.with(|c| c.set(1));
    }
    // Drop the Dock window and timers on the thread that created them.
    let app = APP.with(|cell| cell.try_borrow_mut().ok().and_then(|mut a| a.take()));
    drop(app);
    // A loop that ended with an error skipped `App::quit`; idempotent when quit already ran.
    super::primary_bar::shutdown();
    info!("exiting");
    EXIT_CODE.with(Cell::get)
}

/// Fonts are read from `%WINDIR%\Fonts` at run time, never embedded (ADR-016).
fn load_fonts() -> std::io::Result<DockFonts> {
    let dir = PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into()))
        .join("Fonts");
    let first = |names: &[&str]| -> std::io::Result<Vec<u8>> {
        let mut last = std::io::Error::other("no candidate");
        for n in names {
            match std::fs::read(dir.join(n)) {
                Ok(b) => return Ok(b),
                Err(e) => last = e,
            }
        }
        Err(last)
    };
    let text = first(&["SegUIVar.ttf", "segoeui.ttf"])?;
    let symbols = first(&["SegoeIcons.ttf", "segmdl2.ttf"])
        .inspect_err(|e| warn!(error = %e, "no symbol font; using own vector symbols"))
        .ok();
    Ok(DockFonts { text, symbols })
}

fn start(boot: Boot, fonts: DockFonts) {
    debug!("UI loop running");
    match App::new(boot, fonts) {
        Ok(app) => {
            APP.with(|cell| match cell.try_borrow_mut() {
                Ok(mut slot) => *slot = Some(app),
                Err(_) => error!("UI state busy at startup"),
            });
            with_app(App::after_start);
        }
        Err(e) => {
            error!(error = %e, "Dock window could not be created");
            EXIT_CODE.with(|c| c.set(1));
            if let Err(e) = slint::quit_event_loop() {
                error!(error = %e, "could not stop the UI loop");
            }
        }
    }
}

struct App {
    config: Config,
    config_dir: Option<PathBuf>,
    cache_dir: Option<PathBuf>,
    first_run: bool,
    exit_after: Option<Duration>,
    open_cc_at_start: Option<String>,
    caps: crate::core::Capabilities,
    state: DockState,
    window: DockWindow,
    painter: DockPainter,
    scene: DockScene,
    magnifier: Magnifier,
    anim: AnimationClock,
    anim_timer: Timer,
    epoch: Instant,
    last_tick: Instant,
    launches: Vec<Launching>,
    /// Wheel units short of a notch over an app ("Roda sobre um app").
    wheel_acc: i32,
    frame_buf: Vec<u8>,
    frame_w: u32,
    bounds: PhysicalRect,
    monitor: Option<MonitorInfo>,
    dpi: u32,
    icon_jobs: Option<Sender<IconJob>>,
    icons_requested: HashSet<AppId>,
    clock_timer: Timer,
    save_timer: Timer,
    config_dirty: bool,
    cc: Option<ControlCenter>,
    platform: Option<PlatformThread>,
    volume_watch: Option<audio::VolumeWatch>,
    quitting: bool,
    /// Windows "Animation effects" is off; refreshed on `SettingsChanged`.
    system_reduced_motion: bool,
    /// Windows app mode is light; resolves `Theme::System`. Refreshed on `SettingsChanged`.
    system_light: bool,
    hud: Option<Hud>,
    hud_timer: Timer,
    drag: Option<Drag>,
    /// Slide-in offsets (DIP) of items displaced by a live reorder, with their start time.
    shifts: Vec<(AppId, f32, Instant)>,
    /// Actions of the context menu being shown, by entry index.
    menu_actions: Vec<Option<MenuAction>>,
    /// Pins as last handed to the Control Center: an emit carrying the same list did not
    /// edit pins, so a stale copy never reverts a Dock-side change.
    cc_pins_sent: Vec<PinnedApp>,
    /// Installed apps, loaded once on a worker for the Control Center picker.
    catalog: Option<Vec<CatalogApp>>,
    catalog_loading: bool,
    /// Lixeira column in client px, read by the OLE drop target.
    trash_zone: TrashZone,
    /// User-initiated update (ADR-019), shown on the Sobre page.
    update: updater::Updater,
    /// "Todos os monitores": the Dock copies on the other monitors.
    multi: super::multi_dock::MultiDock,
    /// Own volume, network and language panels above the pill (ADR-021).
    tray_panels: tray_panel::TrayPanels,
    /// Dock auto-hide (RF-013).
    autohide: monitors::autohide::AutoHideGlue,
    /// Keyboard focus mode and the UI Automation tree (ADR-022).
    keyboard: keyboard::Keyboard,
    /// Minimize into the icon and the minimized-windows section (PoC-22).
    minimize: minimize::Minimize,
}

impl App {
    fn new(boot: Boot, fonts: DockFonts) -> Result<Self, String> {
        let window = DockWindow::create(|input| with_app(move |a| a.on_input(input)))
            .map_err(|e| e.to_string())?;
        let painter = DockPainter::new(fonts).map_err(|e| e.to_string())?;
        let mut config = boot.config;
        // The Run value is the truth for autostart; only read here, never written at startup.
        match WindowsPlatform.is_enabled() {
            Ok(on) => config.behavior.autostart = on,
            Err(e) => warn!(error = %e, "autostart state unreadable"),
        }
        let mut state = DockState::new(config.pinned.clone(), &boot.caps);
        state.set_show_desktop(config.behavior.show_desktop_button);
        state.set_settings_button(config.system_items.settings);
        let si = &config.system_items;
        state.set_system_items(
            si.start,
            si.search,
            si.task_view,
            si.trash,
            tray_chevron(&config),
        );
        state.set_unpinned(
            config.windows.show_unpinned,
            config.windows.pinned_separator,
        );
        let system_light = probe::apps_use_light_theme();
        let tokens = view::tokens_for(&config, system_light);
        let dpi = window.monitor_dpi();
        let scene = DockScene::new(Vec::new(), tokens, dpi as f32 / 96.0);
        let now = Instant::now();
        Ok(Self {
            config,
            config_dir: boot.config_dir,
            cache_dir: boot.cache_dir,
            first_run: boot.first_run,
            exit_after: boot.exit_after,
            open_cc_at_start: boot.open_cc,
            caps: boot.caps,
            state,
            window,
            painter,
            scene,
            magnifier: Magnifier::new(MagnifyParams::default()),
            anim: AnimationClock::new(FRAME_INTERVAL),
            anim_timer: Timer::default(),
            epoch: now,
            last_tick: now,
            launches: Vec::new(),
            wheel_acc: 0,
            frame_buf: Vec::new(),
            frame_w: 0,
            bounds: PhysicalRect::default(),
            monitor: None,
            dpi,
            icon_jobs: None,
            icons_requested: HashSet::new(),
            clock_timer: Timer::default(),
            save_timer: Timer::default(),
            config_dirty: false,
            cc: None,
            platform: None,
            volume_watch: None,
            quitting: false,
            system_reduced_motion: !probe::animations_enabled(),
            system_light,
            hud: None,
            hud_timer: Timer::default(),
            drag: None,
            shifts: Vec::new(),
            menu_actions: Vec::new(),
            cc_pins_sent: Vec::new(),
            catalog: None,
            catalog_loading: false,
            trash_zone: TrashZone::default(),
            update: updater::Updater::default(),
            multi: Default::default(),
            tray_panels: Default::default(),
            autohide: Default::default(),
            keyboard: Default::default(),
            minimize: Default::default(),
        })
    }

    fn after_start(&mut self) {
        if let Err(e) = self.window.enable_drop(self.trash_zone.clone(), |input| {
            with_app(move |a| a.on_drop(input))
        }) {
            warn!(error = %e, "drops from Explorer unavailable");
        }
        self.icon_jobs = spawn_icon_worker(self.cache_dir.clone());
        self.refresh_monitor();
        self.apply_visuals(true);
        self.refresh_items();
        self.update_clock();
        if let Err(e) = self.window.set_visible(self.config.behavior.show_dock) {
            warn!(error = %e, "Dock visibility not applied");
        }

        // Started from a worker: its first enumeration sends synchronous queries to our own
        // windows, which this (UI) thread must keep answering.
        background("platform-start", || {
            match events::spawn_platform_thread(
                |ev| post(move |a| a.on_platform(ev)),
                |action| post(move |a| a.on_tray(action)),
            ) {
                Ok(p) => post(move |a| {
                    if a.quitting {
                        stop_platform(p);
                    } else {
                        a.platform = Some(p);
                        a.push_tray();
                    }
                }),
                Err(e) => {
                    error!(error = %e, "platform thread unavailable: no window tracking or tray");
                }
            }
        });

        if self.caps.volume.is_available() {
            match audio::watch_volume(|level, muted| {
                post(move |a| a.on_platform(PlatformEvent::VolumeChanged { level, muted }));
            }) {
                Ok(w) => self.volume_watch = Some(w),
                Err(e) => warn!(error = %e, "volume notifications unavailable"),
            }
            // The watch reports changes only: read the current value once.
            background("volume-read", || {
                match (WindowsPlatform.volume(), WindowsPlatform.is_muted()) {
                    (Ok(level), Ok(muted)) => {
                        post(move |a| a.on_platform(PlatformEvent::VolumeChanged { level, muted }));
                    }
                    (Err(e), _) | (_, Err(e)) => warn!(error = %e, "volume read failed"),
                }
            });
        }

        self.upgrade_shortcut_pins();
        if self.first_run {
            let windir =
                PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into()));
            background("first-run-pins", move || {
                // The user's own taskbar pins first; the preliminary list only without them.
                let mut pins = taskbar_pins::taskbar_pins();
                if pins.is_empty() {
                    let catalog = WindowsPlatform.installed_apps().unwrap_or_else(|e| {
                        warn!(error = %e, "catalog unavailable; default pins limited to File Explorer");
                        Vec::new()
                    });
                    pins = view::default_pins(&catalog, &windir);
                }
                post(move |a| a.add_default_pins(pins));
            });
        }

        if let Some(after) = self.exit_after {
            info!(
                ms = after.as_millis() as u64,
                "auto-exit scheduled (WINMCDOCK_EXIT_AFTER_MS)"
            );
            Timer::single_shot(after, || with_app(App::quit));
        }
        if let Some(page) = self.open_cc_at_start.take() {
            self.open_cc(Some(page));
        }
        self.start_update_tasks();
        // ISLAND-HOOK
        self.sync_island();
        self.keyboard_after_start();
        self.sync_minimized_section();
        info!(
            items = self.scene.items.len(),
            pinned = self.state.pinned().len(),
            dpi = self.dpi,
            "dock started"
        );
    }

    // ---- frames (ADR-007: a timer runs only while something changes or animates) ----

    /// Schedules frames; the timer stops by itself once nothing animates.
    fn kick(&mut self) {
        if !self.anim_timer.running() {
            self.last_tick = Instant::now();
            self.anim_timer
                .start(TimerMode::Repeated, FRAME_INTERVAL, || with_app(App::frame));
        }
    }

    fn frame(&mut self) {
        let now = Instant::now();
        let dt = now
            .duration_since(self.last_tick)
            .min(Duration::from_millis(50));
        self.last_tick = now;
        let t = now.duration_since(self.epoch);
        let mirrors_busy = self.multi.tick(dt);
        if self.magnifier.tick(dt) || mirrors_busy {
            self.anim.set(ANIM_MAGNIFY, Animation::Continuous);
        } else {
            self.anim.clear(ANIM_MAGNIFY);
        }
        self.update_launches(now);
        self.shifts
            .retain(|(_, _, start)| now.duration_since(*start) < SHIFT_DURATION);
        self.update_hud(now);
        self.finish_unpin_fade(now);
        self.autohide_update();
        self.anim.prune(t);
        self.render(now);
        if !self.anim.needs_frame() {
            self.anim_timer.stop();
        }
    }

    fn render(&mut self, now: Instant) {
        let rest = self.magnifier.rest_layout().clone();
        let mut layout = self
            .magnifier
            .layout(rest.total_width + self.scene.tokens.magnify_room());
        self.apply_launches(&mut layout, now);
        for (id, offset, start) in &self.shifts {
            let k = 1.0 - now.duration_since(*start).as_secs_f32() / SHIFT_DURATION.as_secs_f32();
            let slot = self.app_slot(id);
            if let Some(x) = slot.and_then(|i| layout.item_x.get_mut(i)) {
                *x += offset * k.clamp(0.0, 1.0);
            }
        }
        self.update_trash_zone(&layout);
        self.scene.layout = layout;
        self.scene.rest = rest;
        let (w, h) = self.painter.paint_into(&self.scene, &mut self.frame_buf);
        let Some(mut frame) = BgraFrame::new(w, h, std::mem::take(&mut self.frame_buf)) else {
            return;
        };
        if w > 0 && h > 0 {
            let work = self.monitor.map_or(
                PhysicalRect {
                    x: 0,
                    y: 0,
                    width: w,
                    height: h,
                },
                |m| super::primary_bar::anchor(&m),
            );
            let m = &self.scene.tokens.metrics;
            let bounds = view::frame_bounds(
                work,
                w,
                h,
                self.config.layout.bottom_margin,
                m.shadow_extent + m.shadow_offset_y,
                self.scene.scale,
            );
            let bounds = self.autohide_slide(&mut frame, bounds, work);
            if let Err(e) = self.window.present(&frame, bounds) {
                warn!(error = %e, "Dock frame not presented");
            }
            if bounds != self.bounds {
                debug!(?bounds, "Dock bounds");
                self.bounds = bounds;
            }
            self.frame_w = w;
        }
        self.frame_buf = frame.into_pixels();
        let reduced = self.system_reduced_motion;
        self.multi
            .render(&mut self.painter, &self.scene, &self.config, reduced);
        self.publish_a11y();
        self.minimize_render();
    }

    // ---- input ----

    fn on_input(&mut self, input: SurfaceInput) {
        if self.autohide_input(&input) {
            return;
        }
        if matches!(input, SurfaceInput::Press { .. }) {
            super::preview::dismiss();
        }
        self.tray_panel_dock_input(&input);
        self.keyboard_on_input(&input);
        match input {
            SurfaceInput::Move { x, y } => self.pointer_at(x, y),
            SurfaceInput::Leave => self.pointer_left(),
            SurfaceInput::Press {
                button: PointerButton::Left,
                x,
                y,
            } => {
                if let Some(HitTarget::Item(i)) = self.item_at(x, y) {
                    self.scene.pressed = Some(i);
                    if let Some(DockItem::App(a)) = self.scene.items.get(i) {
                        let center = self.layout_center(i);
                        let dip = self.pointer_dip(x);
                        self.drag = Some(Drag {
                            app_id: a.app_id.clone(),
                            pinned: a.pinned,
                            press: (x, y),
                            last: (x, y),
                            active: false,
                            grab_dip: dip - center,
                            target: crate::core::drag::DragTarget::Stay,
                            fading_since: None,
                        });
                    }
                    self.kick();
                }
            }
            SurfaceInput::Press { .. } => {}
            SurfaceInput::Release { button, x, y } => {
                if button == PointerButton::Left && self.drag.as_ref().is_some_and(|d| d.active) {
                    self.scene.pressed = None;
                    self.end_drag();
                    return;
                }
                self.drag = None;
                let pressed = self.scene.pressed.take();
                let hit = match self.item_at(x, y) {
                    Some(HitTarget::Item(i)) => Some(i),
                    _ => None,
                };
                if let Some(i) = hit.filter(|_| button == PointerButton::Left && hit == pressed) {
                    self.activate(i);
                }
                if button == PointerButton::Right && self.item_at(x, y).is_some() {
                    self.show_menu(hit, x, y);
                }
                self.kick();
            }
            SurfaceInput::Wheel { delta, x, y } => {
                let on_volume = matches!(
                    self.item_at(x, y),
                    Some(HitTarget::Item(i))
                        if self.scene.items.get(i) == Some(&DockItem::SystemControl(SystemControlKind::Volume))
                );
                if let (true, Some(audio)) = (on_volume, self.state.audio()) {
                    self.command(Command::SetVolume(view::wheel_volume(audio.level, delta)));
                } else if let Some(HitTarget::Item(i)) = self.item_at(x, y) {
                    self.wheel_over_item(i, delta);
                }
            }
            SurfaceInput::DpiChanged { dpi } => self.set_dpi(dpi),
        }
    }

    fn reduced_motion(&self) -> bool {
        view::reduced_motion(&self.config, self.system_reduced_motion)
    }

    // ---- commands ----

    fn command(&mut self, command: Command) {
        debug!(?command, "command");
        match command {
            Command::OpenStart => open_shell(ShellSurface::Start),
            Command::OpenSearch => open_shell(ShellSurface::Search),
            Command::OpenTaskView => open_shell(ShellSurface::TaskView),
            Command::OpenTrayOverflow => self.open_tray_overflow(),
            Command::OpenSystemSurface(surface) => system::open_system_surface(surface),
            Command::OpenRecycleBin => background("recycle-bin-open", || {
                log_err("open Recycle Bin", recycle_bin::open());
            }),
            Command::EmptyRecycleBin => background("recycle-bin-empty", || {
                // A cancel in the Windows confirmation also lands here.
                log_err("empty Recycle Bin", recycle_bin::empty());
            }),
            Command::LaunchApp { app_id } => self.launch(app_id, false),
            Command::FocusApp { app_id } | Command::CycleWindows { app_id } => {
                if let Some(w) = self.state.windows_of(&app_id).last().map(|w| w.id) {
                    self.focus(w);
                }
            }
            Command::MinimizeWindow { window } => self.minimize_window(window),
            Command::RestoreWindow { window } => {
                log_err("restore", WindowsPlatform.restore(window))
            }
            Command::CloseWindow { window } => {
                log_err("close", WindowsPlatform.request_close(window));
            }
            Command::Pin(app) => {
                let exe = matches!(app.target, LaunchTarget::Executable { .. });
                if self.state.pin(app) {
                    self.pins_changed();
                    if !exe {
                        self.upgrade_shortcut_pins();
                    }
                }
            }
            Command::PinAt { app, index } => {
                let exe = matches!(app.target, LaunchTarget::Executable { .. });
                if self.state.pin_at(app, index) {
                    self.pins_changed();
                    if !exe {
                        self.upgrade_shortcut_pins();
                    }
                }
            }
            Command::Unpin { app_id } => {
                if self.state.unpin(&app_id) {
                    self.pins_changed();
                }
            }
            Command::Reorder { from, to } => {
                if self.state.reorder(from, to) {
                    self.pins_changed();
                }
            }
            Command::OpenControlCenter { control } => {
                self.open_cc(control.map(|_| "system".to_owned()));
            }
            Command::ToggleDockVisibility => {
                let mut next = self.config.clone();
                next.behavior.show_dock = !next.behavior.show_dock;
                self.apply_config(next);
                self.sync_cc();
            }
            Command::SetVolume(level) => background("volume-set", move || {
                log_err("set volume", WindowsPlatform.set_volume(level));
            }),
            Command::ToggleMute => {
                let muted = self.state.audio().is_some_and(|a| a.muted);
                background("volume-mute", move || {
                    log_err("set mute", WindowsPlatform.set_muted(!muted));
                });
            }
            Command::ToggleDesktop => background("show-desktop", || {
                log_err("toggle desktop", WindowsPlatform.toggle_desktop());
            }),
            Command::Quit => self.quit(),
        }
    }

    // ---- platform events ----

    fn on_platform(&mut self, event: PlatformEvent) {
        self.full_screen_on(&event);
        let audio_before = self.state.audio();
        let changed = self.state.apply(&event);
        self.tray_panel_on_platform(&event);
        self.keyboard_on_platform(&event);
        match event {
            // The first reading (startup) is not a change the user made: no HUD.
            // The open volume panel shows the level itself: no HUD over it.
            PlatformEvent::VolumeChanged { .. }
                if changed && audio_before.is_some() && !self.tray_panels.is_open() =>
            {
                self.show_hud();
            }
            PlatformEvent::RunningSnapshot(apps) => {
                info!(apps = apps.len(), "window snapshot applied");
            }
            PlatformEvent::MonitorsChanged | PlatformEvent::DpiChanged { .. } => {
                self.refresh_monitor();
            }
            PlatformEvent::SettingsChanged => {
                let reduced = !probe::animations_enabled();
                if reduced != self.system_reduced_motion {
                    self.system_reduced_motion = reduced;
                    self.magnifier
                        .set_policy(view::motion_policy(&self.config, reduced));
                }
                // shortcut: re-read on every broadcast instead of filtering lParam
                // "ImmersiveColorSet"; one registry read, broadcasts are rare.
                let light = probe::apps_use_light_theme();
                if light != self.system_light {
                    self.system_light = light;
                    if self.config.appearance.theme == Theme::System {
                        self.apply_visuals(true);
                    }
                }
                self.sync_island();
                // Work area, locale or time format may have changed.
                self.refresh_monitor();
                self.update_clock();
            }
            PlatformEvent::ExplorerRestarted => {
                super::primary_bar::explorer_restarted();
                self.refresh_monitor();
                self.window.reassert_topmost();
            }
            PlatformEvent::PowerResumed | PlatformEvent::ClockTick => self.update_clock(),
            _ => {}
        }
        if changed {
            let audio = self.state.audio();
            if let Some(tip) = &mut self.scene.tooltip
                && let Some(text) = self
                    .scene
                    .items
                    .get(tip.anchor)
                    .and_then(|it| view::tooltip_text(it, audio))
            {
                tip.text = text;
            }
            self.refresh_items();
            self.sync_preview_windows();
        }
    }

    // ---- shutdown ----

    fn quit(&mut self) {
        if self.quitting {
            return;
        }
        self.quitting = true;
        info!("quitting");
        if let Some(cc) = self.cc.take() {
            cc.close();
        }
        // The close emits the last page and window size while `APP` is borrowed: apply them
        // now so the save below includes them.
        self.drain_cc_changes();
        self.save_now();
        // Waits until the taskbar is back (RF-016): the process must not end with it hidden.
        super::primary_bar::shutdown();
        self.anim_timer.stop();
        self.minimize_quit();
        self.clock_timer.stop();
        self.hud_timer.stop();
        self.volume_watch = None;
        // Removes the tray icon and the hooks, then joins the thread.
        self.icon_jobs = None;
        self.keyboard_quit();
        log_err("hide", self.window.set_visible(false));
        match self.platform.take() {
            // The loop ends once the tray icon and hooks are gone (bounded wait).
            Some(p) => {
                stop_platform(p);
                Timer::single_shot(Duration::from_secs(3), quit_loop);
            }
            None => quit_loop(),
        }
    }
}

/// Removes tray icon and hooks, joining the platform thread off the UI thread (it may be
/// inside a synchronous query to one of our windows), then ends the UI loop.
fn stop_platform(p: PlatformThread) {
    background("platform-stop", move || {
        log_err("platform shutdown", p.shutdown());
        info!("platform thread stopped");
        if let Err(e) = slint::invoke_from_event_loop(quit_loop) {
            debug!(error = %e, "UI loop already gone");
        }
    });
}

fn quit_loop() {
    if let Err(e) = slint::quit_event_loop() {
        error!(error = %e, "could not stop the UI loop");
    }
}

fn log_err<E: std::fmt::Display>(what: &str, r: Result<(), E>) {
    if let Err(e) = r {
        warn!(error = %e, op = what, "platform call failed");
    }
}
