//! "Monitores" and "Desempenho" glue: which monitor shows the Dock, the monitor rows and the
//! process numbers the Control Center shows.

use tracing::debug;

use crate::config::MonitorTarget;
use crate::platform::MonitorInfo;
use crate::platform::windows::{display, process_stats};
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
}
