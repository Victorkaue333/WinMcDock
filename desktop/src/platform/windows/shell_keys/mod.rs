//! Start, Search, Task View and the hidden-icons flyout through `SendInput` (PoC-08): the same
//! keys the user would press (Win, Win+S, Win+Tab; Win+B then Enter). Documented API, but the shell's reaction is not a contract; it is
//! subject to UIPI (no effect over an elevated foreground window). Never call it in tests.

use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VIRTUAL_KEY, VK_A, VK_B, VK_CONTROL, VK_LWIN, VK_RETURN, VK_S, VK_SPACE, VK_TAB, VK_V,
};

use std::cell::RefCell;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, DispatchMessageW, EVENT_OBJECT_HIDE, EVENT_OBJECT_LOCATIONCHANGE,
    EVENT_OBJECT_SHOW, EVENT_SYSTEM_FOREGROUND, FindWindowW, GetClassNameW, GetForegroundWindow,
    GetWindowRect, IsWindowVisible, MSG, MsgWaitForMultipleObjects, OBJID_WINDOW, PM_REMOVE,
    PeekMessageW, QS_ALLINPUT, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
    SetWindowPos, ShowWindow, TranslateMessage, WINEVENT_OUTOFCONTEXT,
};
use windows::core::w;

use super::taskbar::{self, FlyoutHold};
use super::window_manager::last_os_error;
use crate::platform::PlatformResult;

/// A shell surface opened by its keyboard shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellSurface {
    Start,
    Search,
    TaskView,
    /// Quick settings opened at the sound output picker (Win+Ctrl+V).
    SoundOutput,
    /// Quick settings (Win+A).
    QuickSettings,
    /// Next input language/keyboard, with the switcher shown (Win+Space).
    InputSwitcher,
    /// Win+B focuses the notification area (its first element is the "Mostrar ícones
    /// ocultos" chevron); Enter opens the flyout, sent only once the taskbar has the focus. A
    /// hidden native taskbar is shown (without activation) from Win+B until the flyout takes
    /// the focus, then hidden again.
    TrayOverflow,
}

impl ShellSurface {
    /// Chords pressed one after the other.
    fn chords(self) -> &'static [&'static [VIRTUAL_KEY]] {
        match self {
            Self::Start => &[&[VK_LWIN]],
            Self::Search => &[&[VK_LWIN, VK_S]],
            Self::TaskView => &[&[VK_LWIN, VK_TAB]],
            Self::TrayOverflow => &[&[VK_LWIN, VK_B], &[VK_RETURN]],
            Self::SoundOutput => &[&[VK_LWIN, VK_CONTROL, VK_V]],
            Self::QuickSettings => &[&[VK_LWIN, VK_A]],
            Self::InputSwitcher => &[&[VK_LWIN, VK_SPACE]],
        }
    }

    /// Window class the surface takes the foreground with, for flyouts anchored to the
    /// taskbar. `None`: no flyout to wait for.
    fn flyout_class(self) -> Option<&'static str> {
        match self {
            Self::TrayOverflow => Some("TopLevelWindowForOverflowXamlIsland"),
            Self::SoundOutput | Self::QuickSettings => Some("ControlCenterWindow"),
            Self::Start | Self::Search | Self::TaskView | Self::InputSwitcher => None,
        }
    }
}

/// Time for the shell to move keyboard focus between chords (Win+B, then Enter).
const CHORD_GAP: Duration = Duration::from_millis(250);

/// Presses `keys` in order, then releases them in reverse order.
fn chord(keys: &[VIRTUAL_KEY]) -> Vec<INPUT> {
    let key = |vk: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                dwFlags: flags,
                ..Default::default()
            },
        },
    };
    keys.iter()
        .map(|&vk| key(vk, KEYBD_EVENT_FLAGS(0)))
        .chain(keys.iter().rev().map(|&vk| key(vk, KEYEVENTF_KEYUP)))
        .collect()
}

/// Opens `surface` by injecting its shortcut. Multi-chord surfaces pause between chords so
/// the shell has moved focus before the next key; they block for that pause (use a worker).
pub fn open(surface: ShellSurface) -> PlatformResult<()> {
    open_flyout(surface).map(|_| ())
}

/// Where a flyout should sit, in screen pixels: centered on `center_x`, its bottom edge at
/// `bottom` (already including the gap above the Dock).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlyoutAnchor {
    pub center_x: i32,
    pub bottom: i32,
}

/// Like `open`; for a flyout also reports whether it took the foreground. A hidden native
/// taskbar is shown (without activation) only until the flyout has the focus. The call follows
/// the flyout for its lifetime (at most `TRAY_WAIT_MAX`; use a worker).
pub fn open_flyout(surface: ShellSurface) -> PlatformResult<bool> {
    open_flyout_at(surface, None)
}

/// `open_flyout`, moving the flyout above `anchor` (our own button) instead of the native
/// taskbar's spot, when Windows lets it be moved.
pub fn open_flyout_at(surface: ShellSurface, anchor: Option<FlyoutAnchor>) -> PlatformResult<bool> {
    let Some(class) = surface.flyout_class() else {
        return send(surface.chords()).map(|()| true);
    };
    // Only Win+B needs the taskbar; Quick Settings flyouts open without it.
    let needs_bar = surface == ShellSurface::TrayOverflow;
    let hold = needs_bar.then(FlyoutHold::start);
    let bar = if needs_bar {
        reveal_hidden_taskbar()
    } else {
        None
    };
    let opened = watch_flyout(class, anchor, bar, hold, surface.chords());
    // Every exit (flyout closed, timeouts, keys refused) hides again.
    taskbar::flyout_done(bar);
    opened
}

/// Explorer's primary taskbar window class (an Explorer internal, looked up on every use).
const TASKBAR_CLASS: &str = "Shell_TrayWnd";

/// The primary taskbar, shown without activation if it is hidden (the Dock's "barra
/// principal" mode hides it; its auto-hide state is left as is). `Some` only if it was hidden.
fn reveal_hidden_taskbar() -> Option<HWND> {
    // SAFETY: read-only lookups and a show request on the shell's own taskbar window.
    unsafe {
        let bar = FindWindowW(w!("Shell_TrayWnd"), None).ok()?;
        if IsWindowVisible(bar).as_bool() {
            return None;
        }
        let _ = ShowWindow(bar, SW_SHOWNOACTIVATE);
        Some(bar)
    }
}

/// State of one flyout watch, read by the WinEvent callback on this same thread.
struct Watch {
    class: &'static str,
    anchor: Option<FlyoutAnchor>,
    seen: bool,
    gone: bool,
    /// The taskbar we revealed, until it is hidden again.
    bar: Option<HWND>,
    /// The taskbar took the foreground (Win+B landed): the next keys may go.
    tray_focused: bool,
    /// Keeps the taskbar shown until the flyout has the focus.
    hold: Option<FlyoutHold>,
}

/// What one WinEvent asks of the watch.
#[derive(Debug, Default, PartialEq, Eq)]
struct Step {
    place: bool,
    hide_bar: Option<HWND>,
    /// The flyout has the focus: drop the hold on the taskbar.
    release: bool,
}

impl Watch {
    fn on_event(&mut self, event: u32, class: &str) -> Step {
        let is_flyout = class == self.class;
        match event {
            EVENT_SYSTEM_FOREGROUND if !is_flyout => {
                self.tray_focused |= class == TASKBAR_CLASS;
                self.gone |= self.seen;
            }
            EVENT_OBJECT_HIDE if is_flyout => self.gone |= self.seen,
            EVENT_SYSTEM_FOREGROUND | EVENT_OBJECT_SHOW | EVENT_OBJECT_LOCATIONCHANGE
                if is_flyout =>
            {
                self.seen |= event != EVENT_OBJECT_LOCATIONCHANGE;
                // With the focus on the flyout the taskbar has done its job. Hiding it at
                // EVENT_OBJECT_SHOW instead closes the flyout (measured 17/dez/2026).
                let up = event == EVENT_SYSTEM_FOREGROUND;
                return Step {
                    place: self.anchor.is_some(),
                    hide_bar: if up { self.bar.take() } else { None },
                    release: up,
                };
            }
            _ => {}
        }
        Step::default()
    }
}

thread_local! {
    static WATCH: RefCell<Option<Watch>> = const { RefCell::new(None) };
}

/// Follows the flyout of `class` with out-of-context WinEvents (show, move, hide, foreground):
/// moves it above `anchor` as soon as it shows (and again if Explorer moves it back), hides
/// the revealed taskbar `bar` once the flyout is up, and returns once the flyout has closed or
/// lost the foreground. False if it never appeared within `APPEAR_MAX`. Runs only after a
/// click, for at most `TRAY_WAIT_MAX`.
fn watch_flyout(
    class: &'static str,
    anchor: Option<FlyoutAnchor>,
    bar: Option<HWND>,
    hold: Option<FlyoutHold>,
    chords: &[&[VIRTUAL_KEY]],
) -> PlatformResult<bool> {
    const APPEAR_MAX: Duration = Duration::from_secs(3);
    // Win+B normally lands in a few ms; without the taskbar focus the rest (Enter) would go
    // to the user's window, so it is not sent at all.
    const FOCUS_MAX: Duration = Duration::from_secs(1);
    const FOCUS_SETTLE: Duration = Duration::from_millis(60);
    WATCH.with_borrow_mut(|w| {
        *w = Some(Watch {
            class,
            anchor,
            seen: false,
            gone: false,
            bar,
            hold,
            // Already focused: Win+B raises no foreground event then.
            // SAFETY: read-only query of the foreground window.
            tray_focused: class_of(unsafe { GetForegroundWindow() }) == TASKBAR_CLASS,
        })
    });
    let hooks: Vec<HWINEVENTHOOK> = [
        (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
        (EVENT_OBJECT_SHOW, EVENT_OBJECT_LOCATIONCHANGE),
    ]
    .into_iter()
    // SAFETY: out-of-context hooks; the callback runs on this thread while it pumps messages
    // below, and both hooks are removed on this thread before returning.
    .map(|(min, max)| unsafe {
        SetWinEventHook(
            min,
            max,
            None,
            Some(flyout_event),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        )
    })
    .filter(|h| !h.is_invalid())
    .collect();
    // Hooks first: Win+B's focus change must not happen before we listen.
    let (first, rest) = chords.split_at(chords.len().min(1));
    let sent = send(first);
    let start = Instant::now();
    let mut msg = MSG::default();
    let mut rest_sent = rest.is_empty();
    while sent.is_ok() {
        let (seen, gone, focused) = WATCH.with_borrow(|w| {
            w.as_ref()
                .map_or((false, true, false), |w| (w.seen, w.gone, w.tray_focused))
        });
        let waited = start.elapsed();
        if !rest_sent && focused {
            rest_sent = true;
            // The chevron takes the keyboard focus a moment after the taskbar window does.
            std::thread::sleep(FOCUS_SETTLE);
            if let Err(e) = send(rest) {
                tracing::warn!(error = %e, "flyout keys failed");
                break;
            }
        }
        if gone
            || waited > TRAY_WAIT_MAX
            || (!rest_sent && waited > FOCUS_MAX)
            || (!seen && waited > APPEAR_MAX)
        {
            break;
        }
        // SAFETY: plain wait and message pump on this thread; `msg` outlives the calls.
        unsafe {
            MsgWaitForMultipleObjects(None, false, 250, QS_ALLINPUT);
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
    for h in hooks {
        // SAFETY: a hook installed above on this thread.
        let _ = unsafe { UnhookWinEvent(h) };
    }
    let seen = WATCH.with_borrow_mut(|w| w.take()).is_some_and(|w| w.seen);
    sent.map(|()| seen)
}

unsafe extern "system" fn flyout_event(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _thread: u32,
    _time: u32,
) {
    if id_object != OBJID_WINDOW.0 || id_child != CHILDID_SELF as i32 || hwnd.is_invalid() {
        return;
    }
    WATCH.with_borrow_mut(|w| {
        let Some(w) = w else { return };
        let step = w.on_event(event, &class_of(hwnd));
        if step.release {
            w.hold = None;
            // Also hides a taskbar that was already shown before the click.
            taskbar::flyout_done(step.hide_bar);
        }
        if let (true, Some(a)) = (step.place, w.anchor) {
            place(hwnd, a);
        }
    });
}

/// Moves the flyout so it is centered on the anchor and ends at its bottom, inside the
/// monitor's work area. Only moves when it is elsewhere, so its own move event is a no-op.
fn place(hwnd: HWND, a: FlyoutAnchor) {
    let mut r = RECT::default();
    // SAFETY: read-only queries on a live window/monitor; out structs are valid and sized.
    let work = unsafe {
        if GetWindowRect(hwnd, &mut r).is_err() {
            return;
        }
        let mon = MonitorFromPoint(
            POINT {
                x: a.center_x,
                y: a.bottom,
            },
            MONITOR_DEFAULTTONEAREST,
        );
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(mon, &mut mi).as_bool() {
            return;
        }
        mi.rcMonitor
    };
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    let x = (a.center_x - w / 2).clamp(work.left, (work.right - w).max(work.left));
    let y = (a.bottom - h).max(work.top);
    if (x, y) == (r.left, r.top) {
        return;
    }
    // SAFETY: documented move of a window, no size/z-order/activation change.
    let moved = unsafe {
        SetWindowPos(
            hwnd,
            None,
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER,
        )
    };
    if let Err(e) = moved {
        tracing::info!(error = %e, "flyout left where Windows put it");
    }
}

fn class_of(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    // SAFETY: read-only query; the buffer is valid for its whole length.
    let len = unsafe { GetClassNameW(hwnd, &mut buf) };
    String::from_utf16_lossy(&buf[..len.max(0) as usize])
}

const TRAY_WAIT_MAX: Duration = Duration::from_secs(30);

fn send(chords: &[&[VIRTUAL_KEY]]) -> PlatformResult<()> {
    for (i, keys) in chords.iter().enumerate() {
        if i > 0 {
            std::thread::sleep(CHORD_GAP);
        }
        let inputs = chord(keys);
        // SAFETY: `inputs` is a valid slice of fully initialized keyboard INPUTs; the size
        // argument is the size of one element, as the API requires.
        let sent = unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
        if sent as usize != inputs.len() {
            return Err(last_os_error("SendInput"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decoded(inputs: &[INPUT]) -> Vec<(u16, bool)> {
        inputs
            .iter()
            .map(|i| {
                // SAFETY: every INPUT built by `chord` is a keyboard input.
                let ki = unsafe { i.Anonymous.ki };
                (ki.wVk.0, ki.dwFlags.contains(KEYEVENTF_KEYUP))
            })
            .collect()
    }

    #[test]
    #[ignore = "opens the real tray flyout (and reveals a hidden taskbar); manual check only"]
    fn opens_the_tray_flyout() {
        // Anchor "x,bottom" in screen px (default: a 1080p screen, above a Dock at the bottom).
        let (center_x, bottom) = std::env::var("WINMCDOCK_TEST_ANCHOR")
            .ok()
            .and_then(|v| {
                let (x, y) = v.split_once(',')?;
                Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
            })
            .unwrap_or((700, 980));
        let anchor = FlyoutAnchor { center_x, bottom };
        assert!(open_flyout_at(ShellSurface::TrayOverflow, Some(anchor)).unwrap());
    }

    fn watch(bar: Option<HWND>) -> Watch {
        Watch {
            class: "Flyout",
            anchor: Some(FlyoutAnchor {
                center_x: 0,
                bottom: 0,
            }),
            seen: false,
            gone: false,
            bar,
            tray_focused: false,
            hold: None,
        }
    }

    #[test]
    fn taskbar_focus_releases_the_next_keys_and_flyout_focus_hides_the_taskbar() {
        let bar = HWND(7 as _);
        let mut w = watch(Some(bar));
        // Some other window's focus change does not count as Win+B landing.
        assert_eq!(
            w.on_event(EVENT_SYSTEM_FOREGROUND, "Chrome"),
            Step::default()
        );
        assert!(!w.tray_focused);
        assert_eq!(
            w.on_event(EVENT_SYSTEM_FOREGROUND, TASKBAR_CLASS),
            Step::default()
        );
        assert!(w.tray_focused && !w.gone);
        // Shown but not focused yet: placed, the taskbar stays (hiding it closes the flyout).
        assert_eq!(
            w.on_event(EVENT_OBJECT_SHOW, "Flyout"),
            Step {
                place: true,
                hide_bar: None,
                release: false
            }
        );
        assert!(w.seen);
        // Focused: the taskbar is hidden and no longer held shown.
        assert_eq!(
            w.on_event(EVENT_SYSTEM_FOREGROUND, "Flyout"),
            Step {
                place: true,
                hide_bar: Some(bar),
                release: true
            }
        );
        // Hidden once only; later moves still re-place the flyout.
        assert_eq!(
            w.on_event(EVENT_OBJECT_LOCATIONCHANGE, "Flyout"),
            Step {
                place: true,
                hide_bar: None,
                release: false
            }
        );
        // Another window taking the foreground closes the watch.
        w.on_event(EVENT_SYSTEM_FOREGROUND, "Chrome");
        assert!(w.gone);
    }

    #[test]
    fn flyout_hide_ends_the_watch_only_after_it_was_seen() {
        let mut w = watch(None);
        w.on_event(EVENT_OBJECT_HIDE, "Flyout");
        assert!(!w.gone);
        w.on_event(EVENT_OBJECT_SHOW, "Flyout");
        w.on_event(EVENT_OBJECT_HIDE, "Flyout");
        assert!(w.gone);
    }

    #[test]
    fn chords_press_in_order_and_release_in_reverse() {
        assert_eq!(
            decoded(&chord(ShellSurface::TaskView.chords()[0])),
            [
                (VK_LWIN.0, false),
                (VK_TAB.0, false),
                (VK_TAB.0, true),
                (VK_LWIN.0, true)
            ]
        );
        assert_eq!(
            decoded(&chord(ShellSurface::Start.chords()[0])),
            [(VK_LWIN.0, false), (VK_LWIN.0, true)]
        );
        assert_eq!(chord(ShellSurface::Search.chords()[0]).len(), 4);
        let tray = ShellSurface::TrayOverflow.chords();
        assert_eq!(
            decoded(&chord(tray[1])),
            [(VK_RETURN.0, false), (VK_RETURN.0, true)]
        );
        assert_eq!(tray[0], [VK_LWIN, VK_B]);
        assert_eq!(
            ShellSurface::SoundOutput.chords(),
            [[VK_LWIN, VK_CONTROL, VK_V].as_slice()]
        );
        assert_eq!(
            ShellSurface::QuickSettings.chords(),
            [[VK_LWIN, VK_A].as_slice()]
        );
        assert_eq!(ShellSurface::InputSwitcher.flyout_class(), None);
        assert_eq!(
            ShellSurface::SoundOutput.flyout_class(),
            Some("ControlCenterWindow")
        );
    }
}
