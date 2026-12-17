//! "Usar a WinMcDock como barra principal" (RF-016, ADR-020), shell side: starts and stops
//! the platform host live when `behavior.hide_native_taskbar` changes, and tells the Dock
//! where to anchor (the reserved strip, or `rcWork` when off). UI thread only.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;

use tracing::{error, info, warn};

use crate::diagnostics;
use crate::platform::windows::primary_bar::{ExtraStrips, PrimaryBar, PrimaryBarEvent};
use crate::platform::windows::{appbar, taskbar};
use crate::platform::{MonitorInfo, PhysicalRect};

#[derive(Default)]
struct State {
    bar: Option<PrimaryBar>,
    /// A host still restoring after the option was turned off.
    stopping: Option<JoinHandle<()>>,
    height_px: u32,
    reserved: Option<PhysicalRect>,
    /// Strips wanted on the other monitors (Dock copies) and the ones reserved there.
    extras: ExtraStrips,
    extra_reserved: Vec<PhysicalRect>,
    /// Bumped on every start/stop: events of an older host are ignored.
    generation: u64,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn state_file(config_dir: &Path) -> PathBuf {
    config_dir.join("taskbar.state")
}

/// Start-up, before the Dock: crash cleanups, then repair a hide left by a killed run.
/// Call only while holding the single-instance lock (a second instance must not undo it).
pub fn prepare(config_dir: Option<&Path>) {
    diagnostics::register_crash_cleanup(appbar::remove_appbar_now);
    diagnostics::register_crash_cleanup(taskbar::restore_native_taskbar_now);
    taskbar::install_crash_restore();
    if let Some(dir) = config_dir {
        match taskbar::repair_native_taskbar(&state_file(dir)) {
            Ok(true) => {
                warn!("native taskbar repaired: the previous run ended without restoring it")
            }
            Ok(false) => {}
            Err(e) => error!(error = %e, "native taskbar repair failed"),
        }
    }
}

/// `windock.exe --restore-taskbar`: manual repair (also run by the uninstaller). Exit code.
pub fn restore_cli(config_dir: Option<&Path>) -> i32 {
    let Some(dir) = config_dir else {
        error!("--restore-taskbar: no config directory");
        return 1;
    };
    match taskbar::repair_native_taskbar(&state_file(dir)) {
        Ok(repaired) => {
            info!(repaired, "--restore-taskbar done");
            0
        }
        Err(e) => {
            error!(error = %e, "--restore-taskbar failed");
            1
        }
    }
}

/// Applies the option live. `height_px`: strip to reserve on the primary; `extras`: strips on
/// the monitors with a Dock copy; `on_change` runs on the UI thread whenever an anchor
/// changes (the Docks re-render).
pub fn apply(
    enabled: bool,
    config_dir: Option<&Path>,
    height_px: u32,
    extras: ExtraStrips,
    on_change: fn(),
) {
    let changed = STATE.with_borrow_mut(|s| {
        let extras_changed = extras != s.extras;
        s.extras = extras;
        if extras_changed
            && enabled
            && let Some(bar) = &s.bar
        {
            bar.set_extras(s.extras.clone());
        }
        match (&s.bar, enabled) {
            (None, true) => {
                let Some(dir) = config_dir else {
                    warn!("primary bar needs a config directory for its state file");
                    return false;
                };
                s.generation += 1;
                let generation = s.generation;
                let on_event = move |ev: PrimaryBarEvent| {
                    let deliver = move || {
                        STATE.with_borrow_mut(|s| {
                            if s.generation == generation && s.bar.is_some() {
                                record(s, ev);
                            }
                        });
                        on_change();
                    };
                    if let Err(e) = slint::invoke_from_event_loop(deliver) {
                        warn!(error = %e, "UI loop gone; primary bar event dropped");
                    }
                };
                let extras = s.extras.clone();
                match PrimaryBar::start(
                    state_file(dir),
                    height_px,
                    extras,
                    s.stopping.take(),
                    on_event,
                ) {
                    Ok(bar) => {
                        info!(height_px, "primary bar starting");
                        s.bar = Some(bar);
                        s.height_px = height_px;
                    }
                    Err(e) => error!(error = %e, "primary bar not started"),
                }
            }
            (Some(bar), true) if height_px != s.height_px => {
                bar.set_height(height_px);
                s.height_px = height_px;
                if height_px == 0 {
                    s.reserved = None;
                    s.extra_reserved.clear();
                }
            }
            (Some(_), false) => {
                s.generation += 1;
                s.stopping = s.bar.take().and_then(PrimaryBar::stop);
                s.reserved = None;
                s.extra_reserved.clear();
                info!("primary bar stopping; taskbar restored in the background");
            }
            _ => return false,
        }
        true
    });
    // Outside the borrow: on_change may re-enter apply (it renders).
    if changed {
        on_change();
    }
}

/// Strip height to reserve: none while the Dock auto-hides (RF-013), so maximized windows
/// use the whole monitor, as on macOS; the taskbar stays hidden either way.
pub fn reserved_height(auto_hide: bool, strip_px: u32) -> u32 {
    if auto_hide { 0 } else { strip_px }
}

/// Applies a host event. With no strip wanted (height 0), a report still in flight from
/// before the release is dropped, so the Dock never anchors to a strip that is gone.
fn record(s: &mut State, ev: PrimaryBarEvent) {
    let reserving = s.height_px > 0;
    match ev {
        PrimaryBarEvent::Reserved(r) if reserving => s.reserved = Some(r),
        PrimaryBarEvent::Extras(rects) if reserving => s.extra_reserved = rects,
        PrimaryBarEvent::Reserved(_) | PrimaryBarEvent::Extras(_) => {}
        // `on_change` re-checks which monitors are full screen.
        PrimaryBarEvent::FullScreen => {}
        PrimaryBarEvent::Failed => {
            s.reserved = None;
            s.extra_reserved.clear();
        }
    }
}

/// `TaskbarCreated`: re-register and hide again.
pub fn explorer_restarted() {
    STATE.with_borrow(|s| {
        if let Some(bar) = &s.bar {
            bar.explorer_restarted();
        }
    });
}

/// Rect a Dock anchors to on `monitor`: down to the bottom edge of the strip reserved on that
/// monitor while active, else the work area.
pub fn anchor(monitor: &MonitorInfo) -> PhysicalRect {
    STATE.with_borrow(|s| {
        let strips = s.reserved.iter().chain(&s.extra_reserved);
        anchor_in(monitor, strips)
    })
}

fn anchor_in<'a>(
    monitor: &MonitorInfo,
    mut strips: impl Iterator<Item = &'a PhysicalRect>,
) -> PhysicalRect {
    let b = monitor.bounds;
    let inside = |r: &&PhysicalRect| {
        r.x >= b.x && r.x < b.x + b.width as i32 && r.y >= b.y && r.y < b.y + b.height as i32
    };
    match strips.find(inside) {
        Some(r) => PhysicalRect {
            x: b.x,
            y: b.y,
            width: b.width,
            height: (r.y + r.height as i32 - b.y).max(0) as u32,
        },
        None => monitor.work_area,
    }
}

/// Exit: restore and wait, so the process never ends with the taskbar hidden.
pub fn shutdown() {
    let (bar, stopping) = STATE.with_borrow_mut(|s| {
        s.generation += 1;
        s.reserved = None;
        s.extra_reserved.clear();
        (s.bar.take(), s.stopping.take())
    });
    drop(bar); // joins the host after it restored
    if let Some(t) = stopping
        && t.join().is_err()
    {
        error!("primary-bar host panicked while restoring");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::MonitorId;

    fn rect(x: i32, y: i32, width: u32, height: u32) -> PhysicalRect {
        PhysicalRect {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn each_monitor_anchors_to_its_own_strip() {
        let second = MonitorInfo {
            id: MonitorId(2),
            bounds: rect(1920, 0, 1920, 1080),
            work_area: rect(1920, 0, 1920, 1000),
            dpi: 96,
            is_primary: false,
        };
        let primary_strip = rect(0, 1000, 1920, 80);
        let second_strip = rect(1920, 1004, 1920, 76);
        assert_eq!(
            anchor_in(&second, [primary_strip, second_strip].iter()),
            rect(1920, 0, 1920, 1080)
        );
        // No strip on this monitor: its work area (native taskbar there).
        assert_eq!(anchor_in(&second, [primary_strip].iter()), second.work_area);
    }

    /// Auto-hide releases the strip: late reports are ignored and the Dock anchors to the
    /// work area (whole monitor with the taskbar hidden); turning it off reserves again.
    #[test]
    fn auto_hide_releases_and_reserves_the_strip() {
        assert_eq!(reserved_height(true, 80), 0);
        assert_eq!(reserved_height(false, 80), 80);
        let strip = rect(0, 1000, 1920, 80);
        let mut s = State {
            height_px: 80,
            ..State::default()
        };
        record(&mut s, PrimaryBarEvent::Reserved(strip));
        record(&mut s, PrimaryBarEvent::Extras(vec![strip]));
        assert_eq!((s.reserved, s.extra_reserved.len()), (Some(strip), 1));

        s.height_px = reserved_height(true, 80);
        s.reserved = None;
        s.extra_reserved.clear();
        record(&mut s, PrimaryBarEvent::Reserved(strip));
        record(&mut s, PrimaryBarEvent::Extras(vec![strip]));
        assert_eq!((s.reserved, s.extra_reserved.len()), (None, 0));
        let primary = MonitorInfo {
            id: MonitorId(1),
            bounds: rect(0, 0, 1920, 1080),
            work_area: rect(0, 0, 1920, 1080),
            dpi: 96,
            is_primary: true,
        };
        assert_eq!(
            anchor_in(&primary, s.reserved.iter().chain(&s.extra_reserved)),
            primary.work_area
        );

        s.height_px = reserved_height(false, 80);
        record(&mut s, PrimaryBarEvent::Reserved(strip));
        assert_eq!(s.reserved, Some(strip));
    }

    fn must_not_change() {
        panic!("nothing was running: no anchor may change");
    }

    /// Off paths with nothing hidden (option off, quit, repeated quit) never touch the
    /// taskbar; `--restore-taskbar` without a state file reports success.
    #[test]
    fn off_paths_without_a_running_bar_are_noops() {
        let dir = std::env::temp_dir().join(format!("winmcdock-pb-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        apply(false, Some(&dir), 80, Vec::new(), must_not_change);
        shutdown();
        shutdown();
        assert_eq!(restore_cli(Some(&dir)), 0);
        assert_eq!(restore_cli(None), 1);
        assert!(!state_file(&dir).exists());
        let _ = std::fs::remove_dir(&dir);
    }
}
