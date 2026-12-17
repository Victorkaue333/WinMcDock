//! Keyboard focus mode, the UI Automation tree and high contrast of the Dock (ADR-022).
//!
//! The global hotkey enters focus mode: the Dock takes the foreground and, only while the mode
//! lasts, the navigation keys are registered as hotkeys of the Dock window, so every key comes
//! back as `WM_HOTKEY` (no hook, no `WM_KEYDOWN`). Esc gives the foreground back; activation,
//! the menu, a mouse press, another foreground window or 30 s without keys just leave.

mod contrast;

pub(super) use contrast::a11y_tokens;

use super::{App, post};
use crate::application::view;
use crate::config::DockHotkey;
use crate::core::a11y::{self, FocusMove, ScreenRect};
use crate::core::{DockItem, PlatformEvent};
use crate::platform::windows::tray_panel_window::restore_foreground;
use crate::platform::windows::uia::{self, A11yAction, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN};
use crate::platform::{PhysicalRect, SurfaceInput};
use crate::presentation::dock_painter::{Tooltip, item_rects};
use slint::{Timer, TimerMode};
use std::time::{Duration, Instant};
use tracing::{debug, info, warn};

/// Global "focus the Dock" hotkey id; navigation ids follow.
const HK_ENTER: i32 = 0x5741;
const IDLE_EXIT: Duration = Duration::from_secs(30);
/// A hidden Dock slides in for about this long after entering (auto-hide): the menu waits.
const REVEAL_SETTLE: Duration = Duration::from_millis(300);

const VK_RETURN: u32 = 0x0D;
const VK_ESCAPE: u32 = 0x1B;
const VK_SPACE: u32 = 0x20;
const VK_END: u32 = 0x23;
const VK_HOME: u32 = 0x24;
const VK_LEFT: u32 = 0x25;
const VK_RIGHT: u32 = 0x27;
const VK_APPS: u32 = 0x5D;
const VK_F3: u32 = 0x72;
const VK_F10: u32 = 0x79;
const VK_D: u32 = 0x44;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NavKey {
    Left,
    Right,
    Home,
    End,
    Activate,
    Menu,
    Leave,
}

/// (id, modifiers, vk, meaning) of the keys owned by the Dock during focus mode.
const NAV_KEYS: [(i32, u32, u32, NavKey); 9] = [
    (HK_ENTER + 1, 0, VK_LEFT, NavKey::Left),
    (HK_ENTER + 2, 0, VK_RIGHT, NavKey::Right),
    (HK_ENTER + 3, 0, VK_HOME, NavKey::Home),
    (HK_ENTER + 4, 0, VK_END, NavKey::End),
    (HK_ENTER + 5, 0, VK_RETURN, NavKey::Activate),
    (HK_ENTER + 6, 0, VK_SPACE, NavKey::Activate),
    (HK_ENTER + 7, MOD_SHIFT, VK_F10, NavKey::Menu),
    (HK_ENTER + 8, 0, VK_APPS, NavKey::Menu),
    (HK_ENTER + 9, 0, VK_ESCAPE, NavKey::Leave),
];

fn hotkey_combo(h: DockHotkey) -> Option<(u32, u32)> {
    match h {
        DockHotkey::Off => None,
        DockHotkey::WinShiftD => Some((MOD_WIN | MOD_SHIFT, VK_D)),
        DockHotkey::CtrlAltD => Some((MOD_CONTROL | MOD_ALT, VK_D)),
        DockHotkey::CtrlF3 => Some((MOD_CONTROL, VK_F3)),
    }
}

/// What the published tree was built from: republish only when one of these changes.
#[derive(PartialEq)]
struct Published {
    items: Vec<DockItem>,
    bounds: PhysicalRect,
    clock: String,
    audio: Option<crate::core::AudioState>,
    foreground: Option<crate::core::AppId>,
    focus: Option<u32>,
}

#[derive(Default)]
pub(super) struct Keyboard {
    active: bool,
    /// Focused item, by stable key (survives list changes).
    focus: Option<u32>,
    /// Foreground window before the mode (raw); gets it back on Esc.
    previous: isize,
    /// Global hotkey currently registered.
    registered: Option<DockHotkey>,
    idle: Timer,
    entered: Option<Instant>,
    published: Option<Published>,
    high_contrast: bool,
}

impl App {
    /// Exposes the Dock to UI Automation and registers the configured hotkey.
    pub(super) fn keyboard_after_start(&mut self) {
        uia::attach(self.window.hwnd(), |action| {
            post(move |a| a.on_a11y(action));
        });
        self.keyboard.high_contrast = uia::high_contrast_colors().is_some();
        self.sync_dock_hotkey();
        self.publish_a11y();
    }

    /// (Re)registers the global hotkey after a config change.
    pub(super) fn sync_dock_hotkey(&mut self) {
        let want = self.config.accessibility.dock_hotkey;
        if self.keyboard.registered == Some(want) {
            return;
        }
        if self.keyboard.registered.take().is_some() {
            uia::unregister_hotkey(HK_ENTER);
        }
        if want == DockHotkey::Off && self.keyboard.active {
            self.keyboard_leave(false);
        }
        let Some((mods, vk)) = hotkey_combo(want) else {
            return;
        };
        match uia::register_hotkey(HK_ENTER, mods, vk) {
            Ok(()) => {
                info!(hotkey = ?want, "Dock focus hotkey registered");
                self.keyboard.registered = Some(want);
            }
            Err(e) => warn!(error = %e, hotkey = ?want, "Dock focus hotkey taken by another app"),
        }
    }

    fn on_a11y(&mut self, action: A11yAction) {
        debug!(?action, "a11y action");
        match action {
            A11yAction::Hotkey(HK_ENTER) if self.keyboard.active => self.keyboard_leave(true),
            A11yAction::Hotkey(HK_ENTER) => self.keyboard_enter(),
            A11yAction::Hotkey(id) => {
                if let Some(&(_, _, _, key)) = NAV_KEYS.iter().find(|k| k.0 == id)
                    && self.keyboard.active
                {
                    self.keyboard_key(key);
                }
            }
            A11yAction::Invoke(key) => {
                if let Some(i) = a11y::index_of_key(&self.scene.items, key) {
                    if self.keyboard.active {
                        self.keyboard_leave(false);
                    }
                    self.activate(i);
                }
            }
            A11yAction::Focus(key) => {
                if a11y::index_of_key(&self.scene.items, key).is_some() {
                    self.keyboard.focus = Some(key);
                    self.show_keyboard_focus();
                }
            }
        }
    }

    fn keyboard_enter(&mut self) {
        // Nothing on screen (Dock turned off, or a full-screen app owns its monitor): keys
        // must not be taken from the user's app.
        let main = self.monitor.map(|m| m.id);
        let full_screen = main.is_some_and(|id| self.multi.full_screen.iter().any(|e| e.0 == id));
        if !self.config.behavior.show_dock || full_screen {
            debug!("Dock focus hotkey ignored: Dock not shown");
            return;
        }
        let (previous, taken) = uia::take_foreground();
        for (id, mods, vk, _) in NAV_KEYS {
            if let Err(e) = uia::register_hotkey(id, mods, vk) {
                warn!(error = %e, vk, "focus-mode key unavailable");
            }
        }
        let items = &self.scene.items;
        let start = self
            .scene
            .foreground
            .as_ref()
            .and_then(|f| {
                items
                    .iter()
                    .position(|it| matches!(it, DockItem::App(a) if &a.app_id == f))
            })
            .or_else(|| a11y::move_focus(items, None, FocusMove::First));
        self.keyboard.active = true;
        self.keyboard.previous = previous;
        self.keyboard.entered = Some(Instant::now());
        self.keyboard.focus = start.and_then(|i| items.get(i)).map(a11y::item_key);
        info!(foreground_taken = taken, "Dock keyboard focus mode");
        self.set_autohide_keyboard_hold(true);
        self.show_keyboard_focus();
    }

    /// Leaves focus mode; `restore` gives the foreground back to the window that had it.
    fn keyboard_leave(&mut self, restore: bool) {
        if !self.keyboard.active {
            return;
        }
        self.keyboard.active = false;
        self.keyboard.idle.stop();
        for (id, ..) in NAV_KEYS {
            uia::unregister_hotkey(id);
        }
        if restore && uia::dock_is_foreground() {
            restore_foreground(self.keyboard.previous);
        }
        self.keyboard.focus = None;
        self.scene.keyboard_focus = None;
        self.scene.tooltip = None;
        self.set_autohide_keyboard_hold(false);
        debug!(restore, "Dock keyboard focus mode left");
        self.publish_a11y();
        self.kick();
    }

    fn keyboard_key(&mut self, key: NavKey) {
        let current = self.focused_index();
        let mv = |m| a11y::move_focus(&self.scene.items, current, m);
        let next = match key {
            NavKey::Left => mv(FocusMove::Previous),
            NavKey::Right => mv(FocusMove::Next),
            NavKey::Home => mv(FocusMove::First),
            NavKey::End => mv(FocusMove::Last),
            NavKey::Activate => {
                self.keyboard_leave(false);
                if let Some(i) = current {
                    self.activate(i);
                }
                return;
            }
            NavKey::Menu => {
                let wait = self.keyboard.entered.map_or(Duration::ZERO, |t| {
                    REVEAL_SETTLE.saturating_sub(t.elapsed())
                });
                self.keyboard_leave(false);
                if let Some(i) = current {
                    // Anchored on the settled bounds, not on a half-slid Dock.
                    Timer::single_shot(wait, move || super::with_app(move |a| a.menu_at_item(i)));
                }
                return;
            }
            NavKey::Leave => {
                self.keyboard_leave(true);
                return;
            }
        };
        self.keyboard.focus = next
            .and_then(|i| self.scene.items.get(i))
            .map(a11y::item_key);
        self.show_keyboard_focus();
    }

    fn menu_at_item(&mut self, i: usize) {
        if let Some([l, t, r, _]) = item_rects(&self.scene).get(i) {
            let x = ((l + r) / 2.0).round() as i32;
            self.show_menu(Some(i), x, t.round() as i32);
        }
    }

    fn focused_index(&self) -> Option<usize> {
        self.keyboard
            .focus
            .and_then(|k| a11y::index_of_key(&self.scene.items, k))
    }

    /// Draws the ring and the item's tooltip (keyboard mode only), restarts the idle exit.
    fn show_keyboard_focus(&mut self) {
        if self.keyboard.active {
            let i = self.focused_index();
            self.scene.keyboard_focus = i;
            self.scene.tooltip = i.and_then(|i| {
                let text = view::tooltip_text(self.scene.items.get(i)?, self.state.audio())?;
                Some(Tooltip { text, anchor: i })
            });
            self.keyboard
                .idle
                .start(TimerMode::SingleShot, IDLE_EXIT, || {
                    super::with_app(|a| a.keyboard_leave(false))
                });
        }
        self.publish_a11y();
        self.kick();
    }

    /// Mouse use ends keyboard mode (the ring never shows for the mouse).
    pub(super) fn keyboard_on_input(&mut self, input: &SurfaceInput) {
        if self.keyboard.active && matches!(input, SurfaceInput::Press { .. }) {
            self.keyboard_leave(false);
        }
    }

    pub(super) fn keyboard_on_platform(&mut self, event: &PlatformEvent) {
        match event {
            PlatformEvent::ForegroundChanged(_)
                if self.keyboard.active && !uia::dock_is_foreground() =>
            {
                self.keyboard_leave(false);
            }
            PlatformEvent::SettingsChanged => {
                let hc = uia::high_contrast_colors().is_some();
                if hc != self.keyboard.high_contrast {
                    self.keyboard.high_contrast = hc;
                    info!(high_contrast = hc, "high contrast changed");
                    self.apply_visuals(false);
                }
            }
            _ => {}
        }
    }

    /// Republishes the UIA snapshot when what it shows changed. Cheap when nothing did.
    pub(super) fn publish_a11y(&mut self) {
        if self.frame_w == 0 && self.bounds == PhysicalRect::default() {
            return; // nothing on screen yet
        }
        if self.keyboard.active && self.keyboard.focus.is_some() && self.focused_index().is_none() {
            // The focused item went away: land on the nearest valid one.
            self.keyboard.focus = a11y::move_focus(&self.scene.items, None, FocusMove::First)
                .and_then(|i| self.scene.items.get(i))
                .map(a11y::item_key);
        }
        // The list may change under focus mode: ring and tooltip follow the item, not the slot.
        if self.keyboard.active && self.scene.keyboard_focus != self.focused_index() {
            let i = self.focused_index();
            self.scene.keyboard_focus = i;
            self.scene.tooltip = i.and_then(|i| {
                let text = view::tooltip_text(self.scene.items.get(i)?, self.state.audio())?;
                Some(Tooltip { text, anchor: i })
            });
            self.kick();
        }
        let audio = self.state.audio();
        let clock = format!("{}, {}", self.scene.clock.time, self.scene.clock.date)
            .trim_matches([',', ' '])
            .to_owned();
        let now = Published {
            items: self.scene.items.clone(),
            bounds: self.bounds,
            audio,
            clock,
            foreground: self.scene.foreground.clone(),
            focus: self.keyboard.focus.filter(|_| self.keyboard.active),
        };
        if self.keyboard.published.as_ref() == Some(&now) {
            return;
        }
        let b = self.bounds;
        let rects: Vec<ScreenRect> = item_rects(&self.scene)
            .into_iter()
            .map(|[l, t, r, bt]| ScreenRect {
                x: b.x + l.round() as i32,
                y: b.y + t.round() as i32,
                width: (r - l).round() as i32,
                height: (bt - t).round() as i32,
            })
            .collect();
        let nodes = a11y::build_tree(
            &now.items,
            |it| view::tooltip_text(it, audio),
            &now.clock,
            now.foreground.as_ref(),
            &rects,
        );
        uia::publish(nodes, now.focus);
        self.keyboard.published = Some(now);
    }

    /// Unregisters every hotkey and disconnects UIA before the window goes away.
    pub(super) fn keyboard_quit(&mut self) {
        self.keyboard_leave(false);
        if self.keyboard.registered.take().is_some() {
            uia::unregister_hotkey(HK_ENTER);
        }
        uia::detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkeys_map_to_distinct_combos_and_off_is_none() {
        assert_eq!(hotkey_combo(DockHotkey::Off), None);
        let all = [
            DockHotkey::WinShiftD,
            DockHotkey::CtrlAltD,
            DockHotkey::CtrlF3,
        ];
        let combos: Vec<_> = all.iter().filter_map(|h| hotkey_combo(*h)).collect();
        assert_eq!(combos.len(), 3);
        assert!(combos.windows(2).all(|w| w[0] != w[1]));
        assert_eq!(
            hotkey_combo(DockHotkey::default()),
            Some((MOD_WIN | MOD_SHIFT, VK_D))
        );
    }

    #[test]
    fn nav_key_ids_are_unique_and_never_the_global_one() {
        let mut ids: Vec<i32> = NAV_KEYS.iter().map(|k| k.0).collect();
        ids.push(HK_ENTER);
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n);
    }
}
