//! Start, Search, Task View and the hidden-icons flyout through `SendInput` (PoC-08): the same
//! keys the user would press (Win, Win+S, Win+Tab; Win+B then Enter). Documented API, but the shell's reaction is not a contract; it is
//! subject to UIPI (no effect over an elevated foreground window). Never call it in tests.

use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VIRTUAL_KEY, VK_B, VK_LWIN, VK_RETURN, VK_S, VK_TAB,
};

use super::window_manager::last_os_error;
use crate::platform::PlatformResult;

/// A shell surface opened by its keyboard shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellSurface {
    Start,
    Search,
    TaskView,
    /// Win+B focuses the notification area (its first element is the "Mostrar ícones
    /// ocultos" chevron); Enter opens the flyout. Needs the native taskbar visible.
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
        }
    }
}

/// Time for the shell to move keyboard focus between chords (Win+B, then Enter).
const CHORD_GAP: std::time::Duration = std::time::Duration::from_millis(250);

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
    for (i, keys) in surface.chords().iter().enumerate() {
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
    }
}
