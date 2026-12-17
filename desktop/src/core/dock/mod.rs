//! Dock state and its reducer. Pure: no I/O, no OS, no UI.

use super::app::{AppId, PinnedApp, WindowId, WindowInfo};
use super::capabilities::{Capabilities, CapabilityLevel};
use super::command::PlatformEvent;

/// System controls the dock can host, in display order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SystemControlKind {
    Volume,
    Microphone,
    Network,
    Language,
    Battery,
    TrayOverflow,
}

impl SystemControlKind {
    /// Display order inside the control chip: hidden-icons chevron, then network, volume,
    /// microphone, language, battery (maintainer's order, 17/dez/2026).
    pub const ALL: [Self; 6] = [
        Self::TrayOverflow,
        Self::Network,
        Self::Volume,
        Self::Microphone,
        Self::Language,
        Self::Battery,
    ];

    /// Platform capability that gates this control (RF-022).
    pub fn capability(self, caps: &Capabilities) -> CapabilityLevel {
        match self {
            Self::Volume => caps.volume,
            Self::Microphone => caps.microphone,
            Self::Network => caps.network_status,
            Self::Language => caps.keyboard_language,
            Self::Battery => caps.battery,
            Self::TrayOverflow => caps.third_party_tray,
        }
    }
}

/// An application slot, pinned and/or running.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppItem {
    pub app_id: AppId,
    pub display_name: String,
    pub pinned: bool,
    /// True only when the platform reported at least one window; never simulated.
    pub running: bool,
    pub windows: Vec<WindowId>,
    /// Needs the user's attention. No platform source feeds it yet, so it stays false.
    pub attention: bool,
}

/// One slot of the dock, in display order (RF-002).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DockItem {
    Start,
    Search,
    /// Win+Tab, after Search.
    TaskView,
    App(AppItem),
    /// Lixeira: last slot of the app area, before the divider (macOS Trash position).
    RecycleBin {
        full: bool,
    },
    /// Gear after the Lixeira: opens the Control Center.
    Settings,
    Divider,
    SystemControl(SystemControlKind),
    Clock,
    /// Show/hide the desktop, after the clock behind its own divider (RF-025).
    ShowDesktop,
    /// Minimized window in the section before the Lixeira (`windows.minimized_section`).
    /// `name` is the app's display name, never the window title (this type derives Debug).
    Minimized {
        window: WindowId,
        app_id: AppId,
        name: String,
    },
}

/// Last known master volume.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioState {
    /// 0.0..=1.0
    pub level: f32,
    pub muted: bool,
}

/// Single source of truth for what the dock shows.
///
/// Only facts are stored (pins in user order, windows in first-seen order); the item
/// list is derived by [`DockState::items`], so ordering rules hold by construction.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DockState {
    pinned: Vec<PinnedApp>,
    windows: Vec<WindowInfo>,
    system_controls: Vec<SystemControlKind>,
    audio: Option<AudioState>,
    show_desktop_available: bool,
    show_desktop_enabled: bool,
    /// `None` until the platform reports the Recycle Bin (then the item appears).
    recycle_bin: Option<bool>,
    /// User preference per system item: Start, Search, Task View, Lixeira.
    system_items: [bool; 5],
    /// Janelas page: running unpinned apps left off the Dock.
    hide_unpinned: bool,
    /// Janelas page: divider before the first running unpinned app.
    unpinned_divider: bool,
    /// Janelas page: gear item after the Lixeira.
    settings_button: bool,
    /// Janelas page: minimized windows get their own items before the Lixeira.
    minimized_section: bool,
}

impl DockState {
    /// Builds the initial state; duplicate pins keep their first position and
    /// system controls are limited to what the platform can provide.
    pub fn new(pinned: Vec<PinnedApp>, caps: &Capabilities) -> Self {
        let mut state = Self {
            system_controls: SystemControlKind::ALL
                .into_iter()
                .filter(|k| k.capability(caps).is_available())
                .collect(),
            show_desktop_available: caps.show_desktop.is_available(),
            show_desktop_enabled: true,
            system_items: [true; 5],
            settings_button: true,
            ..Self::default()
        };
        for app in pinned {
            state.pin(app);
        }
        state
    }

    /// User preference for the Show Desktop button; shown only if the platform supports it.
    /// Returns true if the visible item list changed.
    pub fn set_show_desktop(&mut self, enabled: bool) -> bool {
        let before = self.shows_desktop_button();
        self.show_desktop_enabled = enabled;
        before != self.shows_desktop_button()
    }

    /// Visibility of Start, Search, Task View, Lixeira and the hidden-icons chevron. Returns
    /// true if anything changed.
    pub fn set_system_items(
        &mut self,
        start: bool,
        search: bool,
        task_view: bool,
        trash: bool,
        tray_overflow: bool,
    ) -> bool {
        let next = [start, search, task_view, trash, tray_overflow];
        std::mem::replace(&mut self.system_items, next) != next
    }

    /// Minimized-windows section (`windows.minimized_section`). Returns true if it changed.
    pub fn set_minimized_section(&mut self, on: bool) -> bool {
        std::mem::replace(&mut self.minimized_section, on) != on
    }

    /// Gear item that opens the Control Center. Returns true if it changed.
    pub fn set_settings_button(&mut self, on: bool) -> bool {
        std::mem::replace(&mut self.settings_button, on) != on
    }

    /// Running unpinned apps on the Dock, and the divider before them. Returns true if
    /// either preference changed.
    pub fn set_unpinned(&mut self, show: bool, divider: bool) -> bool {
        let next = (!show, divider);
        let changed = (self.hide_unpinned, self.unpinned_divider) != next;
        (self.hide_unpinned, self.unpinned_divider) = next;
        changed
    }

    pub fn recycle_bin_full(&self) -> Option<bool> {
        self.recycle_bin
    }

    pub fn shows_desktop_button(&self) -> bool {
        self.show_desktop_available && self.show_desktop_enabled
    }

    pub fn pinned(&self) -> &[PinnedApp] {
        &self.pinned
    }

    pub fn windows(&self) -> &[WindowInfo] {
        &self.windows
    }

    pub fn audio(&self) -> Option<AudioState> {
        self.audio
    }

    pub fn is_pinned(&self, app_id: &AppId) -> bool {
        self.pinned.iter().any(|p| &p.app_id == app_id)
    }

    /// Windows grouped under the dock item `app_id` (a pin's id, or a window's own id when
    /// no pin owns it).
    pub fn windows_of<'a>(&'a self, app_id: &'a AppId) -> impl Iterator<Item = &'a WindowInfo> {
        self.windows
            .iter()
            .filter(move |w| self.owner_of(w) == app_id)
    }

    /// Dock item a window belongs to, like the taskbar: the first pin with the same identity
    /// (AppUserModelID / AppId); else the first pin whose executable matches, but only for
    /// one window group (the first such group seen), so a second browser profile with its
    /// own AppUserModelID stays a separate item; else the window's own id.
    pub fn owner_of<'a>(&'a self, window: &'a WindowInfo) -> &'a AppId {
        if let Some(p) = self.pinned.iter().find(|p| p.owns_by_identity(window)) {
            return &p.app_id;
        }
        for p in self.pinned.iter().filter(|p| p.owns_by_exe(window)) {
            // A window without its own AppUserModelID joins its exe's pin, as on the taskbar.
            if !window.has_own_aumid() {
                return &p.app_id;
            }
            // One AppUserModelID group per pin: the pin's own (if any window carries it),
            // else the first group seen. Other browser profiles stay separate items.
            let free = |w: &&WindowInfo| {
                !self
                    .pinned
                    .iter()
                    .any(|q| !std::ptr::eq(q, p) && q.owns_by_identity(w))
            };
            if self
                .windows
                .iter()
                .filter(free)
                .any(|w| p.owns_by_identity(w))
            {
                continue;
            }
            let group = self
                .windows
                .iter()
                .filter(free)
                .find(|w| w.has_own_aumid() && p.owns_by_exe(w))
                .map(|w| &w.app_id);
            if group.is_none_or(|g| *g == window.app_id) {
                return &p.app_id;
            }
        }
        &window.app_id
    }

    /// Dock item of the foreground window, if the platform reported one.
    pub fn foreground_app(&self) -> Option<&AppId> {
        self.windows
            .iter()
            .find(|w| w.is_foreground)
            .map(|w| self.owner_of(w))
    }

    /// Appends to the end of the pinned list. Returns false if already pinned.
    pub fn pin(&mut self, app: PinnedApp) -> bool {
        if self.is_pinned(&app.app_id) {
            return false;
        }
        self.pinned.push(app);
        true
    }

    /// Inserts at `index` of the pinned list (past the end = last). An app already pinned is
    /// moved there instead. Returns false if nothing changed.
    pub fn pin_at(&mut self, app: PinnedApp, index: usize) -> bool {
        if let Some(from) = self.pinned.iter().position(|p| p.app_id == app.app_id) {
            return self.reorder(from, index);
        }
        let index = index.min(self.pinned.len());
        self.pinned.insert(index, app);
        true
    }

    /// Replaces the whole pinned list (Control Center edits); duplicates keep their first
    /// position. Returns false if nothing changed.
    pub fn set_pinned(&mut self, pins: Vec<PinnedApp>) -> bool {
        let mut next: Vec<PinnedApp> = Vec::with_capacity(pins.len());
        for p in pins {
            if !next.iter().any(|n| n.app_id == p.app_id) {
                next.push(p);
            }
        }
        if next == self.pinned {
            return false;
        }
        self.pinned = next;
        true
    }

    /// Index in the pinned list of a pinned app.
    pub fn pinned_index(&self, app_id: &AppId) -> Option<usize> {
        self.pinned.iter().position(|p| &p.app_id == app_id)
    }

    /// Returns false if the app was not pinned. A running app stays visible as unpinned.
    pub fn unpin(&mut self, app_id: &AppId) -> bool {
        let before = self.pinned.len();
        self.pinned.retain(|p| &p.app_id != app_id);
        self.pinned.len() != before
    }

    /// Moves a pinned app. `from` out of range is a no-op; `to` past the end means "last".
    pub fn reorder(&mut self, from: usize, to: usize) -> bool {
        let len = self.pinned.len();
        if from >= len {
            return false;
        }
        let to = to.min(len - 1);
        if from == to {
            return false;
        }
        let app = self.pinned.remove(from);
        self.pinned.insert(to, app);
        true
    }

    /// Reduces a platform event into the state. Returns true if anything visible changed.
    /// Events that do not touch dock content (monitors, DPI, power, ...) return false;
    /// the application layer reacts to those.
    pub fn apply(&mut self, event: &PlatformEvent) -> bool {
        match event {
            PlatformEvent::WindowCreated(info) => self.upsert_window(info, true),
            // Unknown windows are ignored: a late change must not resurrect a destroyed
            // window. The next snapshot reconciles anything missed.
            PlatformEvent::WindowChanged(info) => self.upsert_window(info, false),
            PlatformEvent::WindowDestroyed(id) => {
                let before = self.windows.len();
                self.windows.retain(|w| w.id != *id);
                self.windows.len() != before
            }
            PlatformEvent::ForegroundChanged(id) => self.set_foreground(*id),
            PlatformEvent::RunningSnapshot(apps) => {
                let fresh: Vec<&WindowInfo> = apps.iter().flat_map(|a| &a.windows).collect();
                let mut next: Vec<WindowInfo> = self
                    .windows
                    .iter()
                    .filter_map(|old| fresh.iter().find(|w| w.id == old.id).map(|w| (*w).clone()))
                    .collect();
                for w in fresh {
                    if !next.iter().any(|n| n.id == w.id) {
                        next.push(w.clone());
                    }
                }
                let changed = next != self.windows;
                self.windows = next;
                changed
            }
            PlatformEvent::VolumeChanged { level, muted } => {
                let next = Some(AudioState {
                    level: if level.is_finite() {
                        level.clamp(0.0, 1.0)
                    } else {
                        0.0
                    },
                    muted: *muted,
                });
                let changed = next != self.audio;
                self.audio = next;
                changed
            }
            PlatformEvent::RecycleBinChanged { full } => {
                self.recycle_bin.replace(*full) != Some(*full)
            }
            PlatformEvent::MonitorsChanged
            | PlatformEvent::DpiChanged { .. }
            | PlatformEvent::SettingsChanged
            | PlatformEvent::ExplorerRestarted
            | PlatformEvent::PowerResumed
            | PlatformEvent::ClockTick => false,
        }
    }

    /// Display order: Start, Search, Task View, pinned (user order), running unpinned
    /// (first-seen order), Lixeira, settings gear, divider, available system controls, clock.
    pub fn items(&self) -> Vec<DockItem> {
        let [start, search, task_view, trash, tray_overflow] = self.system_items;
        let mut items = Vec::new();
        for (on, item) in [
            (start, DockItem::Start),
            (search, DockItem::Search),
            (task_view, DockItem::TaskView),
        ] {
            if on {
                items.push(item);
            }
        }
        for p in &self.pinned {
            items.push(DockItem::App(self.app_item(
                &p.app_id,
                &p.display_name,
                true,
            )));
        }
        let mut seen: Vec<&AppId> = Vec::new();
        for w in &self.windows {
            let owner = self.owner_of(w);
            if !self.hide_unpinned && !self.is_pinned(owner) && !seen.contains(&owner) {
                if seen.is_empty() && self.unpinned_divider && !self.pinned.is_empty() {
                    items.push(DockItem::Divider);
                }
                seen.push(owner);
                let item = self.app_item(&w.app_id, w.app_id.fallback_name(), false);
                items.push(DockItem::App(item));
            }
        }
        if self.minimized_section {
            let minimized: Vec<DockItem> = self
                .windows
                .iter()
                .filter(|w| w.is_minimized)
                .map(|w| {
                    let owner = self.owner_of(w);
                    let name = match self.pinned.iter().find(|p| &p.app_id == owner) {
                        Some(p) => p.display_name.clone(),
                        None => owner.fallback_name().to_owned(),
                    };
                    DockItem::Minimized {
                        window: w.id,
                        app_id: owner.clone(),
                        name,
                    }
                })
                .collect();
            if !minimized.is_empty() {
                items.push(DockItem::Divider);
                items.extend(minimized);
            }
        }
        if let (true, Some(full)) = (trash, self.recycle_bin) {
            items.push(DockItem::RecycleBin { full });
        }
        if self.settings_button {
            items.push(DockItem::Settings);
        }
        items.push(DockItem::Divider);
        for k in &self.system_controls {
            match k {
                // The hidden-icons chevron leads the controls, set off by a thin divider.
                SystemControlKind::TrayOverflow if tray_overflow => {
                    items.extend([DockItem::SystemControl(*k), DockItem::Divider]);
                }
                SystemControlKind::TrayOverflow => {}
                _ => items.push(DockItem::SystemControl(*k)),
            }
        }
        items.push(DockItem::Clock);
        if self.shows_desktop_button() {
            items.extend([DockItem::Divider, DockItem::ShowDesktop]);
        }
        items
    }

    fn app_item(&self, app_id: &AppId, display_name: &str, pinned: bool) -> AppItem {
        let windows: Vec<WindowId> = self.windows_of(app_id).map(|w| w.id).collect();
        AppItem {
            app_id: app_id.clone(),
            display_name: display_name.to_owned(),
            pinned,
            running: !windows.is_empty(),
            windows,
            attention: false,
        }
    }

    fn upsert_window(&mut self, info: &WindowInfo, insert_if_missing: bool) -> bool {
        let changed = match self.windows.iter_mut().find(|w| w.id == info.id) {
            Some(existing) if *existing == *info => return false,
            Some(existing) => {
                *existing = info.clone();
                true
            }
            None if insert_if_missing => {
                self.windows.push(info.clone());
                true
            }
            None => return false,
        };
        if info.is_foreground {
            self.set_foreground(Some(info.id));
        }
        changed
    }

    fn set_foreground(&mut self, id: Option<WindowId>) -> bool {
        let mut changed = false;
        for w in &mut self.windows {
            let fg = Some(w.id) == id;
            if w.is_foreground != fg {
                w.is_foreground = fg;
                changed = true;
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::app::{LaunchTarget, RunningApp};

    fn app(name: &str) -> AppId {
        AppId::from_executable_path(&format!("c:\\apps\\{name}.exe"))
    }

    fn pinned(name: &str) -> PinnedApp {
        PinnedApp {
            app_id: app(name),
            display_name: name.to_uppercase(),
            target: LaunchTarget::Executable {
                path: format!("c:\\apps\\{name}.exe").into(),
                args: vec![],
            },
        }
    }

    fn window(id: u64, name: &str) -> WindowInfo {
        WindowInfo {
            id: WindowId(id),
            app_id: app(name),
            title: String::new(),
            is_minimized: false,
            is_foreground: false,
            exe: None,
        }
    }

    fn state(pins: &[&str]) -> DockState {
        let mut caps = Capabilities::none("test");
        caps.volume = CapabilityLevel::Supported;
        caps.battery = CapabilityLevel::Degraded("test");
        DockState::new(pins.iter().map(|n| pinned(n)).collect(), &caps)
    }

    fn app_names(s: &DockState) -> Vec<(String, bool, bool)> {
        s.items()
            .into_iter()
            .filter_map(|i| match i {
                DockItem::App(a) => {
                    Some((a.app_id.fallback_name().to_owned(), a.pinned, a.running))
                }
                _ => None,
            })
            .collect()
    }

    fn names(v: &[(&str, bool, bool)]) -> Vec<(String, bool, bool)> {
        v.iter()
            .map(|(n, p, r)| ((*n).to_owned(), *p, *r))
            .collect()
    }

    #[test]
    fn items_follow_rf002_order() {
        let mut s = state(&["a", "b"]);
        s.apply(&PlatformEvent::WindowCreated(window(1, "x")));
        s.apply(&PlatformEvent::WindowCreated(window(2, "b")));
        let items = s.items();
        assert_eq!(items[0], DockItem::Start);
        assert_eq!(items[1], DockItem::Search);
        assert_eq!(items[2], DockItem::TaskView);
        assert_eq!(
            app_names(&s),
            names(&[("a", true, false), ("b", true, true), ("x", false, true)])
        );
        let tail = &items[6..];
        assert_eq!(
            tail,
            &[
                DockItem::Settings,
                DockItem::Divider,
                DockItem::SystemControl(SystemControlKind::Volume),
                DockItem::SystemControl(SystemControlKind::Battery),
                DockItem::Clock,
            ]
        );
    }

    #[test]
    fn unpinned_apps_and_their_divider_follow_preferences() {
        let dividers = |s: &DockState| {
            s.items()
                .iter()
                .filter(|i| **i == DockItem::Divider)
                .count()
        };
        let mut s = state(&["a"]);
        s.set_system_items(false, false, false, false, true);
        s.apply(&PlatformEvent::WindowCreated(window(1, "a")));
        assert!(s.set_unpinned(true, true));
        assert!(!s.set_unpinned(true, true));
        // No unpinned app running: no extra divider.
        assert_eq!(dividers(&s), 1);
        s.apply(&PlatformEvent::WindowCreated(window(2, "x")));
        s.apply(&PlatformEvent::WindowCreated(window(3, "y")));
        let items = s.items();
        assert!(matches!(&items[0], DockItem::App(a) if a.pinned));
        assert_eq!(items[1], DockItem::Divider);
        assert!(matches!(&items[2], DockItem::App(a) if !a.pinned));
        assert!(matches!(&items[3], DockItem::App(a) if !a.pinned));
        // The gear ("Configurações da Dock") sits between the apps and the divider.
        assert_eq!(items[4], DockItem::Settings);
        assert_eq!(items[5], DockItem::Divider);
        assert!(s.set_unpinned(true, false));
        assert_eq!(
            app_names(&s),
            names(&[("a", true, true), ("x", false, true), ("y", false, true)])
        );
        assert!(matches!(&s.items()[1], DockItem::App(_)));
        assert!(s.set_unpinned(false, true));
        assert_eq!(app_names(&s), names(&[("a", true, true)]));
        assert_eq!(dividers(&s), 1);
        // Nothing before the unpinned apps: no leading divider.
        let mut s = state(&[]);
        s.set_system_items(false, false, false, false, true);
        s.set_unpinned(true, true);
        s.apply(&PlatformEvent::WindowCreated(window(1, "x")));
        assert!(matches!(&s.items()[0], DockItem::App(_)));
    }

    #[test]
    fn show_desktop_needs_capability_and_preference() {
        let mut s = state(&[]);
        assert!(!s.items().contains(&DockItem::ShowDesktop));
        assert!(!s.set_show_desktop(true));

        let mut caps = Capabilities::none("test");
        caps.show_desktop = CapabilityLevel::Supported;
        let mut s = DockState::new(Vec::new(), &caps);
        let items = s.items();
        assert_eq!(
            &items[items.len() - 3..],
            &[DockItem::Clock, DockItem::Divider, DockItem::ShowDesktop]
        );
        assert!(s.set_show_desktop(false));
        assert_eq!(s.items().last(), Some(&DockItem::Clock));
        assert!(!s.set_show_desktop(false));
    }

    #[test]
    fn duplicate_pins_are_dropped() {
        let s = state(&["a", "b", "a"]);
        assert_eq!(s.pinned().len(), 2);
        assert_eq!(s.pinned()[0].app_id, app("a"));
    }

    #[test]
    fn pin_running_app_moves_it_to_pinned_section_end() {
        let mut s = state(&["a"]);
        s.apply(&PlatformEvent::WindowCreated(window(1, "x")));
        assert!(s.pin(pinned("x")));
        assert!(!s.pin(pinned("x")));
        assert_eq!(
            app_names(&s),
            names(&[("a", true, false), ("x", true, true)])
        );
    }

    #[test]
    fn unpin_running_app_keeps_it_visible_as_running() {
        let mut s = state(&["a", "x"]);
        s.apply(&PlatformEvent::WindowCreated(window(1, "x")));
        assert!(s.unpin(&app("x")));
        assert!(!s.unpin(&app("x")));
        assert_eq!(
            app_names(&s),
            names(&[("a", true, false), ("x", false, true)])
        );
        assert!(s.unpin(&app("a")));
        assert_eq!(app_names(&s), names(&[("x", false, true)]));
    }

    #[test]
    fn reorder_respects_bounds() {
        let mut s = state(&["a", "b", "c"]);
        let order = |s: &DockState| -> Vec<String> {
            s.pinned().iter().map(|p| p.display_name.clone()).collect()
        };
        assert!(s.reorder(0, 2));
        assert_eq!(order(&s), ["B", "C", "A"]);
        assert!(s.reorder(2, 0));
        assert_eq!(order(&s), ["A", "B", "C"]);
        assert!(s.reorder(0, 99), "to past the end means last");
        assert_eq!(order(&s), ["B", "C", "A"]);
        assert!(!s.reorder(3, 0), "from out of range is a no-op");
        assert!(!s.reorder(1, 1));
        assert_eq!(order(&s), ["B", "C", "A"]);
        assert!(!DockState::default().reorder(0, 0));
    }

    #[test]
    fn same_event_twice_is_idempotent() {
        let mut s = state(&[]);
        let ev = PlatformEvent::WindowCreated(window(1, "x"));
        assert!(s.apply(&ev));
        assert!(!s.apply(&ev));
        assert_eq!(s.windows().len(), 1);
        let gone = PlatformEvent::WindowDestroyed(WindowId(1));
        assert!(s.apply(&gone));
        assert!(!s.apply(&gone));
        assert!(app_names(&s).is_empty());
    }

    #[test]
    fn out_of_order_events_do_not_create_ghosts() {
        let mut s = state(&[]);
        assert!(!s.apply(&PlatformEvent::WindowDestroyed(WindowId(7))));
        assert!(!s.apply(&PlatformEvent::WindowChanged(window(7, "x"))));
        assert!(s.windows().is_empty());
    }

    #[test]
    fn window_changed_updates_in_place() {
        let mut s = state(&[]);
        s.apply(&PlatformEvent::WindowCreated(window(1, "x")));
        s.apply(&PlatformEvent::WindowCreated(window(2, "y")));
        let mut w = window(1, "x");
        w.is_minimized = true;
        assert!(s.apply(&PlatformEvent::WindowChanged(w)));
        assert!(s.windows()[0].is_minimized);
        assert_eq!(s.windows()[0].id, WindowId(1));
    }

    #[test]
    fn foreground_is_exclusive() {
        let mut s = state(&[]);
        s.apply(&PlatformEvent::WindowCreated(window(1, "x")));
        s.apply(&PlatformEvent::WindowCreated(window(2, "y")));
        assert!(s.apply(&PlatformEvent::ForegroundChanged(Some(WindowId(2)))));
        assert!(!s.apply(&PlatformEvent::ForegroundChanged(Some(WindowId(2)))));
        let fg: Vec<bool> = s.windows().iter().map(|w| w.is_foreground).collect();
        assert_eq!(fg, [false, true]);

        let mut created = window(3, "z");
        created.is_foreground = true;
        s.apply(&PlatformEvent::WindowCreated(created));
        let fg: Vec<bool> = s.windows().iter().map(|w| w.is_foreground).collect();
        assert_eq!(fg, [false, false, true]);

        assert!(s.apply(&PlatformEvent::ForegroundChanged(None)));
        assert!(s.windows().iter().all(|w| !w.is_foreground));
    }

    #[test]
    fn snapshot_reconciles_and_keeps_order() {
        let mut s = state(&[]);
        for (id, n) in [(1, "x"), (2, "y"), (3, "z")] {
            s.apply(&PlatformEvent::WindowCreated(window(id, n)));
        }
        let snap = PlatformEvent::RunningSnapshot(vec![
            RunningApp {
                app_id: app("w"),
                windows: vec![window(4, "w")],
            },
            RunningApp {
                app_id: app("z"),
                windows: vec![window(3, "z")],
            },
            RunningApp {
                app_id: app("x"),
                windows: vec![window(1, "x")],
            },
        ]);
        assert!(s.apply(&snap));
        let ids: Vec<u64> = s.windows().iter().map(|w| w.id.0).collect();
        assert_eq!(
            ids,
            [1, 3, 4],
            "stale removed, survivors keep order, new appended"
        );
        assert!(!s.apply(&snap));
    }

    #[test]
    fn multiple_windows_group_under_one_item() {
        let mut s = state(&["x"]);
        s.apply(&PlatformEvent::WindowCreated(window(1, "x")));
        s.apply(&PlatformEvent::WindowCreated(window(2, "x")));
        let apps: Vec<AppItem> = s
            .items()
            .into_iter()
            .filter_map(|i| match i {
                DockItem::App(a) => Some(a),
                _ => None,
            })
            .collect();
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].windows, [WindowId(1), WindowId(2)]);
    }

    #[test]
    fn pin_matches_windows_by_app_id_or_exe_path() {
        let aumid = AppId::from_app_user_model_id("Contoso.Editor_abc!App");
        let pin = PinnedApp {
            app_id: aumid.clone(),
            display_name: "Editor".into(),
            target: LaunchTarget::Executable {
                path: "C:\\Program Files\\Editor\\Editor.EXE".into(),
                args: vec![],
            },
        };
        let mut s = DockState::new(vec![pin], &Capabilities::none("test"));
        let by_path = WindowInfo {
            app_id: AppId::from_executable_path("c:\\program files\\editor\\editor.exe"),
            is_foreground: true,
            ..window(1, "unused")
        };
        let by_aumid = WindowInfo {
            app_id: aumid.clone(),
            ..window(2, "unused")
        };
        s.apply(&PlatformEvent::WindowCreated(by_path));
        s.apply(&PlatformEvent::WindowCreated(by_aumid));
        // Foreign AUMID (e.g. a browser profile) whose process is the pinned exe.
        let foreign = WindowInfo {
            app_id: AppId::from_app_user_model_id("Contoso.Profile7"),
            exe: Some(AppId::from_executable_path(
                "C:\\Program Files\\Editor\\editor.exe",
            )),
            ..window(4, "unused")
        };
        s.apply(&PlatformEvent::WindowCreated(foreign));
        s.apply(&PlatformEvent::WindowCreated(window(3, "other")));
        let apps: Vec<AppItem> = s
            .items()
            .into_iter()
            .filter_map(|i| match i {
                DockItem::App(a) => Some(a),
                _ => None,
            })
            .collect();
        // The profile window has its own AppUserModelID while the pin already owns a group:
        // it stays a separate item, as on the taskbar.
        assert_eq!(apps.len(), 3, "pinned+running app is one item: {apps:?}");
        assert_eq!(apps[0].app_id, aumid);
        assert!(apps[0].pinned && apps[0].running);
        assert_eq!(apps[0].windows, [WindowId(1), WindowId(2)]);
        assert_eq!(apps[1].app_id.as_str(), "Contoso.Profile7");
        assert_eq!(apps[2].app_id, app("other"));
        assert!(!apps[2].pinned);
        assert_eq!(s.foreground_app(), Some(&aumid));
    }

    fn exe_pin(id: &str, name: &str, path: &str, args: &[&str]) -> PinnedApp {
        PinnedApp {
            app_id: if id.contains(':') {
                AppId::from_executable_path(id)
            } else {
                AppId::from_app_user_model_id(id)
            },
            display_name: name.into(),
            target: LaunchTarget::Executable {
                path: path.into(),
                args: args.iter().map(|a| (*a).to_owned()).collect(),
            },
        }
    }

    fn win(id: u64, app_id: &str, exe: &str) -> WindowInfo {
        WindowInfo {
            app_id: if app_id.contains(":\\") {
                AppId::from_executable_path(app_id)
            } else {
                AppId::from_app_user_model_id(app_id)
            },
            exe: Some(AppId::from_executable_path(exe)),
            ..window(id, "unused")
        }
    }

    /// (app id, pinned, window ids) of the app items.
    fn groups(s: &DockState) -> Vec<(String, bool, Vec<u64>)> {
        s.items()
            .into_iter()
            .filter_map(|i| match i {
                DockItem::App(a) => Some((
                    a.app_id.as_str().to_owned(),
                    a.pinned,
                    a.windows.iter().map(|w| w.0).collect(),
                )),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn taskbar_pins_light_up_instead_of_duplicating() {
        let local = r"C:\Users\someone\AppData\Local";
        let discord_update = format!(r"{local}\Discord\Update.exe");
        let discord_exe = format!(r"{local}\Discord\app-1.0.9\Discord.exe");
        let chrome = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
        let cursor = format!(r"{local}\Programs\cursor\Cursor.exe");
        let pins = vec![
            // Squirrel launcher link with the app's AUMID.
            exe_pin(
                "com.squirrel.Discord.Discord",
                "Discord",
                &discord_update,
                &["--processStart", "Discord.exe"],
            ),
            // Chrome link without a per-profile AUMID.
            exe_pin(
                &chrome.to_lowercase(),
                "Google Chrome",
                chrome,
                &["--profile-directory=Default"],
            ),
            exe_pin(&cursor.to_lowercase(), "Cursor", &cursor, &[]),
            // A pin in a shared folder must not take that folder's other apps.
            exe_pin(
                r"c:\windows\notepad.exe",
                "Notepad",
                r"C:\Windows\notepad.exe",
                &[],
            ),
        ];
        let mut s = DockState::new(pins, &Capabilities::none("t"));
        for w in [
            // Discord window without its AUMID: matched through the launcher.
            win(1, &discord_exe, &discord_exe),
            // Two Chrome profiles, each with its own AUMID.
            win(2, "Chrome.HASHA", chrome),
            win(3, "Chrome.HASHA", chrome),
            win(4, "Chrome.HASHB", chrome),
            // Cursor reported with the long-path prefix.
            win(5, &format!(r"\\?\{cursor}"), &format!(r"\\?\{cursor}")),
            win(6, r"C:\Windows\regedit.exe", r"C:\Windows\regedit.exe"),
        ] {
            s.apply(&PlatformEvent::WindowCreated(w));
        }
        let g = groups(&s);
        assert_eq!(g[0], ("com.squirrel.Discord.Discord".into(), true, vec![1]));
        assert_eq!(g[1], (chrome.to_lowercase(), true, vec![2, 3]));
        assert_eq!(g[2], (cursor.to_lowercase(), true, vec![5]));
        assert_eq!(g[3], (r"c:\windows\notepad.exe".into(), true, vec![]));
        assert_eq!(
            g[4],
            ("Chrome.HASHB".into(), false, vec![4]),
            "second profile apart"
        );
        assert_eq!(g[5].0, r"c:\windows\regedit.exe");
        assert!(!g[5].1);
        assert_eq!(g.len(), 6);

        // Squirrel stub without arguments: same file name under the stub's folder.
        let gh = format!(r"{local}\GitHubDesktop\GitHubDesktop.exe");
        let gh_win = format!(r"{local}\GitHubDesktop\app-4.0.0\GitHubDesktop.exe");
        let mut s3 = DockState::new(
            vec![exe_pin(
                "com.squirrel.GitHubDesktop.GitHubDesktop",
                "GitHub",
                &gh,
                &[],
            )],
            &Capabilities::none("t"),
        );
        s3.apply(&PlatformEvent::WindowCreated(win(8, &gh_win, &gh_win)));
        assert_eq!(
            groups(&s3),
            [(
                "com.squirrel.GitHubDesktop.GitHubDesktop".into(),
                true,
                vec![8]
            )]
        );

        // Discord window that does carry the AUMID: matched by identity.
        let mut s2 = DockState::new(s.pinned().to_vec(), &Capabilities::none("t"));
        s2.apply(&PlatformEvent::WindowCreated(win(
            7,
            "com.squirrel.Discord.Discord",
            &discord_exe,
        )));
        assert_eq!(groups(&s2)[0].2, vec![7]);
    }

    #[test]
    fn store_and_catalog_pins_light_up_and_others_show_unpinned() {
        let whatsapp = "5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App";
        let wa_exe = r"C:\Program Files\WindowsApps\5319275A.WhatsAppDesktop_2.0_x64__cv1g1gvanyjgm\WhatsApp.Root.exe";
        let tg = r"C:\Users\someone\AppData\Roaming\Telegram Desktop\Telegram.exe";
        let store = PinnedApp {
            app_id: AppId::from_app_user_model_id(whatsapp),
            display_name: "WhatsApp".into(),
            target: LaunchTarget::AppUserModelId {
                id: whatsapp.into(),
            },
        };
        // Catalog pin: AUMID identity, exe target resolved from its Start menu shortcut.
        let telegram = exe_pin("Telegram.TelegramDesktop", "Telegram", tg, &[]);
        let mut s = DockState::new(vec![store, telegram], &Capabilities::none("t"));
        for w in [
            // Packaged app: the platform reports the package's AUMID as its identity.
            win(1, whatsapp, wa_exe),
            win(2, tg, tg),
            win(3, r"C:\Tools\notes.exe", r"C:\Tools\notes.exe"),
        ] {
            s.apply(&PlatformEvent::WindowCreated(w));
        }
        assert_eq!(
            groups(&s),
            [
                (whatsapp.into(), true, vec![1]),
                ("Telegram.TelegramDesktop".into(), true, vec![2]),
                (r"c:\tools\notes.exe".into(), false, vec![3]),
            ]
        );
    }

    #[test]
    fn tray_chevron_leads_the_controls_left_of_volume() {
        let mut caps = Capabilities::none("t");
        caps.volume = CapabilityLevel::Supported;
        caps.third_party_tray = CapabilityLevel::Degraded("flyout only");
        let mut s = DockState::new(vec![pinned("a")], &caps);
        let items = s.items();
        let at = items
            .iter()
            .position(|i| *i == DockItem::SystemControl(SystemControlKind::TrayOverflow))
            .unwrap();
        assert_eq!(items[at - 1], DockItem::Divider);
        assert_eq!(items[at + 1], DockItem::Divider);
        assert_eq!(
            items[at + 2],
            DockItem::SystemControl(SystemControlKind::Volume)
        );
        assert!(s.set_system_items(true, true, false, true, false));
        let items = s.items();
        assert!(!items.contains(&DockItem::SystemControl(SystemControlKind::TrayOverflow)));
        assert_eq!(
            items.iter().filter(|i| **i == DockItem::Divider).count(),
            1,
            "no stray divider without the chevron"
        );
    }

    #[test]
    fn recycle_bin_sits_before_the_divider_once_reported() {
        let mut s = state(&["a"]);
        assert!(
            !s.items()
                .iter()
                .any(|i| matches!(i, DockItem::RecycleBin { .. }))
        );
        let full = PlatformEvent::RecycleBinChanged { full: true };
        assert!(s.apply(&full));
        assert!(!s.apply(&full));
        let items = s.items();
        let at = items
            .iter()
            .position(|i| *i == DockItem::RecycleBin { full: true })
            .unwrap();
        assert!(matches!(items[at - 1], DockItem::App(_)));
        assert_eq!(
            items[at + 1..at + 3],
            [DockItem::Settings, DockItem::Divider]
        );
        assert!(s.set_settings_button(false));
        assert!(!s.set_settings_button(false));
        assert_eq!(s.items()[at + 1], DockItem::Divider);
        assert!(s.set_system_items(false, true, false, false, true));
        let items = s.items();
        assert_eq!(items[0], DockItem::Search);
        assert!(!items.contains(&DockItem::Start));
        assert!(!items.contains(&DockItem::TaskView));
        assert!(
            !items
                .iter()
                .any(|i| matches!(i, DockItem::RecycleBin { .. }))
        );
        assert!(!s.set_system_items(false, true, false, false, true));
    }

    #[test]
    fn pin_at_inserts_or_moves() {
        let mut s = state(&["a", "b"]);
        let order = |s: &DockState| -> Vec<String> {
            s.pinned().iter().map(|p| p.display_name.clone()).collect()
        };
        assert!(s.pin_at(pinned("x"), 1));
        assert_eq!(order(&s), ["A", "X", "B"]);
        assert!(s.pin_at(pinned("y"), 99));
        assert_eq!(order(&s), ["A", "X", "B", "Y"]);
        assert!(s.pin_at(pinned("a"), 2), "already pinned: moved");
        assert_eq!(order(&s), ["X", "B", "A", "Y"]);
        assert!(!s.pin_at(pinned("a"), 2));
        assert_eq!(s.pinned_index(&app("b")), Some(1));
    }

    #[test]
    fn set_pinned_dedups_and_reports_change() {
        let mut s = state(&["a", "b"]);
        assert!(!s.set_pinned(vec![pinned("a"), pinned("b")]));
        assert!(s.set_pinned(vec![pinned("b"), pinned("b"), pinned("c")]));
        let ids: Vec<&str> = s.pinned().iter().map(|p| p.display_name.as_str()).collect();
        assert_eq!(ids, ["B", "C"]);
        assert!(s.set_pinned(Vec::new()));
        assert!(s.pinned().is_empty());
    }

    #[test]
    fn volume_is_clamped() {
        let mut s = state(&[]);
        assert!(s.apply(&PlatformEvent::VolumeChanged {
            level: 1.7,
            muted: true
        }));
        assert_eq!(
            s.audio(),
            Some(AudioState {
                level: 1.0,
                muted: true
            })
        );
        assert!(!s.apply(&PlatformEvent::ClockTick));
    }

    #[test]
    fn minimized_section_lists_minimized_windows_before_the_lixeira() {
        let mut s = state(&["edge"]);
        s.apply(&PlatformEvent::RecycleBinChanged { full: false });
        let mut a = window(1, "edge");
        a.is_minimized = true;
        let b = window(2, "code");
        s.apply(&PlatformEvent::WindowCreated(a.clone()));
        s.apply(&PlatformEvent::WindowCreated(b.clone()));
        let minimized = |s: &DockState| {
            s.items()
                .into_iter()
                .filter(|i| matches!(i, DockItem::Minimized { .. }))
                .count()
        };
        // Off by default: nothing new.
        assert_eq!(minimized(&s), 0);
        assert!(s.set_minimized_section(true));
        assert!(!s.set_minimized_section(true));
        let items = s.items();
        let at = items
            .iter()
            .position(|i| matches!(i, DockItem::Minimized { .. }))
            .unwrap();
        assert_eq!(
            items[at],
            DockItem::Minimized {
                window: WindowId(1),
                app_id: app("edge"),
                name: "EDGE".into()
            }
        );
        assert_eq!(items[at - 1], DockItem::Divider);
        assert!(matches!(items[at + 1], DockItem::RecycleBin { .. }));
        // Live: restore one, minimize the other.
        a.is_minimized = false;
        s.apply(&PlatformEvent::WindowChanged(a));
        assert_eq!(minimized(&s), 0);
        assert!(
            !s.items()
                .windows(2)
                .any(|w| w[0] == DockItem::Divider && matches!(w[1], DockItem::RecycleBin { .. }))
        );
        let mut b2 = b;
        b2.is_minimized = true;
        s.apply(&PlatformEvent::WindowChanged(b2));
        assert_eq!(minimized(&s), 1);
        s.apply(&PlatformEvent::WindowDestroyed(WindowId(2)));
        assert_eq!(minimized(&s), 0);
    }
}
