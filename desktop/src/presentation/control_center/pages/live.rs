//! "Monitores" and "Desempenho": data the application hands over live (connected monitors,
//! WinMcDock's own process numbers) and its glue to the window. The pure parts are tested.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use slint::{ComponentHandle, ModelRc, VecModel};

use super::super::Shared;
use super::super::ui::{ControlCenterWindow, MonitorItem, PerfNumbers, Settings};
use crate::config::{Language, MonitorTarget};

/// `PAGE_IDS` index of "Desempenho".
const PERFORMANCE_PAGE: i32 = 9;
/// "Mostrar a Dock em" choice for every monitor.
const ALL_MONITORS: i32 = -2;
const PERF_INTERVAL: Duration = Duration::from_secs(1);
/// CPU is averaged over the last samples: 4 samples, 1 s apart = 3 s.
const CPU_SAMPLES: usize = 4;

/// One connected monitor, in the order the platform lists them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonitorRow {
    /// `MonitorId` of the platform, as `MonitorTarget::Monitor` stores it.
    pub id: u64,
    /// Windows' description; empty when it has none.
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub scale_percent: u32,
    pub primary: bool,
}

/// WinMcDock's own numbers at one moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessSample {
    pub working_set: u64,
    pub private_bytes: u64,
    /// Kernel + user CPU time since the process started.
    pub cpu_time: Duration,
    pub threads: Option<u32>,
    pub handles: u32,
}

pub type PerfSource = Box<dyn Fn() -> Option<ProcessSample>>;

#[derive(Default)]
pub(crate) struct LivePages {
    monitors: RefCell<Vec<MonitorRow>>,
    source: RefCell<Option<PerfSource>>,
    history: RefCell<VecDeque<(Instant, ProcessSample)>>,
    timer: slint::Timer,
}

impl LivePages {
    pub(crate) fn set_monitors(
        &self,
        window: &ControlCenterWindow,
        rows: Vec<MonitorRow>,
        target: MonitorTarget,
    ) {
        let items: Vec<MonitorItem> = rows
            .iter()
            .map(|r| MonitorItem {
                name: r.name.as_str().into(),
                width: r.width as i32,
                height: r.height as i32,
                scale: r.scale_percent as i32,
                primary: r.primary,
            })
            .collect();
        *self.monitors.borrow_mut() = rows;
        let s = window.global::<Settings>();
        s.set_monitor_items(ModelRc::new(VecModel::from(items)));
        self.sync_choice(window, target);
    }

    pub(crate) fn sync_choice(&self, window: &ControlCenterWindow, target: MonitorTarget) {
        let current = monitor_choice(target, &self.monitors.borrow());
        window.global::<Settings>().set_monitor_current(current);
    }

    /// The target for a "Mostrar a Dock em" choice; `None` for an index that is not listed.
    pub(crate) fn target_for(&self, choice: i32) -> Option<MonitorTarget> {
        target_for_choice(choice, &self.monitors.borrow())
    }

    pub(crate) fn set_source(&self, source: PerfSource) {
        *self.source.borrow_mut() = Some(source);
    }

    /// The page became visible: one sample now, then one per second until it is left (ADR-007).
    pub(crate) fn start_perf(shared: &Rc<Shared>, window: &ControlCenterWindow, lang: Language) {
        let live = &shared.live;
        if live.source.borrow().is_none() || live.timer.running() {
            return;
        }
        live.history.borrow_mut().clear();
        live.tick(window, lang);
        let (weak_shared, weak_window): (Weak<Shared>, _) =
            (Rc::downgrade(shared), window.as_weak());
        live.timer
            .start(slint::TimerMode::Repeated, PERF_INTERVAL, move || {
                let (Some(s), Some(w)) = (weak_shared.upgrade(), weak_window.upgrade()) else {
                    return;
                };
                // shortcut: a minimized window still counts as visible and keeps sampling (1/s).
                if w.window().is_visible() && perf_page_shown(&w) {
                    s.live.tick(&w, s.config.borrow().language);
                } else {
                    s.live.timer.stop();
                }
            });
    }

    fn tick(&self, window: &ControlCenterWindow, lang: Language) {
        let Some(sample) = self.source.borrow().as_ref().and_then(|f| f()) else {
            return;
        };
        let mut h = self.history.borrow_mut();
        h.push_back((Instant::now(), sample));
        while h.len() > CPU_SAMPLES {
            h.pop_front();
        }
        let cpu = match (h.front(), h.back()) {
            (Some((t0, a)), Some((t1, b))) if h.len() > 1 => cpu_percent(
                b.cpu_time.saturating_sub(a.cpu_time),
                t1.duration_since(*t0),
                cores(),
            ),
            _ => None,
        };
        let comma = decimal_comma(lang);
        window.global::<Settings>().set_perf(PerfNumbers {
            ready: true,
            working_set: megabytes(sample.working_set, comma).into(),
            private_bytes: megabytes(sample.private_bytes, comma).into(),
            // Empty until two samples exist; the page shows a translated placeholder.
            cpu: cpu
                .map(|c| format!("{} %", one_decimal(c, comma)))
                .unwrap_or_default()
                .into(),
            threads: sample
                .threads
                .map_or_else(|| "—".to_owned(), |n| n.to_string())
                .into(),
            handles: sample.handles.to_string().into(),
        });
    }
}

/// "Mostrar a Dock em" picks and "Desempenho" becoming visible.
pub(crate) fn connect(window: &ControlCenterWindow, shared: &Rc<Shared>) {
    let settings = window.global::<Settings>();
    let weak = window.as_weak();
    let s = shared.clone();
    settings.on_monitor_picked(move |i| {
        let (Some(w), Some(target)) = (weak.upgrade(), s.live.target_for(i)) else {
            return;
        };
        s.live.sync_choice(&w, target);
        if s.config.borrow().monitors.target != target {
            s.config.borrow_mut().monitors.target = target;
            s.emit_change(&w);
        }
    });
    let weak = window.as_weak();
    let s = shared.clone();
    settings.on_perf_shown(move || {
        if let Some(w) = weak.upgrade() {
            let lang = s.config.borrow().language;
            LivePages::start_perf(&s, &w, lang);
        }
    });
}

/// "Desempenho" is the page on screen (not hidden behind search results).
pub(crate) fn perf_page_shown(window: &ControlCenterWindow) -> bool {
    let settings = window.global::<Settings>();
    settings.get_page() == PERFORMANCE_PAGE && settings.get_search_text().is_empty()
}

fn cores() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}

/// pt-BR writes "23,4"; English "23.4". `System` follows the language Slint picked.
fn decimal_comma(lang: Language) -> bool {
    match lang {
        Language::PtBr => true,
        Language::En => false,
        Language::System => super::super::SYSTEM_TRANSLATION
            .get()
            .is_none_or(|c| c.is_empty()),
    }
}

/// 0 = "Monitor principal", i + 1 = `rows[i]`, -1 = the chosen monitor is not connected
/// (the Dock is on the primary meanwhile), -2 = "Todos os monitores".
pub fn monitor_choice(target: MonitorTarget, rows: &[MonitorRow]) -> i32 {
    match target {
        MonitorTarget::All => ALL_MONITORS,
        MonitorTarget::Primary => 0,
        MonitorTarget::Monitor(id) => rows
            .iter()
            .position(|r| r.id == id)
            .map_or(-1, |i| i as i32 + 1),
    }
}

pub fn target_for_choice(choice: i32, rows: &[MonitorRow]) -> Option<MonitorTarget> {
    match choice {
        ALL_MONITORS => Some(MonitorTarget::All),
        0 => Some(MonitorTarget::Primary),
        i => usize::try_from(i - 1)
            .ok()
            .and_then(|i| rows.get(i))
            .map(|r| MonitorTarget::Monitor(r.id)),
    }
}

/// Share of the whole machine (all logical processors), as Task Manager shows it.
pub fn cpu_percent(cpu: Duration, wall: Duration, cores: usize) -> Option<f64> {
    if wall.is_zero() || cores == 0 {
        return None;
    }
    let pct = cpu.as_secs_f64() / (wall.as_secs_f64() * cores as f64) * 100.0;
    Some(pct.clamp(0.0, 100.0))
}

/// Bytes as MB (1024², like Task Manager) with one decimal.
pub fn megabytes(bytes: u64, comma: bool) -> String {
    format!(
        "{} MB",
        one_decimal(bytes as f64 / (1024.0 * 1024.0), comma)
    )
}

fn one_decimal(v: f64, comma: bool) -> String {
    let s = format!("{v:.1}");
    if comma { s.replace('.', ",") } else { s }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: u64) -> MonitorRow {
        MonitorRow {
            id,
            name: String::new(),
            width: 1920,
            height: 1080,
            scale_percent: 100,
            primary: id == 1,
        }
    }

    #[test]
    fn monitor_choice_round_trips_and_flags_missing() {
        let rows = [row(1), row(2)];
        assert_eq!(monitor_choice(MonitorTarget::Primary, &rows), 0);
        assert_eq!(monitor_choice(MonitorTarget::Monitor(2), &rows), 2);
        assert_eq!(monitor_choice(MonitorTarget::Monitor(9), &rows), -1);
        for i in -2..=2 {
            if i == -1 {
                continue;
            }
            let t = target_for_choice(i, &rows).unwrap();
            assert_eq!(monitor_choice(t, &rows), i);
        }
        assert_eq!(target_for_choice(3, &rows), None);
        assert_eq!(target_for_choice(-1, &rows), None);
    }

    #[test]
    fn cpu_is_share_of_all_cores() {
        let s = Duration::from_secs;
        assert_eq!(cpu_percent(s(1), s(1), 4), Some(25.0));
        assert_eq!(cpu_percent(Duration::ZERO, s(3), 8), Some(0.0));
        assert_eq!(cpu_percent(s(1), Duration::ZERO, 4), None);
        assert_eq!(cpu_percent(s(9), s(1), 4), Some(100.0));
    }

    #[test]
    fn numbers_follow_the_language() {
        assert_eq!(megabytes(24 * 1024 * 1024 + 400 * 1024, true), "24,4 MB");
        assert_eq!(megabytes(24 * 1024 * 1024 + 400 * 1024, false), "24.4 MB");
        assert_eq!(one_decimal(0.04, true), "0,0");
    }
}
