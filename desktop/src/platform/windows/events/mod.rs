//! Platform thread with its own message loop: WinEvent hooks, shell hook and `TaskbarCreated` turned into `PlatformEvent`s (ADR-012).
//!
//! The thread owns a hidden top-level window. It is not message-only (`HWND_MESSAGE`) on
//! purpose: message-only windows miss broadcasts (`TaskbarCreated`, `WM_SETTINGCHANGE`,
//! `WM_DISPLAYCHANGE`, `WM_POWERBROADCAST`) and are invisible to `FindWindowW`, which the
//! second instance uses to reach the first one.

use std::cell::RefCell;
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;

use tracing::{debug, error, warn};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    EVENT_OBJECT_CLOAKED, EVENT_OBJECT_CREATE, EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE,
    EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_SHOW, EVENT_OBJECT_UNCLOAKED, EVENT_SYSTEM_FOREGROUND,
    EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART, GetForegroundWindow, GetMessageW, MSG,
    OBJID_WINDOW, PBT_APMRESUMEAUTOMATIC, PostMessageW, PostQuitMessage, RegisterClassW,
    RegisterWindowMessageW, TranslateMessage, WINDOW_STYLE, WINEVENT_OUTOFCONTEXT, WM_APP,
    WM_DESTROY, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_POWERBROADCAST, WM_SETTINGCHANGE, WM_TIMER,
    WNDCLASSW, WS_EX_TOOLWINDOW,
};
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};
use windows::core::{PCWSTR, w};

use super::recycle_bin;
use super::tray::{
    MenuEntry, Tray, TrayAction, TrayMenuState, WM_TRAY, on_tray_message, show_context_menu,
};
use super::window_manager::{
    ComApartment, app_windows, last_os_error, os_error, own_pid, window_id, window_info,
};
use crate::core::{Command, PlatformEvent, RunningApp, WindowId, WindowInfo};
use crate::platform::{PlatformError, PlatformResult};

/// Class of the platform window; `instance` finds the running dock by it.
pub(super) const WINDOW_CLASS: PCWSTR = w!("WinMcDock.PlatformWindow");
/// Registered message a second instance posts to ask the first one to open the Control Center.
pub(super) const ACTIVATE_MESSAGE: PCWSTR = w!("WinMcDock.ActivateInstance");

const WM_PLATFORM_COMMAND: u32 = WM_APP + 1;
const WM_PLATFORM_SHUTDOWN: u32 = WM_APP + 2;
/// Shell change notification inside the Recycle Bin (parameters not read).
const WM_RECYCLE_BIN_CHANGED: u32 = WM_APP + 3;
/// Result of a Recycle Bin query: wParam 1 = full, 0 = empty.
const WM_RECYCLE_BIN_STATE: u32 = WM_APP + 4;
/// Debounce of Recycle Bin notifications (a delete fires several).
const RECYCLE_TIMER: usize = 1;
const RECYCLE_DEBOUNCE_MS: u32 = 300;

/// Event ranges hooked out of context. Cloak events matter: UWP and virtual-desktop windows
/// become app windows by being uncloaked, not shown.
const HOOK_RANGES: [(u32, u32); 5] = [
    (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
    (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
    (EVENT_OBJECT_CREATE, EVENT_OBJECT_HIDE),
    (EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_NAMECHANGE),
    (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
];

/// Hooks currently installed by any platform thread of this process (leak check in tests).
static LIVE_HOOKS: AtomicUsize = AtomicUsize::new(0);

/// Requests executed on the platform thread.
#[derive(Debug, Clone, PartialEq)]
pub enum PlatformCommand {
    /// Shows the tray icon, or updates the state its menu reflects.
    SetTray(TrayMenuState),
    /// Dock context menu at screen (`x`, `y`); the pick comes back as
    /// `TrayAction::ContextMenuPick`.
    ShowMenu {
        x: i32,
        y: i32,
        entries: Vec<MenuEntry>,
    },
}

/// Handle to the running platform thread. Dropping it shuts the thread down.
pub struct PlatformThread {
    hwnd: usize,
    commands: Sender<PlatformCommand>,
    join: Option<JoinHandle<()>>,
}

impl PlatformThread {
    pub fn post_command(&self, command: PlatformCommand) -> PlatformResult<()> {
        self.commands
            .send(command)
            .map_err(|_| PlatformError::Unavailable {
                feature: "platform thread",
            })?;
        post(self.hwnd, WM_PLATFORM_COMMAND)
    }

    /// Removes hooks and tray icon, ends the loop and joins the thread.
    pub fn shutdown(mut self) -> PlatformResult<()> {
        self.stop()
    }

    fn stop(&mut self) -> PlatformResult<()> {
        let Some(join) = self.join.take() else {
            return Ok(());
        };
        post(self.hwnd, WM_PLATFORM_SHUTDOWN)?;
        join.join().map_err(|_| PlatformError::Unavailable {
            feature: "platform thread (panicked)",
        })
    }
}

impl Drop for PlatformThread {
    fn drop(&mut self) {
        if let Err(e) = self.stop() {
            error!(error = %e, "platform thread did not stop cleanly");
        }
    }
}

fn post(hwnd: usize, msg: u32) -> PlatformResult<()> {
    // SAFETY: posts a parameterless private message to our own platform window.
    unsafe { PostMessageW(Some(HWND(hwnd as *mut _)), msg, WPARAM(0), LPARAM(0)) }
        .map_err(|e| os_error("PostMessageW", &e))
}

/// Starts the platform thread: hidden window, WinEvent hooks, initial `RunningSnapshot`.
/// `sink` gets every `PlatformEvent`; `on_action` gets tray picks and second-instance
/// activations. Both run on the platform thread and must not block.
pub fn spawn_platform_thread(
    sink: impl Fn(PlatformEvent) + Send + 'static,
    on_action: impl Fn(TrayAction) + Send + 'static,
) -> PlatformResult<PlatformThread> {
    spawn_with(own_pid(), Box::new(sink), Box::new(on_action))
}

type Sink = Box<dyn Fn(PlatformEvent) + Send>;
type ActionSink = Box<dyn Fn(TrayAction) + Send>;

/// `exclude_pid` is our own PID in production; tests pass 0 to see their own windows.
pub(super) fn spawn_with(
    exclude_pid: u32,
    sink: Sink,
    on_action: ActionSink,
) -> PlatformResult<PlatformThread> {
    let (ready_tx, ready_rx) = mpsc::channel();
    let (cmd_tx, cmd_rx) = mpsc::channel();
    let join = std::thread::Builder::new()
        .name("platform".into())
        .spawn(move || run(exclude_pid, sink, on_action, cmd_rx, ready_tx))?;
    match ready_rx.recv() {
        Ok(Ok(hwnd)) => Ok(PlatformThread {
            hwnd,
            commands: cmd_tx,
            join: Some(join),
        }),
        Ok(Err(e)) => {
            let _ = join.join();
            Err(e)
        }
        Err(_) => {
            let _ = join.join();
            Err(PlatformError::Unavailable {
                feature: "platform thread",
            })
        }
    }
}

struct Context {
    exclude_pid: u32,
    sink: Sink,
    on_action: ActionSink,
    commands: Receiver<PlatformCommand>,
    taskbar_created: u32,
    activate: u32,
}

thread_local! {
    // Callbacks (window proc, WinEvent proc) have no user pointer; everything lives on this thread.
    static CONTEXT: RefCell<Option<Context>> = const { RefCell::new(None) };
    static TRACKED: RefCell<HashSet<WindowId>> = RefCell::new(HashSet::new());
    static TRAY: RefCell<Option<Tray>> = const { RefCell::new(None) };
}

fn emit(event: PlatformEvent) {
    CONTEXT.with_borrow(|c| {
        if let Some(c) = c {
            (c.sink)(event);
        }
    });
}

fn emit_action(action: TrayAction) {
    CONTEXT.with_borrow(|c| {
        if let Some(c) = c {
            (c.on_action)(action);
        }
    });
}

fn exclude_pid() -> u32 {
    CONTEXT.with_borrow(|c| c.as_ref().map_or(0, |c| c.exclude_pid))
}

/// Groups windows by app, keeping the order in which each app first appears.
pub(super) fn group_running(windows: Vec<WindowInfo>) -> Vec<RunningApp> {
    let mut apps: Vec<RunningApp> = Vec::new();
    for w in windows {
        match apps.iter_mut().find(|a| a.app_id == w.app_id) {
            Some(app) => app.windows.push(w),
            None => apps.push(RunningApp {
                app_id: w.app_id.clone(),
                windows: vec![w],
            }),
        }
    }
    apps
}

/// Full enumeration: resets the tracked set and emits `RunningSnapshot`.
fn emit_snapshot() {
    match app_windows(exclude_pid()) {
        Ok(windows) => {
            TRACKED.with_borrow_mut(|t| *t = windows.iter().map(|w| w.id).collect());
            emit(PlatformEvent::RunningSnapshot(group_running(windows)));
        }
        Err(e) => error!(error = %e, "window enumeration failed"),
    }
}

/// Diff of one window against the tracked set.
#[derive(Debug, PartialEq)]
pub(super) enum Change {
    Created(WindowInfo),
    Changed(WindowInfo),
    Destroyed(WindowId),
    None,
}

pub(super) fn diff(
    id: WindowId,
    info: Option<WindowInfo>,
    tracked: &mut HashSet<WindowId>,
) -> Change {
    match (info, tracked.contains(&id)) {
        (Some(i), false) => {
            tracked.insert(id);
            Change::Created(i)
        }
        (Some(i), true) => Change::Changed(i),
        (None, true) => {
            tracked.remove(&id);
            Change::Destroyed(id)
        }
        (None, false) => Change::None,
    }
}

fn reconcile(hwnd: HWND, destroyed: bool) {
    let id = window_id(hwnd);
    let info = if destroyed {
        None
    } else {
        // SAFETY: read-only query.
        window_info(hwnd, exclude_pid(), unsafe { GetForegroundWindow() })
    };
    let change = TRACKED.with_borrow_mut(|t| diff(id, info, t));
    match change {
        Change::Created(i) => emit(PlatformEvent::WindowCreated(i)),
        Change::Changed(i) => emit(PlatformEvent::WindowChanged(i)),
        Change::Destroyed(id) => emit(PlatformEvent::WindowDestroyed(id)),
        Change::None => {}
    }
}

unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _thread: u32,
    _time: u32,
) {
    // Cheap filter first: name changes fire constantly for child objects.
    if id_object != OBJID_WINDOW.0 || id_child != CHILDID_SELF as i32 || hwnd.is_invalid() {
        return;
    }
    if event == EVENT_OBJECT_DESTROY {
        reconcile(hwnd, true);
        return;
    }
    if event == EVENT_OBJECT_SHOW {
        // "Barra principal" (ADR-020): Explorer re-shows its hidden taskbar on its own.
        super::taskbar::on_window_shown(hwnd);
    }
    if event == EVENT_OBJECT_NAMECHANGE
        && !TRACKED.with_borrow(|t| t.contains(&window_id(hwnd)))
        && !super::window_manager::traits_of(hwnd).is_some_and(|t| t.visible && !t.child)
    {
        return;
    }
    reconcile(hwnd, false);
    if event == EVENT_SYSTEM_FOREGROUND {
        let id = window_id(hwnd);
        let tracked = TRACKED.with_borrow(|t| t.contains(&id));
        emit(PlatformEvent::ForegroundChanged(tracked.then_some(id)));
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let (taskbar_created, activate) = CONTEXT.with_borrow(|c| {
        c.as_ref()
            .map_or((0, 0), |c| (c.taskbar_created, c.activate))
    });
    match msg {
        WM_PLATFORM_COMMAND => drain_commands(hwnd),
        WM_PLATFORM_SHUTDOWN => {
            // Icon first, while the window it points at still exists.
            TRAY.with_borrow_mut(|t| *t = None);
            // SAFETY: destroys our own window on its owning thread.
            if let Err(e) = unsafe { DestroyWindow(hwnd) } {
                error!(error = %e, "platform window could not be destroyed");
            }
        }
        // SAFETY: called on the thread that owns the message queue.
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        WM_DISPLAYCHANGE => emit(PlatformEvent::MonitorsChanged),
        WM_DPICHANGED => emit(PlatformEvent::DpiChanged {
            dpi: (wparam.0 & 0xffff) as u32,
        }),
        WM_SETTINGCHANGE => emit(PlatformEvent::SettingsChanged),
        WM_RECYCLE_BIN_CHANGED => {
            // SAFETY: (re)starts a timer of our own window; replaces a pending one.
            unsafe { SetTimer(Some(hwnd), RECYCLE_TIMER, RECYCLE_DEBOUNCE_MS, None) };
        }
        WM_TIMER if wparam.0 == RECYCLE_TIMER => {
            // SAFETY: stops the one-shot use of our own timer.
            let _ = unsafe { KillTimer(Some(hwnd), RECYCLE_TIMER) };
            query_recycle_bin(hwnd);
        }
        WM_RECYCLE_BIN_STATE => emit(PlatformEvent::RecycleBinChanged {
            full: wparam.0 != 0,
        }),
        WM_POWERBROADCAST => {
            if wparam.0 as u32 == PBT_APMRESUMEAUTOMATIC {
                emit(PlatformEvent::PowerResumed);
            }
            return LRESULT(1);
        }
        WM_TRAY => {
            // Copy the state out: the menu runs a modal loop that re-enters this procedure.
            let state = TRAY.with_borrow(|t| t.as_ref().map(|t| t.state));
            if let Some(action) = state.and_then(|s| on_tray_message(hwnd, wparam, lparam, s)) {
                emit_action(action);
            }
        }
        m if m != 0 && m == taskbar_created => {
            TRAY.with_borrow(|t| {
                if let Some(Err(e)) = t.as_ref().map(Tray::register) {
                    warn!(error = %e, "tray icon not restored after Explorer restart");
                }
            });
            emit(PlatformEvent::ExplorerRestarted);
            emit_snapshot();
        }
        m if m != 0 && m == activate => {
            emit_action(TrayAction::Command(Command::OpenControlCenter {
                control: None,
            }));
        }
        // SAFETY: default handling with the parameters we received.
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    LRESULT(0)
}

/// Reads the Recycle Bin state on a worker and posts it back to `hwnd`.
fn query_recycle_bin(hwnd: HWND) {
    let raw = hwnd.0 as usize;
    let spawned = std::thread::Builder::new()
        .name("recycle-bin".into())
        .spawn(move || match recycle_bin::is_full() {
            Ok(full) => {
                // SAFETY: posts a parameter-only message; a destroyed window just fails.
                let _ = unsafe {
                    PostMessageW(
                        Some(HWND(raw as *mut _)),
                        WM_RECYCLE_BIN_STATE,
                        WPARAM(usize::from(full)),
                        LPARAM(0),
                    )
                };
            }
            Err(e) => warn!(error = %e, "Recycle Bin state unreadable"),
        });
    if let Err(e) = spawned {
        warn!(error = %e, "Recycle Bin query not started");
    }
}

fn drain_commands(hwnd: HWND) {
    let pending: Vec<PlatformCommand> = CONTEXT.with_borrow(|c| {
        c.as_ref()
            .map(|c| c.commands.try_iter().collect())
            .unwrap_or_default()
    });
    for command in pending {
        match command {
            // Modal loop: no borrow is held here.
            PlatformCommand::ShowMenu { x, y, entries } => {
                let pick = show_context_menu(hwnd, x, y, &entries);
                emit_action(TrayAction::ContextMenuPick(pick));
            }
            PlatformCommand::SetTray(state) => TRAY.with_borrow_mut(|t| match t {
                Some(tray) => tray.state = state,
                None => match Tray::add(hwnd, state) {
                    Ok(tray) => *t = Some(tray),
                    Err(e) => warn!(error = %e, "tray icon unavailable"),
                },
            }),
        }
    }
}

fn create_window() -> PlatformResult<HWND> {
    // SAFETY: registers our class (re-registration in the same process fails harmlessly)
    // and creates a never-shown top-level window owned by this thread.
    unsafe {
        let instance = GetModuleHandleW(None).map_err(|e| os_error("GetModuleHandleW", &e))?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            lpszClassName: WINDOW_CLASS,
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            debug!("platform window class already registered");
        }
        CreateWindowExW(
            WS_EX_TOOLWINDOW,
            WINDOW_CLASS,
            PCWSTR::null(),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance.into()),
            None,
        )
        .map_err(|e| os_error("CreateWindowExW", &e))
    }
}

fn install_hooks() -> PlatformResult<Vec<HWINEVENTHOOK>> {
    let mut hooks = Vec::with_capacity(HOOK_RANGES.len());
    for (min, max) in HOOK_RANGES {
        // SAFETY: out-of-context hook; the callback runs on this thread's message loop and
        // is unhooked on this same thread before it exits.
        let hook = unsafe {
            SetWinEventHook(
                min,
                max,
                None,
                Some(win_event_proc),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            )
        };
        if hook.is_invalid() {
            uninstall_hooks(hooks);
            return Err(last_os_error("SetWinEventHook"));
        }
        LIVE_HOOKS.fetch_add(1, Ordering::SeqCst);
        hooks.push(hook);
    }
    Ok(hooks)
}

fn uninstall_hooks(hooks: Vec<HWINEVENTHOOK>) {
    for hook in hooks {
        // SAFETY: each hook was installed by this thread and is removed once.
        if unsafe { UnhookWinEvent(hook) }.as_bool() {
            LIVE_HOOKS.fetch_sub(1, Ordering::SeqCst);
        } else {
            error!("UnhookWinEvent failed");
        }
    }
}

fn run(
    exclude_pid: u32,
    sink: Sink,
    on_action: ActionSink,
    commands: Receiver<PlatformCommand>,
    ready: Sender<PlatformResult<usize>>,
) {
    let _com = ComApartment::enter();
    // SAFETY: registering a message name has no preconditions; 0 means failure and is never matched.
    let (taskbar_created, activate) = unsafe {
        (
            RegisterWindowMessageW(w!("TaskbarCreated")),
            RegisterWindowMessageW(ACTIVATE_MESSAGE),
        )
    };
    CONTEXT.with_borrow_mut(|c| {
        *c = Some(Context {
            exclude_pid,
            sink,
            on_action,
            commands,
            taskbar_created,
            activate,
        });
    });
    let started = create_window().and_then(|hwnd| install_hooks().map(|hooks| (hwnd, hooks)));
    let (hwnd, hooks) = match started {
        Ok(v) => v,
        Err(e) => {
            let _ = ready.send(Err(e));
            CONTEXT.with_borrow_mut(|c| *c = None);
            return;
        }
    };
    emit_snapshot();
    let recycle_watch = recycle_bin::Watch::register(hwnd, WM_RECYCLE_BIN_CHANGED)
        .inspect_err(|e| warn!(error = %e, "Recycle Bin changes not watched"))
        .ok();
    query_recycle_bin(hwnd);
    if ready.send(Ok(hwnd.0 as usize)).is_err() {
        // SAFETY: our own window, on its thread.
        let _ = unsafe { DestroyWindow(hwnd) };
    }

    let mut msg = MSG::default();
    // SAFETY: standard message loop of this thread; -1 (error) also ends it.
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 > 0 {
        // SAFETY: `msg` was filled by GetMessageW.
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    uninstall_hooks(hooks);
    drop(recycle_watch);
    TRAY.with_borrow_mut(|t| *t = None);
    TRACKED.with_borrow_mut(HashSet::clear);
    CONTEXT.with_borrow_mut(|c| *c = None);
    debug!(window = ?window_id(hwnd), "platform thread stopped");
}

/// Wall-clock time and date formatted with the user's locale (e.g. pt-BR `12:30`,
/// `16/12/2026`) and the delay until the next minute boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalClock {
    pub time: String,
    pub date: String,
    pub until_next_minute: std::time::Duration,
}

/// Reads the local time once and formats it with the user-default locale. Cheap; any thread.
pub fn local_clock() -> LocalClock {
    use windows::Win32::Globalization::{
        DATE_SHORTDATE, GetDateFormatEx, GetTimeFormatEx, TIME_NOSECONDS,
    };
    use windows::Win32::System::SystemInformation::GetLocalTime;

    // SAFETY: no arguments; returns the local time by value.
    let now = unsafe { GetLocalTime() };
    let mut buf = [0u16; 64];
    // SAFETY: null locale = user default; `now` and `buf` outlive the call, and the return
    // value (chars written incl. NUL, 0 on failure) bounds what we read.
    let n = unsafe {
        GetTimeFormatEx(
            PCWSTR::null(),
            TIME_NOSECONDS,
            Some(&now),
            PCWSTR::null(),
            Some(&mut buf),
        )
    };
    let time = String::from_utf16_lossy(&buf[..(n.max(1) - 1) as usize]);
    // SAFETY: as above; no explicit calendar.
    let n = unsafe {
        GetDateFormatEx(
            PCWSTR::null(),
            DATE_SHORTDATE,
            Some(&now),
            PCWSTR::null(),
            Some(&mut buf),
            PCWSTR::null(),
        )
    };
    let date = String::from_utf16_lossy(&buf[..(n.max(1) - 1) as usize]);
    let elapsed_ms = u64::from(now.wSecond.min(59)) * 1000 + u64::from(now.wMilliseconds.min(999));
    LocalClock {
        time,
        date,
        until_next_minute: std::time::Duration::from_millis(60_000 - elapsed_ms),
    }
}

#[cfg(test)]
impl PlatformThread {
    pub(super) fn raw_hwnd(&self) -> usize {
        self.hwnd
    }
}

#[cfg(test)]
pub(super) fn live_hooks() -> usize {
    LIVE_HOOKS.load(Ordering::SeqCst)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::AppId;
    use crate::platform::WindowManager;
    use crate::platform::windows::WindowsPlatform;
    use crate::platform::windows::window_manager::test_window::TestWindow;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    fn info(id: u64, app: &str) -> WindowInfo {
        WindowInfo {
            id: WindowId(id),
            app_id: AppId::from_executable_path(app),
            title: "t".into(),
            is_minimized: false,
            is_foreground: false,
            exe: None,
        }
    }

    #[test]
    fn diff_tracks_create_change_destroy() {
        let mut t = HashSet::new();
        assert_eq!(
            diff(WindowId(1), Some(info(1, "a.exe")), &mut t),
            Change::Created(info(1, "a.exe"))
        );
        assert_eq!(
            diff(WindowId(1), Some(info(1, "a.exe")), &mut t),
            Change::Changed(info(1, "a.exe"))
        );
        assert_eq!(
            diff(WindowId(1), None, &mut t),
            Change::Destroyed(WindowId(1))
        );
        assert_eq!(diff(WindowId(1), None, &mut t), Change::None);
        assert!(t.is_empty());
    }

    #[test]
    fn local_clock_is_formatted() {
        let c = local_clock();
        assert!(c.time.contains(':'), "{c:?}");
        assert!(c.date.chars().any(|ch| ch.is_ascii_digit()), "{c:?}");
        assert!(c.until_next_minute.as_millis() > 0 && c.until_next_minute.as_millis() <= 60_000);
    }

    #[test]
    fn group_running_keeps_first_seen_order() {
        let apps = group_running(vec![info(1, "b.exe"), info(2, "a.exe"), info(3, "b.exe")]);
        assert_eq!(apps.len(), 2);
        assert_eq!(apps[0].app_id, AppId::from_executable_path("b.exe"));
        assert_eq!(
            apps[0].windows.iter().map(|w| w.id.0).collect::<Vec<_>>(),
            [1, 3]
        );
        assert_eq!(apps[1].windows.len(), 1);
    }

    type Log = Arc<Mutex<Vec<(Instant, PlatformEvent)>>>;

    fn wait_for(
        log: &Log,
        timeout: Duration,
        f: impl Fn(&PlatformEvent) -> bool,
    ) -> Option<Instant> {
        let end = Instant::now() + timeout;
        while Instant::now() < end {
            if let Some((at, _)) = log.lock().unwrap().iter().find(|(_, e)| f(e)) {
                return Some(*at);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        None
    }

    /// Manual: run once with the other ignored tests, `--ignored --test-threads=1`.
    /// Own windows only (SW_SHOWNOACTIVATE), 6 repetitions.
    #[test]
    #[ignore = "touches the real desktop"]
    fn integration_events_latency_and_clean_shutdown() {
        let log: Log = Arc::default();
        let sink_log = log.clone();
        let thread = spawn_with(
            0,
            Box::new(move |e| sink_log.lock().unwrap().push((Instant::now(), e))),
            Box::new(|_| {}),
        )
        .unwrap();
        assert_eq!(live_hooks(), HOOK_RANGES.len());
        assert!(
            wait_for(&log, Duration::from_secs(5), |e| matches!(
                e,
                PlatformEvent::RunningSnapshot(_)
            ))
            .is_some()
        );

        let mut latencies = Vec::new();
        for i in 0..6 {
            let (win, shown_at) = TestWindow::spawn(&format!("WinMcDock events test {i}"));
            let id = WindowId(win.hwnd as u64);
            let created = wait_for(
                &log,
                Duration::from_secs(5),
                |e| matches!(e, PlatformEvent::WindowCreated(w) if w.id == id),
            )
            .expect("WindowCreated");
            latencies.push(created.saturating_duration_since(shown_at));
            WindowsPlatform.minimize(id).unwrap();
            assert!(
                wait_for(
                    &log,
                    Duration::from_secs(5),
                    |e| matches!(e, PlatformEvent::WindowChanged(w) if w.id == id && w.is_minimized)
                )
                .is_some()
            );
            WindowsPlatform.request_close(id).unwrap();
            win.thread.join().unwrap();
            assert!(
                wait_for(&log, Duration::from_secs(5), |e| *e
                    == PlatformEvent::WindowDestroyed(id))
                .is_some()
            );
        }
        latencies.sort();
        eprintln!(
            "WindowCreated latency over 6 runs: min {:?} median {:?} max {:?}",
            latencies[0], latencies[3], latencies[5]
        );

        // Explorer restart path, without a real restart: post the registered message to ourselves.
        let taskbar_created = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
        unsafe {
            PostMessageW(
                Some(HWND(thread.hwnd as *mut _)),
                taskbar_created,
                WPARAM(0),
                LPARAM(0),
            )
        }
        .unwrap();
        assert!(
            wait_for(&log, Duration::from_secs(5), |e| *e
                == PlatformEvent::ExplorerRestarted)
            .is_some()
        );

        let raw = thread.hwnd;
        thread.shutdown().unwrap();
        assert_eq!(live_hooks(), 0, "hooks leaked");
        assert!(
            !unsafe {
                windows::Win32::UI::WindowsAndMessaging::IsWindow(Some(HWND(raw as *mut _)))
            }
            .as_bool()
        );
    }
}
