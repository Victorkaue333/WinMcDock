//! The island (RF-033): a pill at the top centre of the primary work area showing what is
//! playing and new notifications; it expands into a card after a short hover. GSMTC events
//! arrive from the media watch thread; notices from a 5 s poll (ADR-007 exception: the
//! listener's change event fails without a package). A frame is painted only on change.
//! Timers run only while needed (hover dwell, leave delay, the expand animation, a ≤ 4 Hz
//! progress tick while expanded and playing, the ~15 fps level bars while playing).
//!
//! State lives in its own UI-thread `thread_local!`, apart from the shell's. Re-entrant input
//! (a window message sent while the state is borrowed) is deferred to the next loop turn.
//! Title, artist, cover art and notice text are never logged nor written to disk.

use std::cell::RefCell;
use std::collections::HashSet;
use std::mem::ManuallyDrop;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant, SystemTime};

use slint::{Timer, TimerMode};
use tracing::{debug, error, info, warn};

use crate::animation::motion::{ReducedMagnify, ReducedMotion, ease_out_cubic};
use crate::config::Config;
use crate::core::media::MediaSnapshot;
use crate::core::mic::{MicActivity, mic_line};
use crate::core::notice;
use crate::core::{BgraFrame, LaunchTarget, RgbaImage};
use crate::platform::windows::WindowsPlatform;
use crate::platform::windows::audio::PeakMeter;
use crate::platform::windows::island_window::IslandWindow;
use crate::platform::windows::launcher::shell_open;
use crate::platform::windows::media::{self, MediaWatch};
use crate::platform::windows::mic::{MicWatch, watch_mic};
use crate::platform::windows::notifications::{self, Notice};
use crate::platform::{
    AppLauncher, DisplayProvider, DockSurface, PhysicalRect, PointerButton, SurfaceInput,
};
use crate::presentation::island_painter::{
    Content, IslandButton, IslandFonts, IslandPainter, IslandScene, LevelBars, M, NoticesView,
    frame_size, hit_test,
};

const DWELL: Duration = Duration::from_millis(250);
const LEAVE_DELAY: Duration = Duration::from_millis(600);
const MORPH: Duration = Duration::from_millis(200);
const ANIM_FRAME: Duration = Duration::from_micros(16_667);
/// Progress refresh while expanded and playing (≤ 4 Hz, ADR-007).
const TICK: Duration = Duration::from_millis(500);
/// Level-bar animation while playing: ~15 fps, far below the 60 fps of real motion.
const EQ_FRAME: Duration = Duration::from_millis(66);
/// How long a new notice stays on the pill.
const TOAST_SHOW: Duration = Duration::from_secs(3);
/// How long the full microphone line stays before shrinking to the dot.
const MIC_SHOW: Duration = Duration::from_secs(4);
/// Notification poll period, approved by the maintainer as an ADR-007 exception.
const NOTICE_POLL: Duration = Duration::from_secs(5);

thread_local! {
    // Never dropped: TLS destruction order against Slint's own timer storage is undefined at
    // exit, and the OS frees the window and the watch thread with the process.
    static ISLAND: ManuallyDrop<RefCell<Option<Island>>> =
        const { ManuallyDrop::new(RefCell::new(None)) };
}

fn with_island(f: impl FnOnce(&mut Island) + 'static) {
    ISLAND.with(|cell| match cell.try_borrow_mut() {
        Ok(mut guard) => {
            if let Some(i) = guard.as_mut() {
                f(i);
            }
        }
        Err(_) => Timer::single_shot(Duration::ZERO, move || with_island(f)),
    });
}

fn post(f: impl FnOnce(&mut Island) + Send + 'static) {
    if let Err(e) = slint::invoke_from_event_loop(move || with_island(f)) {
        debug!(error = %e, "UI loop gone; island message dropped");
    }
}

fn background(name: &str, f: impl FnOnce() + Send + 'static) {
    if let Err(e) = std::thread::Builder::new().name(name.into()).spawn(f) {
        error!(error = %e, worker = name, "could not start island worker");
    }
}

/// A full-screen window covers the primary monitor (`true`) or no longer does. Kept apart
/// from `quiet`, which only the notices poller writes.
pub(super) fn set_full_screen(on: bool) {
    with_island(move |i| {
        if i.full_screen != on {
            i.full_screen = on;
            i.refresh();
        }
    });
}

/// Either full-screen source hides the island, whatever it has to show.
fn on_screen(quiet: bool, full_screen: bool, has_content: bool) -> bool {
    !quiet && !full_screen && has_content
}

/// Starts, updates or removes the island for `cfg`. Idempotent; call at startup, after every
/// config change and after system settings change. UI thread only. The island keeps its
/// own dark material whatever the theme, so `_system_light` is unused.
pub(super) fn apply(cfg: &Config, _system_light: bool, system_reduced: bool) {
    let c = &cfg.island;
    let settings = Settings {
        show_media: c.show_media,
        always_show: c.always_show,
        show_notifications: c.show_notifications,
        show_mic: c.show_mic,
    };
    let want = c.enabled && (c.show_media || c.always_show || c.show_notifications || c.show_mic);
    let reduced = !ReducedMotion::from(cfg.animations.reduce_motion)
        .resolve(system_reduced, ReducedMagnify::Snap)
        .bounce;
    ISLAND.with(|cell| {
        let Ok(mut slot) = cell.try_borrow_mut() else {
            // Called from inside an island callback: retry on the next loop turn.
            let cfg = cfg.clone();
            Timer::single_shot(Duration::ZERO, move || apply(&cfg, false, system_reduced));
            return;
        };
        match (slot.as_mut(), want) {
            (None, false) => {}
            (Some(_), false) => {
                if let Some(old) = slot.take() {
                    old.shut_down();
                }
                info!("island off");
            }
            (Some(i), true) => i.configure(settings, reduced, false),
            (None, true) => match Island::new(reduced) {
                Ok(mut i) => {
                    i.configure(settings, reduced, true);
                    *slot = Some(i);
                }
                Err(e) => warn!(error = %e, "island unavailable"),
            },
        }
    });
}

/// Subscribes to media events from a worker (`RequestAsync` blocks for a cross-process call).
fn start_watch() {
    background("island-watch-start", || {
        match media::watch_media(|snap| post(move |i| i.on_media(snap))) {
            Ok(w) => post(move |i| {
                if i.settings.show_media {
                    i.watch = Some(w);
                } else {
                    // Turned off while subscribing.
                    background("island-watch-stop", move || drop(w));
                }
            }),
            Err(e) => warn!(error = %e, "media session unavailable; island stays hidden"),
        }
    });
}

/// The `island` config section, minus `enabled` (a disabled island does not exist).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Settings {
    show_media: bool,
    always_show: bool,
    show_notifications: bool,
    show_mic: bool,
}

/// Subscribes to microphone use from a worker (`watch_mic` waits for its thread to start).
fn start_mic_watch() {
    background("island-mic-start", || {
        match watch_mic(|a| post(move |i| i.on_mic(&a))) {
            Ok(w) => post(move |i| {
                if i.settings.show_mic {
                    i.mic_watch = Some(w);
                } else {
                    background("island-mic-stop", move || drop(w));
                }
            }),
            Err(e) => warn!(error = %e, "microphone activity unavailable"),
        }
    });
}

/// Pointer state of the island; pure, so its transitions are tested without a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Collapsed,
    /// Pointer on the pill, waiting for `DWELL` before expanding.
    Dwelling,
    Expanded,
    /// Pointer left the card, waiting for `LEAVE_DELAY` before collapsing.
    Leaving,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ev {
    Enter,
    Leave,
    Click,
    DwellElapsed,
    LeaveElapsed,
}

impl Phase {
    fn step(self, ev: Ev) -> Phase {
        use Phase::*;
        match (self, ev) {
            (Collapsed, Ev::Enter) => Dwelling,
            (Collapsed | Dwelling, Ev::Click) | (Dwelling, Ev::DwellElapsed) => Expanded,
            (Dwelling, Ev::Leave) | (Leaving, Ev::LeaveElapsed) => Collapsed,
            (Expanded, Ev::Leave) => Leaving,
            (Leaving, Ev::Enter | Ev::Click) => Expanded,
            (p, _) => p,
        }
    }

    fn expanded(self) -> bool {
        matches!(self, Phase::Expanded | Phase::Leaving)
    }
}

struct Island {
    window: IslandWindow,
    painter: IslandPainter,
    settings: Settings,
    watch: Option<MediaWatch>,
    media: Option<MediaSnapshot>,
    /// The window is on screen (see `visible`).
    shown: bool,
    /// A full-screen app owns the screen: hidden, nothing animates.
    quiet: bool,
    /// A window covers the primary monitor (the shell's per-monitor check): hidden.
    full_screen: bool,
    poller: Option<NoticePoller>,
    /// Recent notices, from the last poll; `None` while notices are off or unreadable.
    notices: Option<NoticesView>,
    /// AUMID of the newest notice's app.
    notice_app: Option<String>,
    /// Transient notice line, its 0..=1 growth and the growth animation (start, from, to).
    toast: Option<String>,
    toast_k: f32,
    toast_anim: Option<(Instant, f32, f32)>,
    toast_timer: Timer,
    /// The transient line is the microphone's.
    toast_mic: bool,
    mic_watch: Option<MicWatch>,
    /// "App · gravando" while an app uses the microphone.
    mic: Option<String>,
    /// The pointer is over the window (the first move re-shows the microphone line).
    pointer_in: bool,
    reduced: bool,
    force_expanded: bool,
    phase: Phase,
    morph: f32,
    anim: Option<(Instant, f32)>,
    hover: Option<IslandButton>,
    pressed: Option<IslandButton>,
    scale: f32,
    bounds: PhysicalRect,
    buf: Vec<u8>,
    /// Bumped per cover request, so a late cover of an older track is dropped.
    cover_gen: u64,
    dwell_timer: Timer,
    leave_timer: Timer,
    anim_timer: Timer,
    tick_timer: Timer,
    eq_timer: Timer,
    levels: LevelBars,
    /// Runs while the bars move; `None` falls back to the gentle synthetic motion.
    meter: Option<MeterWorker>,
    eq_epoch: Instant,
    eq_last: Instant,
}

impl Island {
    fn new(reduced: bool) -> Result<Self, String> {
        let painter = IslandPainter::new(load_fonts().map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        let window = IslandWindow::create(|input| with_island(move |i| i.on_input(input)))
            .map_err(|e| e.to_string())?;
        let force_expanded = std::env::var("WINMCDOCK_ISLAND_FORCE_EXPANDED").as_deref() == Ok("1");
        let mut island = Self {
            window,
            painter,
            settings: Settings::default(),
            watch: None,
            media: None,
            shown: false,
            quiet: false,
            full_screen: false,
            poller: None,
            notices: None,
            notice_app: None,
            toast: None,
            toast_k: 0.0,
            toast_anim: None,
            toast_timer: Timer::default(),
            toast_mic: false,
            mic_watch: None,
            mic: None,
            pointer_in: false,
            reduced,
            force_expanded,
            phase: Phase::Collapsed,
            morph: 0.0,
            anim: None,
            hover: None,
            pressed: None,
            scale: 1.0,
            bounds: PhysicalRect::default(),
            buf: Vec::new(),
            cover_gen: 0,
            dwell_timer: Timer::default(),
            leave_timer: Timer::default(),
            anim_timer: Timer::default(),
            tick_timer: Timer::default(),
            eq_timer: Timer::default(),
            levels: LevelBars::default(),
            meter: None,
            eq_epoch: Instant::now(),
            eq_last: Instant::now(),
        };
        if force_expanded {
            island.phase = Phase::Expanded;
            island.morph = 1.0;
        }
        island.relayout();
        Ok(island)
    }

    /// Applies the `island` settings live; the first call (from all-off) starts the sources.
    /// `initial`: the island was just created (app start or turned on), not a toggle.
    fn configure(&mut self, settings: Settings, reduced: bool, initial: bool) {
        let old = std::mem::replace(&mut self.settings, settings);
        if settings.show_media != old.show_media {
            if settings.show_media {
                start_watch();
            } else {
                if let Some(w) = self.watch.take() {
                    background("island-watch-stop", move || drop(w));
                }
                self.media = None;
                self.painter.set_cover(None);
            }
        }
        if settings.show_notifications != old.show_notifications {
            if settings.show_notifications {
                if !initial {
                    ask_notification_access();
                }
                self.poller = NoticePoller::start();
            } else {
                self.poller = None;
                self.notices = None;
                self.notice_app = None;
                self.quiet = false;
                self.set_toast_off();
            }
        }
        if settings.show_mic != old.show_mic {
            if settings.show_mic {
                start_mic_watch();
            } else {
                if let Some(w) = self.mic_watch.take() {
                    background("island-mic-stop", move || drop(w));
                }
                self.mic = None;
                if self.toast_mic {
                    self.set_toast_off();
                }
            }
        }
        self.reduced = reduced;
        self.refresh();
    }

    /// On screen when something is playing, a notice is showing, an app uses the microphone
    /// or "always show" is on; never while a full-screen app owns the screen.
    fn visible(&self) -> bool {
        on_screen(
            self.quiet,
            self.full_screen,
            self.media.is_some()
                || self.toast.is_some()
                || self.mic.is_some()
                || self.settings.always_show,
        )
    }

    fn content(&self) -> Content {
        Content::new(
            self.media.is_some(),
            self.notices.as_ref(),
            self.mic.is_some(),
        )
    }

    /// Shows or hides for the current state, sets the timers, repaints.
    fn refresh(&mut self) {
        if self.visible() {
            if !self.shown {
                // Becoming visible: the work area may have moved since the last show.
                self.relayout();
                self.shown = true;
            }
        } else if self.shown {
            self.shown = false;
            self.dwell_timer.stop();
            self.leave_timer.stop();
            (self.hover, self.pressed) = (None, None);
            if !self.force_expanded {
                self.phase = Phase::Collapsed;
                self.morph = 0.0;
                self.anim = None;
            }
            if let Err(e) = self.window.set_visible(false) {
                debug!(error = %e, "island hide failed");
            }
        }
        // Timers first, so a pause paints the static bars right away.
        self.update_tick();
        self.render();
    }

    /// Hides at once; the watch is stopped on a worker (its unsubscribe is a cross-process call).
    fn shut_down(mut self) {
        if let Err(e) = self.window.set_visible(false) {
            debug!(error = %e, "island hide failed");
        }
        if let Some(w) = self.watch.take() {
            background("island-watch-stop", move || drop(w));
        }
        if let Some(w) = self.mic_watch.take() {
            background("island-mic-stop", move || drop(w));
        }
    }

    /// Primary monitor's work area: top centre, `top_gap` below its top edge.
    fn relayout(&mut self) {
        let monitors = match WindowsPlatform.monitors() {
            Ok(m) => m,
            Err(e) => {
                warn!(error = %e, "island: monitors unavailable");
                return;
            }
        };
        let Some(m) = monitors.iter().find(|m| m.is_primary).or(monitors.first()) else {
            return;
        };
        self.scale = m.scale();
        let (w, h) = frame_size(self.scale);
        let wa = m.work_area;
        self.bounds = PhysicalRect {
            x: wa.x + (wa.width as i32 - w as i32) / 2,
            y: wa.y + ((M.top_gap - M.margin) * self.scale).round() as i32,
            width: w,
            height: h,
        };
    }

    fn on_media(&mut self, snap: Option<MediaSnapshot>) {
        if !self.settings.show_media {
            return; // late event from a watch being stopped
        }
        if let Some(s) = &snap
            && self.media.as_ref().is_none_or(|old| !old.same_track(s))
        {
            self.request_cover(s.has_thumbnail);
        }
        self.media = snap;
        self.refresh();
    }

    fn on_quiet(&mut self, quiet: bool) {
        if quiet != self.quiet {
            self.quiet = quiet;
            if quiet {
                self.set_toast_off();
            }
            self.refresh();
        }
    }

    fn on_notices(&mut self, view: NoticesView, app: Option<String>) {
        if self.settings.show_notifications {
            self.notices = Some(view);
            self.notice_app = app;
            self.refresh();
        }
    }

    fn on_new_notice(&mut self, text: String) {
        if !self.settings.show_notifications || self.quiet {
            return;
        }
        self.show_line(text, false, TOAST_SHOW);
    }

    fn on_mic(&mut self, activity: &MicActivity) {
        if !self.settings.show_mic {
            return; // late event from a watch being stopped
        }
        let line = mic_line(activity);
        if line == self.mic {
            return;
        }
        let names: Vec<&str> = activity.apps.iter().map(|a| a.name.as_str()).collect();
        debug!(apps = ?names, "microphone use changed");
        self.mic = line;
        match self.mic.clone() {
            Some(text) => self.show_mic_line(text),
            None if self.toast_mic => self.set_toast_off(),
            None => {}
        }
        self.refresh();
    }

    /// The full microphone line, unless a notice is on the pill now.
    fn show_mic_line(&mut self, text: String) {
        if self.quiet || (self.toast.is_some() && !self.toast_mic) {
            return;
        }
        self.show_line(text, true, MIC_SHOW);
    }

    /// Puts a transient line on the pill for `show`, growing it in.
    fn show_line(&mut self, text: String, mic: bool, show: Duration) {
        self.toast = Some(text);
        self.toast_mic = mic;
        self.toast_timer.start(TimerMode::SingleShot, show, || {
            with_island(|i| i.animate_toast(0.0))
        });
        self.refresh();
        self.animate_toast(1.0);
    }

    fn set_toast_off(&mut self) {
        self.toast_timer.stop();
        (self.toast, self.toast_k, self.toast_anim) = (None, 0.0, None);
        self.toast_mic = false;
    }

    /// Grows (1) or shrinks (0) the pill's notice line; at 0 the notice is gone.
    fn animate_toast(&mut self, target: f32) {
        if self.reduced || !self.shown {
            self.toast_k = target;
            if target == 0.0 {
                self.set_toast_off();
            }
            self.refresh();
        } else {
            self.toast_anim = Some((Instant::now(), self.toast_k, target));
            self.start_anim();
        }
    }

    fn start_anim(&mut self) {
        if !self.anim_timer.running() {
            self.anim_timer.start(TimerMode::Repeated, ANIM_FRAME, || {
                with_island(Island::anim_frame)
            });
        }
        self.anim_frame();
    }

    fn request_cover(&mut self, has_thumbnail: bool) {
        self.cover_gen += 1;
        self.painter.set_cover(None);
        if !has_thumbnail {
            return;
        }
        let (generation, px) = (self.cover_gen, (M.card_cover * self.scale).ceil() as u32);
        background("island-cover", move || {
            let cover = media::current_cover(px).unwrap_or_else(|e| {
                debug!(error = %e, "cover unavailable");
                None
            });
            post(move |i| i.on_cover(generation, cover));
        });
    }

    fn on_cover(&mut self, generation: u64, cover: Option<RgbaImage>) {
        if generation == self.cover_gen {
            self.painter.set_cover(cover.as_ref());
            self.render();
        }
    }

    fn on_input(&mut self, input: SurfaceInput) {
        if !self.shown {
            return;
        }
        let expandable = self.content().expandable();
        match input {
            SurfaceInput::Move { x, y } => {
                if !std::mem::replace(&mut self.pointer_in, true)
                    && self.toast.is_none()
                    && let Some(text) = self.mic.clone()
                {
                    self.show_mic_line(text);
                }
                if expandable {
                    self.event(Ev::Enter);
                }
                self.set_hover(self.button_at(x, y));
            }
            SurfaceInput::Leave => {
                self.pointer_in = false;
                self.pressed = None;
                self.set_hover(None);
                self.event(Ev::Leave);
            }
            SurfaceInput::Press {
                button: PointerButton::Left,
                x,
                y,
            } => match self.button_at(x, y) {
                Some(b) => {
                    self.pressed = Some(b);
                    self.render();
                }
                None if expandable => self.event(Ev::Click),
                None => {}
            },
            SurfaceInput::Release {
                button: PointerButton::Left,
                x,
                y,
            } => {
                let hit = self.button_at(x, y);
                if let Some(b) = self.pressed.take() {
                    if hit == Some(b) {
                        self.on_button(b);
                    }
                    self.render();
                }
            }
            SurfaceInput::DpiChanged { .. } => {
                self.relayout();
                self.render();
            }
            _ => {}
        }
    }

    fn button_at(&self, x: i32, y: i32) -> Option<IslandButton> {
        hit_test(self.scale, self.morph >= 1.0, self.content(), x, y)
    }

    /// Every action blocks on a cross-process call: run it on a worker.
    fn on_button(&self, b: IslandButton) {
        match b {
            IslandButton::Previous | IslandButton::PlayPause | IslandButton::Next => {
                send_command(b)
            }
            IslandButton::OpenNotice => {
                let Some(id) = self.notice_app.clone() else {
                    return;
                };
                background("island-open-app", move || {
                    let r = WindowsPlatform
                        .launch(&LaunchTarget::AppUserModelId { id: id.clone() })
                        // Unpackaged apps: the shell resolves their AUMID through AppsFolder.
                        .or_else(|_| shell_open(Path::new(&format!(r"shell:AppsFolder\{id}"))));
                    if let Err(e) = r {
                        warn!(error = %e, "could not open the notice's app");
                    }
                });
            }
            IslandButton::ViewAll => background("island-open-notices", || {
                if let Err(e) = shell_open(Path::new("ms-actioncenter:")) {
                    warn!(error = %e, "could not open the notification center");
                }
            }),
        }
    }

    fn set_hover(&mut self, b: Option<IslandButton>) {
        if b != self.hover {
            self.hover = b;
            self.render();
        }
    }

    fn event(&mut self, ev: Ev) {
        if self.force_expanded {
            return;
        }
        let (old, new) = (self.phase, self.phase.step(ev));
        if old == new {
            return;
        }
        self.phase = new;
        match new {
            Phase::Dwelling => self.dwell_timer.start(TimerMode::SingleShot, DWELL, || {
                with_island(|i| i.event(Ev::DwellElapsed))
            }),
            Phase::Leaving => self
                .leave_timer
                .start(TimerMode::SingleShot, LEAVE_DELAY, || {
                    with_island(|i| i.event(Ev::LeaveElapsed))
                }),
            Phase::Expanded | Phase::Collapsed => {
                self.dwell_timer.stop();
                self.leave_timer.stop();
            }
        }
        if old.expanded() != new.expanded() {
            self.animate_to(if new.expanded() { 1.0 } else { 0.0 });
        }
    }

    fn animate_to(&mut self, target: f32) {
        if self.reduced {
            self.anim_timer.stop();
            self.morph = target;
            self.render();
        } else {
            self.anim = Some((Instant::now(), self.morph));
            self.start_anim();
        }
        self.update_tick();
    }

    /// One frame of the expand morph and of the notice line's growth, whichever run.
    fn anim_frame(&mut self) {
        let progress =
            |start: Instant| (start.elapsed().as_secs_f32() / MORPH.as_secs_f32()).min(1.0);
        if let Some((start, from)) = self.anim {
            let target = if self.phase.expanded() { 1.0 } else { 0.0 };
            let t = progress(start);
            self.morph = from + (target - from) * ease_out_cubic(t);
            if t >= 1.0 {
                self.morph = target;
                self.anim = None;
                self.update_tick();
            }
        }
        let mut toast_gone = false;
        if let Some((start, from, to)) = self.toast_anim {
            let t = progress(start);
            self.toast_k = from + (to - from) * ease_out_cubic(t);
            if t >= 1.0 {
                self.toast_k = to;
                self.toast_anim = None;
                toast_gone = to == 0.0;
            }
        }
        if self.anim.is_none() && self.toast_anim.is_none() {
            self.anim_timer.stop();
        }
        if toast_gone {
            self.set_toast_off();
            self.refresh();
        } else {
            self.render();
        }
    }

    /// Timers run only when needed: the level bars move while visible, playing and with
    /// motion allowed; otherwise the progress tick runs while the card is open over a playing
    /// track (the bar frames already refresh the progress).
    fn update_tick(&mut self) {
        let playing = self.shown && self.media.as_ref().is_some_and(|m| m.playing);
        let eq = playing && !self.reduced;
        if eq && !self.eq_timer.running() {
            self.meter = MeterWorker::start();
            (self.eq_epoch, self.eq_last) = (Instant::now(), Instant::now());
            self.eq_timer.start(TimerMode::Repeated, EQ_FRAME, || {
                with_island(Island::eq_frame)
            });
        } else if !eq && self.eq_timer.running() {
            self.eq_timer.stop();
            self.meter = None;
            self.levels = LevelBars::default();
        }
        let need = !eq
            && self.shown
            && self.morph >= 1.0
            && self
                .media
                .as_ref()
                .is_some_and(|m| m.playing && !m.duration.is_zero());
        if need && !self.tick_timer.running() {
            self.tick_timer
                .start(TimerMode::Repeated, TICK, || with_island(Island::render));
        } else if !need {
            self.tick_timer.stop();
        }
    }

    fn eq_frame(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.eq_last).as_secs_f32();
        self.eq_last = now;
        let peak = self.meter.as_ref().and_then(MeterWorker::peak);
        let t = now.duration_since(self.eq_epoch).as_secs_f32();
        self.levels.update(peak, t, dt);
        self.render();
    }

    fn render(&mut self) {
        if !self.shown {
            return; // presenting would show the window again
        }
        let media = self.media.as_ref();
        let scene = IslandScene {
            media,
            notices: self.notices.as_ref(),
            toast: self.toast.as_deref().map(|t| (t, self.toast_k)),
            toast_mic: self.toast_mic,
            mic: self.mic.as_deref(),
            position: media.map_or(Duration::ZERO, |m| m.position_now(SystemTime::now())),
            morph: self.morph,
            hover: self.hover,
            pressed: self.pressed,
            levels: self.eq_timer.running().then(|| self.levels.heights()),
            scale: self.scale,
        };
        let mut buf = std::mem::take(&mut self.buf);
        let (w, h) = self.painter.paint_into(&scene, &mut buf);
        let Some(frame) = BgraFrame::new(w, h, buf) else {
            return;
        };
        if (w, h) != (self.bounds.width, self.bounds.height) {
            self.relayout();
        }
        if let Err(e) = self.window.present(&frame, self.bounds) {
            warn!(error = %e, "island frame not presented");
        }
        self.buf = frame.into_pixels();
    }
}

/// Reads the endpoint peak on its own thread while the bars animate, so the UI thread never
/// calls into the audio service. Stops (unjoined, within one period) when dropped.
struct MeterWorker {
    stop: Arc<AtomicBool>,
    /// f32 bits of the last peak; NaN = no meter (synthetic motion).
    peak: Arc<AtomicU32>,
}

impl MeterWorker {
    fn start() -> Option<Self> {
        let (stop, peak) = (
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicU32::new(0)),
        );
        let (s, p) = (Arc::clone(&stop), Arc::clone(&peak));
        let spawned = std::thread::Builder::new()
            .name("island-meter".into())
            .spawn(move || {
                // shortcut: follows the default device as of play start; a switch mid-track
                // shows flat bars until the next play/pause. Upgrade: IMMNotificationClient.
                let meter = PeakMeter::open()
                    .inspect_err(|e| debug!(error = %e, "no peak meter; synthetic level bars"))
                    .ok();
                while !s.load(Ordering::Relaxed) {
                    let v = meter.as_ref().and_then(|m| m.peak().ok());
                    p.store(v.unwrap_or(f32::NAN).to_bits(), Ordering::Relaxed);
                    if v.is_none() {
                        break; // failure is logged by the adapter; synthetic motion from now on
                    }
                    std::thread::sleep(EQ_FRAME);
                }
            });
        match spawned {
            Ok(_) => Some(Self { stop, peak }),
            Err(e) => {
                warn!(error = %e, "island meter thread unavailable");
                None
            }
        }
    }

    fn peak(&self) -> Option<f32> {
        let v = f32::from_bits(self.peak.load(Ordering::Relaxed));
        (!v.is_nan()).then_some(v)
    }
}

impl Drop for MeterWorker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Asks Windows for notification access when the user turns notices on and it is not
/// allowed yet. Fire and forget: the poll picks up the answer on its next read.
fn ask_notification_access() {
    match notifications::notification_access() {
        Ok(notifications::NotificationAccess::Allowed) => {}
        Ok(_) => {
            if let Err(e) = notifications::ask_notification_access() {
                warn!(error = %e, "could not ask for notification access");
            }
        }
        Err(e) => debug!(error = %e, "notification access state unknown"),
    }
}

/// Reads the notification center every `NOTICE_POLL` on its own thread while notices are on,
/// and the full-screen state with it. Stops (unjoined, within one period) when dropped.
struct NoticePoller {
    stop: Arc<AtomicBool>,
}

impl NoticePoller {
    fn start() -> Option<Self> {
        let stop = Arc::new(AtomicBool::new(false));
        let s = Arc::clone(&stop);
        let spawned = std::thread::Builder::new()
            .name("island-notices".into())
            .spawn(move || poll_notices(&s));
        match spawned {
            Ok(_) => Some(Self { stop }),
            Err(e) => {
                warn!(error = %e, "island notice poll unavailable");
                None
            }
        }
    }
}

impl Drop for NoticePoller {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn poll_notices(stop: &AtomicBool) {
    // `None` until the first read: notices already there at start are never replayed.
    let mut seen: Option<HashSet<u32>> = None;
    let mut last: Option<(NoticesView, Option<String>)> = None;
    let (mut quiet, mut failing) = (false, false);
    let send = |f: Box<dyn FnOnce(&mut Island) + Send>| {
        if !stop.load(Ordering::Relaxed) {
            post(f);
        }
    };
    while !stop.load(Ordering::Relaxed) {
        let busy = notifications::full_screen_busy().unwrap_or_else(|e| {
            debug!(error = %e, "full-screen state unknown");
            false
        });
        if busy != quiet {
            quiet = busy;
            seen = None; // what arrives meanwhile is not replayed afterwards
            send(Box::new(move |i| i.on_quiet(busy)));
        }
        if !quiet {
            match notifications::recent_notices() {
                Ok(list) => {
                    failing = false;
                    if let Some(text) = seen.as_ref().and_then(|old| toast_text(old, &list)) {
                        send(Box::new(move |i| i.on_new_notice(text)));
                    }
                    seen = Some(list.iter().map(|n| n.id).collect());
                    let now = summary(&list);
                    if last.as_ref() != Some(&now) {
                        last = Some(now.clone());
                        send(Box::new(move |i| i.on_notices(now.0, now.1)));
                    }
                }
                Err(e) if !failing => {
                    failing = true;
                    debug!(error = %e, "notices unreadable (access not granted?)");
                }
                Err(_) => {}
            }
        }
        std::thread::sleep(NOTICE_POLL);
    }
}

/// The pill's line for notices absent from `seen` (`list` is newest first): the newest one,
/// plus how many more came in the same poll. `None` when nothing is new.
fn toast_text(seen: &HashSet<u32>, list: &[Notice]) -> Option<String> {
    let (newest, more) = notice::fresh(seen, list)?;
    debug!(app = %newest.app_name, more, "new notice");
    Some(notice::toast_line(newest, more))
}

/// The card's notices part and the newest notice's AUMID.
fn summary(list: &[Notice]) -> (NoticesView, Option<String>) {
    let newest = list.first();
    let view = NoticesView {
        count: list.len(),
        latest: newest.map(notice::notice_line),
        can_open: newest.is_some_and(|n| n.app_id.is_some()),
    };
    (view, newest.and_then(|n| n.app_id.clone()))
}

/// Transport commands block on a cross-process call: run them on a worker.
fn send_command(b: IslandButton) {
    background("island-command", move || {
        let r = match b {
            IslandButton::Previous => media::previous(),
            IslandButton::PlayPause => media::play_pause(),
            IslandButton::Next => media::next(),
            IslandButton::OpenNotice | IslandButton::ViewAll => return,
        };
        if let Err(e) = r {
            warn!(error = %e, button = ?b, "media command failed");
        }
    });
}

/// Same system font as the Dock plus Segoe UI Bold for the title, read at run time (ADR-016).
fn load_fonts() -> std::io::Result<IslandFonts> {
    let dir = PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into()))
        .join("Fonts");
    let text = std::fs::read(dir.join("SegUIVar.ttf"))
        .or_else(|_| std::fs::read(dir.join("segoeui.ttf")))?;
    let bold = std::fs::read(dir.join("segoeuib.ttf"))
        .inspect_err(|e| debug!(error = %e, "no bold font; island title in regular"))
        .ok();
    Ok(IslandFonts { text, bold })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn either_full_screen_source_hides_the_island() {
        assert!(on_screen(false, false, true));
        assert!(!on_screen(true, false, true));
        assert!(!on_screen(false, true, true));
        assert!(!on_screen(false, false, false));
    }

    fn run(evs: &[Ev]) -> Phase {
        evs.iter().fold(Phase::Collapsed, |p, e| p.step(*e))
    }

    #[test]
    fn hover_dwell_expands_and_leave_collapses_after_delay() {
        use Ev::*;
        assert_eq!(run(&[Enter]), Phase::Dwelling);
        assert_eq!(run(&[Enter, Enter]), Phase::Dwelling);
        assert_eq!(run(&[Enter, DwellElapsed]), Phase::Expanded);
        assert_eq!(
            run(&[Enter, Leave]),
            Phase::Collapsed,
            "quick pass does not expand"
        );
        assert_eq!(run(&[Enter, Leave, DwellElapsed]), Phase::Collapsed);
        assert_eq!(run(&[Enter, DwellElapsed, Leave]), Phase::Leaving);
        assert!(Phase::Leaving.expanded());
        assert_eq!(run(&[Enter, DwellElapsed, Leave, Enter]), Phase::Expanded);
        assert_eq!(
            run(&[Enter, DwellElapsed, Leave, LeaveElapsed]),
            Phase::Collapsed
        );
        // A stale leave timer after re-entering changes nothing.
        assert_eq!(
            run(&[Enter, DwellElapsed, Leave, Enter, LeaveElapsed]),
            Phase::Expanded
        );
        assert_eq!(run(&[Click]), Phase::Expanded, "a click opens at once");
        assert_eq!(run(&[Enter, Click]), Phase::Expanded);
    }

    fn notice(id: u32, app: &str, title: &str, app_id: Option<&str>) -> Notice {
        Notice {
            id,
            app_name: app.into(),
            app_id: app_id.map(Into::into),
            title: title.into(),
            arrived: None,
        }
    }

    #[test]
    fn only_new_notices_make_a_toast_and_a_burst_shows_its_count() {
        let list = [
            notice(4, "Chat", "Oi", Some("chat.app")),
            notice(3, "Mail", "", None),
            notice(1, "Old", "x", None),
        ];
        let seen: HashSet<u32> = [1, 2].into();
        assert_eq!(toast_text(&seen, &list).as_deref(), Some("Chat · Oi  +1"));
        let seen: HashSet<u32> = [1, 4].into();
        assert_eq!(toast_text(&seen, &list).as_deref(), Some("Mail"));
        let seen: HashSet<u32> = [1, 3, 4].into();
        assert_eq!(toast_text(&seen, &list), None, "nothing new, nothing shown");

        let (view, app) = summary(&list);
        assert_eq!(view.count, 3);
        assert_eq!(view.latest.as_deref(), Some("Chat · Oi"));
        assert!(view.can_open);
        assert_eq!(app.as_deref(), Some("chat.app"));
        let (empty, app) = summary(&[]);
        assert!(empty == NoticesView::default() && app.is_none());
    }
}
