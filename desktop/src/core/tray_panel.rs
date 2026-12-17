//! The Dock's own tray panels (RF-011, ADR-021): volume, network and language. Pure model:
//! lists, the device-change reducer and the placement above the clicked pill segment.

/// Which panel is open; one at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelKind {
    Volume,
    Network,
    Language,
}

/// An active audio output endpoint. `id` is the opaque endpoint id; never logged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

/// What the endpoint watcher (or the user's click) changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceChange {
    /// A fresh enumeration replaces the list.
    Listed(Vec<OutputDevice>),
    /// The default output moved to `id` (the click, before Windows confirms it).
    DefaultChanged(String),
}

/// Applies `change`; true when the list changed. Devices sort by name for a stable order.
pub fn apply_device_change(list: &mut Vec<OutputDevice>, change: DeviceChange) -> bool {
    let mut next = match change {
        DeviceChange::Listed(devices) => devices,
        DeviceChange::DefaultChanged(id) => {
            if !list.iter().any(|d| d.id == id) {
                return false;
            }
            list.iter()
                .map(|d| OutputDevice {
                    is_default: d.id == id,
                    ..d.clone()
                })
                .collect()
        }
    };
    next.sort_by_key(|d| d.name.to_lowercase());
    if next == *list {
        return false;
    }
    *list = next;
    true
}

/// Tracks the default output as Windows last reported it (never the optimistic click).
/// True when a known default moved: the volume watch must follow the new device.
pub fn system_default_moved(system_default: &mut Option<String>, list: &[OutputDevice]) -> bool {
    let now = list.iter().find(|d| d.is_default).map(|d| d.id.clone());
    let moved = system_default.is_some() && now.is_some() && now != *system_default;
    if now.is_some() {
        *system_default = now;
    }
    moved
}

/// A visible Wi-Fi network. `profile` is the saved profile name Windows can connect with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiNetwork {
    pub ssid: String,
    /// 0..=100 (`wlanSignalQuality`).
    pub signal: u8,
    pub secured: bool,
    pub connected: bool,
    pub profile: Option<String>,
}

/// Network panel data. `None` radios are not on this PC (or their API is unavailable).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NetworkStatus {
    pub wifi_on: Option<bool>,
    pub networks: Vec<WifiNetwork>,
    /// Windows refused the network list (location access off on recent builds).
    pub list_denied: bool,
    /// Connected without a Wi-Fi connection: shown as "Conectado por cabo".
    pub wired: bool,
    pub bluetooth_on: Option<bool>,
}

/// One row per SSID (Windows lists an SSID once per profile and once without), connected
/// first, then by signal. Hidden networks (empty SSID) are dropped.
pub fn merge_networks(raw: Vec<WifiNetwork>) -> Vec<WifiNetwork> {
    let mut out: Vec<WifiNetwork> = Vec::new();
    for n in raw.into_iter().filter(|n| !n.ssid.is_empty()) {
        match out.iter_mut().find(|o| o.ssid == n.ssid) {
            Some(o) => {
                o.signal = o.signal.max(n.signal);
                o.connected |= n.connected;
                o.secured |= n.secured;
                if o.profile.is_none() {
                    o.profile = n.profile;
                }
            }
            None => out.push(n),
        }
    }
    out.sort_by(|a, b| b.connected.cmp(&a.connected).then(b.signal.cmp(&a.signal)));
    out
}

/// 1..=4 bars for a 0..=100 signal quality, like the Windows icon.
pub fn signal_bars(signal: u8) -> u8 {
    match signal {
        0..=24 => 1,
        25..=49 => 2,
        50..=74 => 3,
        _ => 4,
    }
}

/// What a click on a network does: a saved profile connects in place; anything else (a
/// password, a captive portal) goes to Windows' own picker. No password prompt of ours.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WifiClick {
    None,
    Connect(String),
    OpenPicker,
}

pub fn wifi_click(n: &WifiNetwork) -> WifiClick {
    match (&n.profile, n.connected) {
        (_, true) => WifiClick::None,
        (Some(p), false) => WifiClick::Connect(p.clone()),
        (None, false) => WifiClick::OpenPicker,
    }
}

/// An installed input language / keyboard layout. `hkl` is the raw layout handle value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputLanguage {
    pub hkl: isize,
    pub name: String,
    /// BCP-47 tag, e.g. "pt-BR".
    pub tag: String,
}

/// Screen rectangle in physical px.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScreenRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Top-left of a `w`x`h` panel centered on `center_x` whose bottom sits at `bottom`, kept
/// inside `work` (horizontally, and never above its top).
pub fn place_panel(center_x: i32, bottom: i32, w: i32, h: i32, work: ScreenRect) -> (i32, i32) {
    let max_x = (work.x + work.width - w).max(work.x);
    let x = (center_x - w / 2).clamp(work.x, max_x);
    let y = (bottom - h).max(work.y);
    (x, y)
}

/// Runs `attempt`; on failure runs `fallback` with the error. True when `attempt` worked.
pub fn try_or_fallback<E>(
    attempt: impl FnOnce() -> Result<(), E>,
    fallback: impl FnOnce(&E),
) -> bool {
    match attempt() {
        Ok(()) => true,
        Err(e) => {
            fallback(&e);
            false
        }
    }
}

/// A press on a Dock (primary or copy) closes the open panel unless it lands on that panel's
/// own segment, which toggles it on release instead. `pressed` = panel of the pressed segment.
pub fn press_closes(open: PanelKind, pressed: Option<PanelKind>) -> bool {
    pressed != Some(open)
}

/// A foreground change closes the panel unless the panel holds the foreground. Independent of
/// whether the panel ever got it: `SetForegroundWindow` can be refused.
pub fn foreground_closes(panel_is_foreground: bool) -> bool {
    !panel_is_foreground
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(id: &str, name: &str, default: bool) -> OutputDevice {
        OutputDevice {
            id: id.into(),
            name: name.into(),
            is_default: default,
        }
    }

    fn net(ssid: &str, signal: u8, connected: bool, profile: Option<&str>) -> WifiNetwork {
        WifiNetwork {
            ssid: ssid.into(),
            signal,
            secured: true,
            connected,
            profile: profile.map(Into::into),
        }
    }

    #[test]
    fn device_reducer_lists_sorted_and_reports_change() {
        let mut list = Vec::new();
        let listed = vec![dev("b", "Speakers", true), dev("a", "fone", false)];
        assert!(apply_device_change(
            &mut list,
            DeviceChange::Listed(listed.clone())
        ));
        assert_eq!(list[0].name, "fone");
        assert!(!apply_device_change(
            &mut list,
            DeviceChange::Listed(listed)
        ));
    }

    #[test]
    fn device_reducer_moves_default_and_ignores_unknown() {
        let mut list = vec![dev("a", "A", true), dev("b", "B", false)];
        assert!(apply_device_change(
            &mut list,
            DeviceChange::DefaultChanged("b".into())
        ));
        assert_eq!(
            list.iter().filter(|d| d.is_default).count(),
            1,
            "exactly one default"
        );
        assert!(list[1].is_default);
        assert!(!apply_device_change(
            &mut list,
            DeviceChange::DefaultChanged("gone".into())
        ));
        assert!(!apply_device_change(
            &mut list,
            DeviceChange::DefaultChanged("b".into())
        ));
    }

    #[test]
    fn close_decisions() {
        assert!(!press_closes(PanelKind::Volume, Some(PanelKind::Volume)));
        assert!(press_closes(PanelKind::Volume, Some(PanelKind::Network)));
        assert!(press_closes(PanelKind::Language, None));
        assert!(foreground_closes(false));
        assert!(!foreground_closes(true));
    }

    #[test]
    fn default_move_follows_windows_not_the_click() {
        let mut sys = None;
        let a = vec![dev("a", "A", true), dev("b", "B", false)];
        assert!(!system_default_moved(&mut sys, &a), "first reading");
        // The click marks B in the panel list only; Windows still reports A.
        let mut shown = a.clone();
        apply_device_change(&mut shown, DeviceChange::DefaultChanged("b".into()));
        assert!(!system_default_moved(&mut sys, &a));
        // Windows confirms B: one move, then steady.
        let b = vec![dev("a", "A", false), dev("b", "B", true)];
        assert!(system_default_moved(&mut sys, &b));
        assert!(!system_default_moved(&mut sys, &b));
        // An empty list (no device) keeps the last known default.
        assert!(!system_default_moved(&mut sys, &[]));
        assert_eq!(sys.as_deref(), Some("b"));
    }

    #[test]
    fn networks_merge_per_ssid_connected_first() {
        let merged = merge_networks(vec![
            net("Casa", 40, false, None),
            net("Vizinho", 90, false, None),
            net("Casa", 60, true, Some("Casa")),
            net("", 99, false, None),
        ]);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].ssid, "Casa");
        assert!(merged[0].connected);
        assert_eq!(merged[0].signal, 60);
        assert_eq!(merged[0].profile.as_deref(), Some("Casa"));
        assert_eq!(merged[1].ssid, "Vizinho");
    }

    #[test]
    fn wifi_click_rules() {
        assert_eq!(
            wifi_click(&net("A", 50, false, Some("A"))),
            WifiClick::Connect("A".into())
        );
        assert_eq!(
            wifi_click(&net("A", 50, false, None)),
            WifiClick::OpenPicker
        );
        assert_eq!(wifi_click(&net("A", 50, true, Some("A"))), WifiClick::None);
    }

    #[test]
    fn bars_cover_the_range() {
        assert_eq!(signal_bars(0), 1);
        assert_eq!(signal_bars(30), 2);
        assert_eq!(signal_bars(74), 3);
        assert_eq!(signal_bars(100), 4);
    }

    #[test]
    fn placement_centers_and_clamps() {
        let work = ScreenRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1040,
        };
        assert_eq!(place_panel(960, 1000, 320, 200, work), (800, 800));
        // Near the right edge: pushed left; near the left edge: pushed right.
        assert_eq!(place_panel(1900, 1000, 320, 200, work), (1600, 800));
        assert_eq!(place_panel(10, 1000, 320, 200, work), (0, 800));
        // Taller than the space above: never above the work area's top.
        assert_eq!(place_panel(960, 100, 320, 400, work).1, 0);
        // A second monitor to the left (negative coordinates).
        let left = ScreenRect {
            x: -1280,
            y: 0,
            width: 1280,
            height: 1024,
        };
        assert_eq!(place_panel(-5, 980, 320, 200, left), (-320, 780));
    }

    #[test]
    fn fallback_runs_only_on_failure() {
        let mut fell = false;
        assert!(try_or_fallback(|| Ok::<(), &str>(()), |_| fell = true));
        assert!(!fell);
        assert!(!try_or_fallback(
            || Err("refused"),
            |e| fell = *e == "refused"
        ));
        assert!(fell);
    }
}
