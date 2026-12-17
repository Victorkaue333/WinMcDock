//! Installed input languages and the switch of the foreground window's language (language
//! panel, ADR-021). Documented user32/kernel32/shlwapi calls. [`languages`] activates each
//! layout on the calling thread to read its name: call it from a worker thread.

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Globalization::{GetLocaleInfoEx, LCIDToLocaleName};
use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ACTIVATE_KEYBOARD_LAYOUT_FLAGS, ActivateKeyboardLayout, GetKeyboardLayout,
    GetKeyboardLayoutList, GetKeyboardLayoutNameW, HKL,
};
use windows::Win32::UI::Shell::SHLoadIndirectString;
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowThreadProcessId, PostMessageW, WM_INPUTLANGCHANGEREQUEST,
};
use windows::core::PCWSTR;

use super::window_manager::os_error;
use crate::core::tray_panel::InputLanguage;
use crate::platform::PlatformResult;

const LOCALE_NAME_MAX_LENGTH: usize = 85;
/// `LOCALE_SLOCALIZEDDISPLAYNAME`: "Português (Brasil)" in the UI language.
const LOCALE_SLOCALIZEDDISPLAYNAME: u32 = 0x0000_0002;

/// The layouts in the user's input list, in Windows' order. `tag` carries the keyboard
/// layout's name when known ("Português (Brasil ABNT2)"), else the BCP-47 tag: two layouts
/// of one language must not look the same.
pub fn languages() -> Vec<InputLanguage> {
    // SAFETY: a `None` buffer asks for the count only.
    let n = unsafe { GetKeyboardLayoutList(None) };
    let mut list = vec![HKL::default(); n.max(0) as usize];
    // SAFETY: `list` has room for `n` handles.
    let got = unsafe { GetKeyboardLayoutList(Some(&mut list)) };
    list.truncate(got.max(0) as usize);
    // SAFETY: plain query of this thread's layout, restored below.
    let before = unsafe { GetKeyboardLayout(0) };
    let out = list
        .into_iter()
        .map(|hkl| {
            let tag = locale_tag(hkl);
            let name = display_name(&tag).unwrap_or_else(|| tag.clone());
            InputLanguage {
                hkl: hkl.0 as isize,
                name,
                tag: layout_name(hkl).unwrap_or(tag),
            }
        })
        .collect();
    // SAFETY: thread-scoped switch back to the layout this thread had.
    if let Err(e) = unsafe { ActivateKeyboardLayout(before, ACTIVATE_KEYBOARD_LAYOUT_FLAGS(0)) } {
        tracing::debug!(error = %e, "worker layout not restored");
    }
    out
}

/// Localized keyboard layout name from its KLID's registry entry. The KLID is only readable
/// for the active layout, so the layout is activated on this (worker) thread first.
fn layout_name(hkl: HKL) -> Option<String> {
    let mut klid = [0u16; 9];
    // SAFETY: thread-scoped activation (no KLF_SETFORPROCESS); `klid` has the fixed size.
    unsafe {
        ActivateKeyboardLayout(hkl, ACTIVATE_KEYBOARD_LAYOUT_FLAGS(0)).ok()?;
        GetKeyboardLayoutNameW(&mut klid).ok()?;
    }
    let klid = String::from_utf16_lossy(&klid[..8]);
    let key: Vec<u16> = format!(r"SYSTEM\CurrentControlSet\Control\Keyboard Layouts\{klid}")
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let read = |value: PCWSTR| -> Option<Vec<u16>> {
        let mut buf = [0u16; 260];
        let mut len = size_of_val(&buf) as u32;
        // SAFETY: `buf`/`len` describe a writable buffer; NUL-terminated key and value names.
        let rc = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                PCWSTR(key.as_ptr()),
                value,
                RRF_RT_REG_SZ,
                None,
                Some(buf.as_mut_ptr().cast()),
                Some(&mut len),
            )
        };
        rc.is_ok().then(|| buf.to_vec())
    };
    if let Some(indirect) = read(windows::core::w!("Layout Display Name")) {
        let mut out = [0u16; 260];
        // SAFETY: `indirect` is NUL-terminated (RegGetValueW guarantees it); `out` writable.
        if unsafe { SHLoadIndirectString(PCWSTR(indirect.as_ptr()), &mut out, None) }.is_ok() {
            let s = until_nul(&out);
            if !s.is_empty() {
                return Some(s);
            }
        }
    }
    read(windows::core::w!("Layout Text"))
        .map(|b| until_nul(&b))
        .filter(|s| !s.is_empty())
}

fn until_nul(buf: &[u16]) -> String {
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..n])
}

/// Layout of the thread that owns `foreground` (0 = this thread).
pub fn current(foreground: isize) -> isize {
    let hwnd = HWND(foreground as *mut _);
    // SAFETY: a stale handle yields thread 0, which reads this thread's layout.
    let tid = unsafe { GetWindowThreadProcessId(hwnd, None) };
    // SAFETY: plain query by thread id.
    unsafe { GetKeyboardLayout(tid) }.0 as isize
}

/// Asks `foreground` to switch to `hkl`, as the Windows switcher does. Apps may refuse.
pub fn switch(foreground: isize, hkl: isize) -> PlatformResult<()> {
    // SAFETY: posting to any window is allowed; a stale handle just fails.
    unsafe {
        PostMessageW(
            Some(HWND(foreground as *mut _)),
            WM_INPUTLANGCHANGEREQUEST,
            WPARAM(0),
            LPARAM(hkl),
        )
    }
    .map_err(|e| os_error("PostMessageW(WM_INPUTLANGCHANGEREQUEST)", &e))
}

/// BCP-47 tag of the layout's language (low word of the HKL).
fn locale_tag(hkl: HKL) -> String {
    let lang = (hkl.0 as usize & 0xFFFF) as u32;
    let mut buf = [0u16; LOCALE_NAME_MAX_LENGTH];
    // SAFETY: `buf` is a writable buffer of the documented maximum length.
    let len = unsafe { LCIDToLocaleName(lang, Some(&mut buf), 0) };
    utf16(&buf, len)
}

fn display_name(tag: &str) -> Option<String> {
    if tag.is_empty() {
        return None;
    }
    let wide: Vec<u16> = tag.encode_utf16().chain(Some(0)).collect();
    let mut buf = [0u16; 128];
    // SAFETY: `wide` is NUL-terminated and outlives the call; `buf` is writable.
    let len = unsafe {
        GetLocaleInfoEx(
            PCWSTR(wide.as_ptr()),
            LOCALE_SLOCALIZEDDISPLAYNAME,
            Some(&mut buf),
        )
    };
    Some(utf16(&buf, len)).filter(|s| !s.is_empty())
}

/// `len` counts the terminating NUL; 0 means failure.
fn utf16(buf: &[u16], len: i32) -> String {
    let n = (len.max(1) as usize - 1).min(buf.len());
    String::from_utf16_lossy(&buf[..n])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Read-only: lists this PC's input languages and the current one.
    #[test]
    #[ignore = "reads this PC's devices; run with --ignored"]
    fn lists_installed_languages() {
        let fg = super::super::tray_panel_window::foreground_window();
        let before = current(fg);
        let langs = languages();
        assert_eq!(
            current(fg),
            before,
            "the foreground's layout must not change"
        );
        assert!(!langs.is_empty(), "a session always has one layout");
        assert!(langs.iter().all(|l| !l.name.is_empty()));
        for l in &langs {
            println!("{:#010x} {} ({})", l.hkl, l.name, l.tag);
        }
        println!("current: {:#010x}", current(0));
    }
}
