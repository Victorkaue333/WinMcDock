//! "Monitores" and "Desempenho" glue: which monitor shows the Dock, the monitor rows and the
//! process numbers the Control Center shows.

use tracing::debug;

use crate::config::MonitorTarget;
use crate::platform::windows::display::WindowProbe;
use crate::platform::windows::{display, process_stats};
use crate::platform::{MonitorId, MonitorInfo, PhysicalRect};
use crate::presentation::control_center::{MonitorRow, ProcessSample};

/// Monitor of the main Dock: the chosen one when connected, else the primary, else the first.
/// `All` puts the main Dock on the primary (copies go to the others). With the "barra
/// principal" on, always the primary: its reserved strip exists only there.
pub(super) fn pick(
    list: &[MonitorInfo],
    target: MonitorTarget,
    primary_only: bool,
) -> Option<MonitorInfo> {
    let chosen = match target {
        MonitorTarget::Monitor(id) if !primary_only => list.iter().find(|m| m.id.0 == id),
        _ => None,
    };
    chosen
        .or_else(|| list.iter().find(|m| m.is_primary))
        .or_else(|| list.first())
        .copied()
}

/// Rows for the Control Center, in the platform's order, named when Windows has a name.
pub(super) fn rows(list: &[MonitorInfo]) -> Vec<MonitorRow> {
    let names = display::monitor_names().unwrap_or_else(|e| {
        debug!(error = %e, "monitor names unavailable");
        Vec::new()
    });
    list.iter()
        .map(|m| MonitorRow {
            id: m.id.0,
            name: names
                .iter()
                .find(|(id, _)| *id == m.id)
                .map(|(_, n)| n.clone())
                .unwrap_or_default(),
            width: m.bounds.width,
            height: m.bounds.height,
            scale_percent: (m.scale() * 100.0).round() as u32,
            primary: m.is_primary,
        })
        .collect()
}

/// Monitor a window owns in full screen: it covers the monitor's whole rect and is not an
/// ordinary maximized window (those stop at the work area plus their hidden border).
pub(super) fn covered_monitor(w: &WindowProbe, list: &[MonitorInfo]) -> Option<MonitorId> {
    if w.framed_maximized {
        return None;
    }
    let (r, right, bottom) = (
        w.rect,
        |r: PhysicalRect| r.x + r.width as i32,
        |r: PhysicalRect| r.y + r.height as i32,
    );
    list.iter()
        .find(|m| {
            let b = m.bounds;
            r.x <= b.x && r.y <= b.y && right(r) >= right(b) && bottom(r) >= bottom(b)
        })
        .map(|m| m.id)
}

/// Next full-screen state, one `(monitor, window)` per monitor whose Dock must hide. Sticky:
/// a full-screen window keeps its monitor while the user works on another one, and lets it
/// go once it is gone, minimized, no longer covering, or replaced in front on that monitor
/// by a window that does not cover it. `probe` re-reads a remembered window.
pub(super) fn full_screen_step(
    prev: &[(MonitorId, isize)],
    list: &[MonitorInfo],
    foreground: Option<WindowProbe>,
    probe: impl Fn(isize) -> Option<WindowProbe>,
) -> Vec<(MonitorId, isize)> {
    let mut next: Vec<(MonitorId, isize)> = prev
        .iter()
        .copied()
        .filter(|&(m, h)| probe(h).and_then(|w| covered_monitor(&w, list)) == Some(m))
        .collect();
    if let Some(fg) = foreground {
        let here = covered_monitor(&fg, list).or_else(|| {
            let (cx, cy) = (
                fg.rect.x + fg.rect.width as i32 / 2,
                fg.rect.y + fg.rect.height as i32 / 2,
            );
            list.iter()
                .find(|m| {
                    let b = m.bounds;
                    (b.x..b.x + b.width as i32).contains(&cx)
                        && (b.y..b.y + b.height as i32).contains(&cy)
                })
                .map(|m| m.id)
        });
        if let Some(m) = here {
            next.retain(|e| e.0 != m);
            if covered_monitor(&fg, list) == Some(m) {
                next.push((m, fg.hwnd));
            }
        }
    }
    next
}

pub(super) fn perf_sample() -> Option<ProcessSample> {
    let s = process_stats::current().ok()?;
    Some(ProcessSample {
        working_set: s.working_set,
        private_bytes: s.private_bytes,
        cpu_time: s.cpu_time,
        threads: s.threads,
        handles: s.handles,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::{MonitorId, PhysicalRect};

    fn mon(id: u64, primary: bool) -> MonitorInfo {
        let r = PhysicalRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
        MonitorInfo {
            id: MonitorId(id),
            bounds: r,
            work_area: r,
            dpi: 96,
            is_primary: primary,
        }
    }

    #[test]
    fn picks_choice_then_primary_then_first() {
        let list = [mon(1, false), mon(2, true), mon(3, false)];
        let id = |m: Option<MonitorInfo>| m.map(|m| m.id.0);
        assert_eq!(id(pick(&list, MonitorTarget::Primary, false)), Some(2));
        assert_eq!(id(pick(&list, MonitorTarget::All, false)), Some(2));
        assert_eq!(id(pick(&list, MonitorTarget::Monitor(3), false)), Some(3));
        // Unplugged choice: back to the primary.
        assert_eq!(id(pick(&list, MonitorTarget::Monitor(9), false)), Some(2));
        // "Barra principal": primary whatever the choice.
        assert_eq!(id(pick(&list, MonitorTarget::Monitor(3), true)), Some(2));
        assert_eq!(
            id(pick(&[mon(5, false)], MonitorTarget::Primary, false)),
            Some(5)
        );
        assert_eq!(pick(&[], MonitorTarget::Primary, false), None);
    }

    fn rect(x: i32, y: i32, width: u32, height: u32) -> PhysicalRect {
        PhysicalRect {
            x,
            y,
            width,
            height,
        }
    }

    fn two() -> [MonitorInfo; 2] {
        let mut second = mon(2, false);
        second.bounds = rect(1920, 0, 1920, 1080);
        second.work_area = second.bounds;
        [mon(1, true), second]
    }

    fn win(hwnd: isize, r: PhysicalRect, framed_maximized: bool) -> WindowProbe {
        WindowProbe {
            hwnd,
            rect: r,
            framed_maximized,
        }
    }

    #[test]
    fn only_a_window_covering_the_whole_monitor_is_full_screen() {
        let list = two();
        let m = |w: WindowProbe| covered_monitor(&w, &list).map(|m| m.0);
        assert_eq!(m(win(1, rect(1920, 0, 1920, 1080), false)), Some(2));
        // Exclusive or borderless with a border overhang still covers.
        assert_eq!(m(win(1, rect(-8, -8, 1936, 1096), false)), Some(1));
        // Maximized with a title bar, even over a full work area: not full screen.
        assert_eq!(m(win(1, rect(-8, -8, 1936, 1096), true)), None);
        // Stops above a strip, or a plain window.
        assert_eq!(m(win(1, rect(0, 0, 1920, 996), false)), None);
        assert_eq!(m(win(1, rect(100, 100, 800, 600), false)), None);
    }

    #[test]
    fn full_screen_is_per_monitor_and_sticky() {
        let list = two();
        let video = win(7, rect(1920, 0, 1920, 1080), false);
        let editor = win(8, rect(0, 0, 1920, 996), false);
        let alive = |w: WindowProbe| move |h: isize| (h == w.hwnd).then_some(w);
        // Video goes full screen on monitor 2: only monitor 2 hides.
        let s = full_screen_step(&[], &list, Some(video), alive(video));
        assert_eq!(s, vec![(MonitorId(2), 7)]);
        // The user clicks an editor on monitor 1: monitor 2 stays hidden.
        assert_eq!(full_screen_step(&s, &list, Some(editor), alive(video)), s);
        // The shell or our own window in front (no probe): nothing changes.
        assert_eq!(full_screen_step(&s, &list, None, alive(video)), s);
        // Esc: the video window shrinks; its Dock comes back.
        let small = win(7, rect(2000, 100, 800, 600), false);
        assert!(full_screen_step(&s, &list, Some(small), alive(small)).is_empty());
        // Closed or minimized (probe gives nothing): back too.
        assert!(full_screen_step(&s, &list, None, |_| None).is_empty());
        // Another, non-covering window in front on monitor 2: back.
        let other = win(9, rect(2000, 100, 800, 600), false);
        assert!(full_screen_step(&s, &list, Some(other), alive(video)).is_empty());
        // Monitor 2 unplugged: forgotten.
        assert!(full_screen_step(&s, &list[..1], None, alive(video)).is_empty());
    }
}
