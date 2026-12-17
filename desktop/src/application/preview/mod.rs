//! Window previews (RF-019): after a short rest on a running app's icon, a popup above it
//! shows a live DWM thumbnail per window (PoC-13), with title, close button and, for the app
//! that owns the media session, transport buttons.
//!
//! Event-driven (ADR-007): one single-shot timer for the dwell and grace delays, plus a short
//! fade timer while opening. Thumbnails are registered only while the popup is visible.
//! State lives in its own UI-thread `thread_local!`, like the island's. Window titles are
//! user data: never logged.

use std::cell::RefCell;
use std::mem::ManuallyDrop;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use slint::{Timer, TimerMode};
use tracing::{debug, error, warn};

use crate::core::media::MediaSnapshot;
use crate::core::{AppId, BgraFrame, RgbaImage, WindowInfo};
use crate::platform::windows::WindowsPlatform;
use crate::platform::windows::media;
use crate::platform::windows::thumbnail::PreviewWindow;
use crate::platform::{PhysicalRect, PointerButton, SurfaceInput, WindowManager};
use crate::presentation::preview_painter::{
    FADE, FADE_OUT, Hover, HoverAction, MAX_CARDS, MediaButton, PM, PreviewCard, PreviewHit,
    PreviewLayout, PreviewPainter, PreviewScene, fade_alpha, hides_tooltip, hit_test,
    is_media_source, place, same_cards,
};

const FADE_FRAME: Duration = Duration::from_micros(16_667);

thread_local! {
    // Never dropped: same reason as the island (TLS order against Slint's timers at exit).
    static PREVIEW: ManuallyDrop<RefCell<Option<Preview>>> =
        const { ManuallyDrop::new(RefCell::new(None)) };
}

/// The app under the pointer on the Dock, with everything the popup needs.
pub(super) struct Target {
    pub app_id: AppId,
    pub windows: Vec<WindowInfo>,
    pub icon: Option<Arc<RgbaImage>>,
    /// Icon centre x and Dock frame top, physical px.
    pub anchor_x: i32,
    pub anchor_top: i32,
    pub work: PhysicalRect,
    pub scale: f32,
    pub reduced_motion: bool,
    /// Light Dock theme (the popup follows it).
    pub light: bool,
    /// Rest on the icon before the popup opens (`windows.preview_delay_ms`).
    pub dwell: Duration,
}

/// Dock hover hook: the hovered app (`None` = not on an app with windows). Returns true
/// while the popup shows the hovered app, so the Dock hides its name tooltip.
pub(super) fn hover(target: Option<Target>) -> bool {
    let target = target.filter(|t| !t.windows.is_empty());
    let hovered = target.as_ref().map(|t| t.app_id.clone());
    with_preview_now(|p| {
        let changed = match (&target, &p.target) {
            (Some(t), Some(old)) => t.app_id != old.app_id,
            (Some(_), None) => true,
            (None, _) => false,
        };
        let on = target.is_some();
        if let Some(t) = target {
            p.target = Some(t);
        }
        let dwell = p.target.as_ref().map_or(Duration::ZERO, |t| t.dwell);
        let action = p.hover.icon(on, changed, dwell);
        p.apply(action);
        hides_tooltip(
            p.hover.is_open(),
            p.shown.as_ref().map(|s| &s.app_id),
            hovered.as_ref(),
        )
    })
    .unwrap_or(false)
}

/// Closes at once (press on the Dock, drag, context menu, item list change).
pub(super) fn dismiss() {
    with_preview(|p| {
        let a = p.hover.close();
        p.apply(a);
    });
}

/// The popup is open (auto-hide keeps the Dock shown meanwhile).
pub(super) fn is_open() -> bool {
    with_preview_now(|p| p.hover.is_open()).unwrap_or(false)
}

/// The window list changed (any cause). `windows_of` gives the current windows of an app;
/// the open popup updates, re-registers or closes. Nothing happens while it is closed.
pub(super) fn windows_changed(windows_of: impl FnOnce(&AppId) -> Vec<WindowInfo>) {
    PREVIEW.with(|cell| {
        // shortcut: a re-entrant call skips this update; the next window event catches up.
        let Ok(mut slot) = cell.try_borrow_mut() else {
            return;
        };
        let Some(p) = slot.as_mut() else { return };
        let Some(app) = p.shown.as_ref().map(|s| s.app_id.clone()) else {
            return;
        };
        p.update_windows(windows_of(&app));
    });
}

/// Runs `f` now; creates the controller on first use. `None` when it is borrowed (a
/// re-entrant call) or cannot be created.
fn with_preview_now<R>(f: impl FnOnce(&mut Preview) -> R) -> Option<R> {
    PREVIEW.with(|cell| {
        let mut slot = cell.try_borrow_mut().ok()?;
        if slot.is_none() {
            match Preview::new() {
                Ok(p) => *slot = Some(p),
                Err(e) => {
                    warn!(error = %e, "window previews unavailable");
                    return None;
                }
            }
        }
        slot.as_mut().map(f)
    })
}

/// Runs `f` on the controller now, or on the next loop turn if it is borrowed.
fn with_preview(f: impl FnOnce(&mut Preview) + 'static) {
    PREVIEW.with(|cell| match cell.try_borrow_mut() {
        Ok(mut guard) => {
            if let Some(p) = guard.as_mut() {
                f(p);
            }
        }
        Err(_) => Timer::single_shot(Duration::ZERO, move || with_preview(f)),
    });
}

fn post(f: impl FnOnce(&mut Preview) + Send + 'static) {
    if let Err(e) = slint::invoke_from_event_loop(move || with_preview(f)) {
        debug!(error = %e, "UI loop gone; preview message dropped");
    }
}

fn background(name: &str, f: impl FnOnce() + Send + 'static) {
    if let Err(e) = std::thread::Builder::new().name(name.into()).spawn(f) {
        error!(error = %e, worker = name, "could not start preview worker");
    }
}

/// What is on screen.
struct Shown {
    app_id: AppId,
    windows: Vec<WindowInfo>,
    sizes: Vec<Option<(u32, u32)>>,
    layout: PreviewLayout,
    media: Option<bool>,
    alpha: u8,
}

struct Preview {
    window: PreviewWindow,
    painter: PreviewPainter,
    hover: Hover,
    timer: Timer,
    fade_timer: Timer,
    fade_start: Instant,
    /// Fading out before the hide; input is ignored meanwhile.
    fading_out: bool,
    target: Option<Target>,
    shown: Option<Shown>,
    /// Latest GSMTC session, read once per opening on a worker.
    media: Option<MediaSnapshot>,
    pointer: Option<PreviewHit>,
    pressed: Option<PreviewHit>,
    frame: Vec<u8>,
}

impl Preview {
    fn new() -> Result<Self, String> {
        let window = PreviewWindow::create(|input| with_preview(move |p| p.on_input(input)))
            .map_err(|e| e.to_string())?;
        let dir = PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into()))
            .join("Fonts");
        let font = std::fs::read(dir.join("SegUIVar.ttf"))
            .or_else(|_| std::fs::read(dir.join("segoeui.ttf")))
            .map_err(|e| e.to_string())?;
        let painter = PreviewPainter::new(font).map_err(|e| e.to_string())?;
        Ok(Self {
            window,
            painter,
            hover: Hover::default(),
            timer: Timer::default(),
            fade_timer: Timer::default(),
            fade_start: Instant::now(),
            fading_out: false,
            target: None,
            shown: None,
            media: None,
            pointer: None,
            pressed: None,
            frame: Vec::new(),
        })
    }

    fn apply(&mut self, action: HoverAction) {
        match action {
            HoverAction::Nothing => {}
            HoverAction::Arm(d) => self.timer.start(TimerMode::SingleShot, d, || {
                with_preview(|p| {
                    let a = p.hover.timer();
                    p.apply(a);
                })
            }),
            HoverAction::Disarm => self.timer.stop(),
            HoverAction::Open => {
                let fade = !self.target.as_ref().is_some_and(|t| t.reduced_motion);
                self.show(fade);
                super::shell::hide_tooltip();
                self.refresh_media();
            }
            HoverAction::Switch => {
                self.timer.stop();
                self.show(false);
                self.refresh_media();
            }
            HoverAction::Close => self.close(),
        }
    }

    /// Hides with a short fade-out, or at once with reduced motion.
    fn close(&mut self) {
        let reduced = self.target.as_ref().is_none_or(|t| t.reduced_motion);
        if self.shown.is_none() || reduced {
            return self.hide();
        }
        if self.fading_out {
            return;
        }
        self.timer.stop();
        self.fading_out = true;
        self.pointer = None;
        self.pressed = None;
        self.fade_start = Instant::now();
        self.fade_timer.start(TimerMode::Repeated, FADE_FRAME, || {
            with_preview(Preview::fade)
        });
    }

    fn update_windows(&mut self, now: Vec<WindowInfo>) {
        let Some(s) = &mut self.shown else { return };
        if self.fading_out {
            return;
        }
        if let Some(t) = self.target.as_mut().filter(|t| t.app_id == s.app_id) {
            t.windows = now.clone();
        }
        let cards: Vec<WindowInfo> = now.into_iter().take(MAX_CARDS).collect();
        if cards.is_empty() {
            let a = self.hover.close();
            return self.apply(a);
        }
        if cards == s.windows {
            return;
        }
        if same_cards(&s.windows, &cards) {
            // Only titles changed: repaint, keep the registered thumbnails.
            s.windows = cards;
            self.render();
        } else {
            self.show(false);
        }
    }

    fn show(&mut self, fade: bool) {
        let Some(t) = &self.target else {
            return self.hide();
        };
        let windows: Vec<WindowInfo> = t.windows.iter().take(MAX_CARDS).cloned().collect();
        let ids: Vec<_> = windows.iter().map(|w| w.id).collect();
        let sizes = self.window.register(&ids);
        self.fade_timer.stop();
        self.fading_out = false;
        self.pointer = None;
        self.pressed = None;
        self.shown = Some(Shown {
            app_id: t.app_id.clone(),
            media: self.media_state(&t.app_id, &windows),
            windows,
            sizes,
            layout: crate::presentation::preview_painter::layout(&[], false, 1.0),
            alpha: if fade { 0 } else { 255 },
        });
        self.render();
        if fade {
            self.fade_start = Instant::now();
            self.fade_timer.start(TimerMode::Repeated, FADE_FRAME, || {
                with_preview(Preview::fade)
            });
        }
    }

    fn fade(&mut self) {
        let out = self.fading_out;
        let alpha = fade_alpha(
            self.fade_start.elapsed(),
            if out { FADE_OUT } else { FADE },
            out,
        );
        if out && alpha == 0 {
            // Not `hide`: a new dwell may already be running on the hover timer.
            return self.hide_window();
        }
        let Some(s) = &mut self.shown else {
            return self.fade_timer.stop();
        };
        s.alpha = alpha;
        if let Err(e) = self.window.set_alpha(alpha) {
            debug!(error = %e, "preview fade step failed");
        }
        self.window.place(&thumb_rects(s), alpha);
        if alpha == 255 {
            self.fade_timer.stop();
        }
    }

    fn hide(&mut self) {
        self.timer.stop();
        self.hide_window();
    }

    fn hide_window(&mut self) {
        self.fade_timer.stop();
        self.fading_out = false;
        self.window.hide();
        self.shown = None;
        self.pointer = None;
        self.pressed = None;
    }

    fn media_state(&self, app_id: &AppId, windows: &[WindowInfo]) -> Option<bool> {
        let m = self.media.as_ref()?;
        windows
            .iter()
            .any(|w| {
                is_media_source(
                    &m.app_id,
                    app_id.as_str(),
                    w.exe.as_ref().map(AppId::as_str),
                )
            })
            .then_some(m.playing)
    }

    /// Reads the media session on a worker (cross-process call) and re-renders if needed.
    fn refresh_media(&self) {
        background("preview-media", || {
            let snap = media::current_media().unwrap_or_else(|e| {
                debug!(error = %e, "media session unreadable");
                None
            });
            post(move |p| {
                p.media = snap;
                let Some(s) = &p.shown else { return };
                let state = p.media_state(&s.app_id, &s.windows);
                if state != s.media {
                    if let Some(s) = &mut p.shown {
                        s.media = state;
                    }
                    p.render();
                }
            });
        });
    }

    fn render(&mut self) {
        let Some(t) = &self.target else { return };
        let Some(s) = &mut self.shown else { return };
        let label = crate::presentation::island_painter::app_label(s.app_id.as_str());
        let cards: Vec<PreviewCard> = s
            .windows
            .iter()
            .zip(&s.sizes)
            .map(|(w, source)| PreviewCard {
                title: &w.title,
                subtitle: &label,
                source: *source,
            })
            .collect();
        let scene = PreviewScene {
            cards: &cards,
            icon: t.icon.as_deref(),
            media: s.media,
            hover: self.pointer,
            scale: t.scale,
            light: t.light,
        };
        s.layout = self.painter.paint_into(&scene, &mut self.frame);
        let (w, h) = (s.layout.w, s.layout.h);
        let (x, y) = place(
            t.anchor_x,
            t.anchor_top,
            (w, h),
            (PM.gap_above_dock * t.scale).round() as i32,
            (t.work.x, t.work.y, t.work.width, t.work.height),
        );
        let Some(frame) = BgraFrame::new(w, h, std::mem::take(&mut self.frame)) else {
            return;
        };
        let bounds = PhysicalRect {
            x,
            y,
            width: w,
            height: h,
        };
        if let Err(e) = self.window.present(&frame, bounds, s.alpha) {
            warn!(error = %e, "preview not presented");
        }
        self.window.place(&thumb_rects(s), s.alpha);
        self.frame = frame.into_pixels();
    }

    fn hit(&self, x: i32, y: i32) -> Option<PreviewHit> {
        self.shown.as_ref().and_then(|s| hit_test(&s.layout, x, y))
    }

    fn on_input(&mut self, input: SurfaceInput) {
        if self.shown.is_none() || self.fading_out {
            return;
        }
        match input {
            SurfaceInput::Move { x, y } => {
                let a = self.hover.popup(true);
                self.apply(a);
                let hit = self.hit(x, y);
                if hit != self.pointer {
                    self.pointer = hit;
                    self.render();
                }
            }
            SurfaceInput::Leave => {
                let a = self.hover.popup(false);
                self.apply(a);
                if self.pointer.take().is_some() {
                    self.render();
                }
            }
            SurfaceInput::Press {
                button: PointerButton::Left,
                x,
                y,
            } => self.pressed = self.hit(x, y),
            SurfaceInput::Release {
                button: PointerButton::Left,
                x,
                y,
            } => {
                let hit = self.hit(x, y);
                if let Some(hit) = hit.filter(|h| Some(*h) == self.pressed.take()) {
                    self.click(hit);
                }
            }
            _ => {}
        }
    }

    fn window_at(&self, i: usize) -> Option<crate::core::WindowId> {
        self.shown.as_ref()?.windows.get(i).map(|w| w.id)
    }

    fn click(&mut self, hit: PreviewHit) {
        match hit {
            PreviewHit::Card(i) => {
                if let Some(id) = self.window_at(i)
                    && let Err(e) = WindowsPlatform.focus(id)
                {
                    debug!(error = %e, "focus refused");
                }
                let a = self.hover.close();
                self.apply(a);
            }
            PreviewHit::Close(i) => {
                let Some(id) = self.window_at(i) else { return };
                if let Err(e) = WindowsPlatform.request_close(id) {
                    debug!(error = %e, "close request failed");
                }
                // The app may still prompt; the card goes now, the Dock catches up by events.
                if let Some(t) = &mut self.target {
                    t.windows.retain(|w| w.id != id);
                }
                if self.target.as_ref().is_some_and(|t| t.windows.is_empty()) {
                    let a = self.hover.close();
                    self.apply(a);
                } else {
                    self.show(false);
                }
            }
            PreviewHit::Media(b) => {
                background("preview-media-command", move || {
                    let r = match b {
                        MediaButton::Previous => media::previous(),
                        MediaButton::PlayPause => media::play_pause(),
                        MediaButton::Next => media::next(),
                    };
                    if let Err(e) = r {
                        warn!(error = %e, button = ?b, "media command failed");
                    }
                    post(|p| p.refresh_media());
                });
            }
        }
    }
}

/// DWM destination rectangles: the thumb box of each live card (already the fitted source).
fn thumb_rects(s: &Shown) -> Vec<Option<PhysicalRect>> {
    s.sizes
        .iter()
        .zip(&s.layout.cards)
        .map(|(size, card)| {
            size.map(|_| {
                let r = card.thumb;
                PhysicalRect {
                    x: r.x as i32,
                    y: r.y as i32,
                    width: r.w as u32,
                    height: r.h as u32,
                }
            })
        })
        .collect()
}
