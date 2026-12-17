//! Own notification-area icon (`Shell_NotifyIconW`) and its native context menu.
//!
//! Lives on the platform thread's hidden window (`events`): the shell posts `WM_TRAY` there,
//! and `TaskbarCreated` re-adds the icon after an Explorer restart.

use std::sync::atomic::{AtomicUsize, Ordering};

use tracing::{debug, warn};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION,
    NIN_SELECT, NOTIFYICON_VERSION_4, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetForegroundWindow, GetSystemMetrics, HICON, HMENU,
    IDI_APPLICATION, IMAGE_ICON, IsWindowVisible, LR_SHARED, LoadIconW, LoadImageW,
    MENU_ITEM_FLAGS, MF_CHECKED, MF_GRAYED, MF_SEPARATOR, MF_STRING, PostMessageW, SM_CXSMICON,
    SM_CYSMICON, SetForegroundWindow, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    TrackPopupMenuEx, WM_APP, WM_CONTEXTMENU, WM_NULL,
};
use windows::core::{HSTRING, PCWSTR};

use super::window_manager::last_os_error;
use crate::core::Command;
use crate::platform::PlatformResult;

// pt-BR strings until the i18n module exists; keep them here so it can take them over.
const MENU_HEADER: &str = concat!("WinMcDock ", env!("CARGO_PKG_VERSION"));
const MENU_OPEN_SETTINGS: &str = "Abrir configurações";
const MENU_HIDE_DOCK: &str = "Ocultar Dock";
const MENU_SHOW_DOCK: &str = "Mostrar Dock";
const MENU_TOGGLE_THEME: &str = "Alternar tema";
const MENU_AUTOSTART: &str = "Iniciar com o sistema";
const MENU_CHECK_UPDATES: &str = "Verificar atualizações (indisponível)";
const MENU_ABOUT: &str = "Sobre o WinMcDock";
const MENU_QUIT: &str = "Desligar a WinMcDock (voltar à barra do Windows)";
const TOOLTIP: &str = "WinMcDock";

/// Callback message the shell posts to the platform window for icon events.
pub(super) const WM_TRAY: u32 = WM_APP + 10;
const ICON_UID: u32 = 1;
/// `NIN_SELECT | NINF_KEY` (shellapi.h); not exported by windows-rs.
const NIN_KEYSELECT: u32 = NIN_SELECT | 1;
/// Resource id of the app icon in `assets/windows/windock.rc`.
const ICON_RESOURCE_ID: u16 = 1;

/// State the menu reflects; the app pushes it with `PlatformCommand::SetTray`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrayMenuState {
    pub dock_visible: bool,
    pub autostart: bool,
}

/// What the user picked in the tray menu (or asked through a second instance).
/// Items without a `core::Command` yet are separate variants (contract change pending).
#[derive(Debug, Clone, PartialEq)]
pub enum TrayAction {
    Command(Command),
    ToggleTheme,
    SetAutostart(bool),
    ShowAbout,
    /// Result of a Dock context menu: index of the picked entry, `None` when dismissed.
    ContextMenuPick(Option<usize>),
}

/// One line of a Dock context menu: label, enabled and checked state; `None` is a separator.
pub type MenuEntry = Option<(String, bool, bool)>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    Header,
    OpenSettings,
    ToggleDock,
    ToggleTheme,
    Autostart,
    CheckUpdates,
    About,
    Quit,
}

const SEPARATOR: Option<Item> = None;
const LAYOUT: [Option<Item>; 11] = [
    Some(Item::Header),
    SEPARATOR,
    Some(Item::OpenSettings),
    Some(Item::ToggleDock),
    Some(Item::ToggleTheme),
    Some(Item::Autostart),
    SEPARATOR,
    Some(Item::CheckUpdates),
    Some(Item::About),
    SEPARATOR,
    Some(Item::Quit),
];

impl Item {
    fn id(self) -> usize {
        self as usize + 1
    }

    fn from_id(id: usize) -> Option<Self> {
        LAYOUT.iter().flatten().copied().find(|i| i.id() == id)
    }

    fn label(self, s: TrayMenuState) -> &'static str {
        match self {
            Item::Header => MENU_HEADER,
            Item::OpenSettings => MENU_OPEN_SETTINGS,
            Item::ToggleDock if s.dock_visible => MENU_HIDE_DOCK,
            Item::ToggleDock => MENU_SHOW_DOCK,
            Item::ToggleTheme => MENU_TOGGLE_THEME,
            Item::Autostart => MENU_AUTOSTART,
            Item::CheckUpdates => MENU_CHECK_UPDATES,
            Item::About => MENU_ABOUT,
            Item::Quit => MENU_QUIT,
        }
    }

    fn flags(self, s: TrayMenuState) -> MENU_ITEM_FLAGS {
        match self {
            Item::Header | Item::CheckUpdates => MF_STRING | MF_GRAYED,
            Item::Autostart if s.autostart => MF_STRING | MF_CHECKED,
            _ => MF_STRING,
        }
    }

    fn action(self, s: TrayMenuState) -> Option<TrayAction> {
        Some(match self {
            Item::Header | Item::CheckUpdates => return None,
            Item::OpenSettings => TrayAction::Command(Command::OpenControlCenter { control: None }),
            Item::ToggleDock => TrayAction::Command(Command::ToggleDockVisibility),
            Item::ToggleTheme => TrayAction::ToggleTheme,
            Item::Autostart => TrayAction::SetAutostart(!s.autostart),
            Item::About => TrayAction::ShowAbout,
            Item::Quit => TrayAction::Command(Command::Quit),
        })
    }
}

/// Window that owns the live icon, for the crash cleanup (which only gets a bare `fn()`).
static ICON_HWND: AtomicUsize = AtomicUsize::new(0);

fn icon_data(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: ICON_UID,
        ..Default::default()
    }
}

fn load_icon() -> HICON {
    // SAFETY: loads a shared icon (never destroyed by us) from our own module or the system.
    unsafe {
        let module = GetModuleHandleW(None).ok();
        let shared = module.and_then(|m| {
            LoadImageW(
                Some(m.into()),
                PCWSTR(ICON_RESOURCE_ID as usize as *const u16),
                IMAGE_ICON,
                GetSystemMetrics(SM_CXSMICON),
                GetSystemMetrics(SM_CYSMICON),
                LR_SHARED,
            )
            .ok()
        });
        match shared {
            Some(h) => HICON(h.0),
            None => {
                // Test binaries do not embed the .rc resources (build.rs links them into bins only).
                debug!("app icon resource missing, using the system icon");
                LoadIconW(None, IDI_APPLICATION).unwrap_or_default()
            }
        }
    }
}

/// The live tray icon. Removed on drop.
pub(super) struct Tray {
    hwnd: HWND,
    pub(super) state: TrayMenuState,
}

impl Tray {
    pub(super) fn add(hwnd: HWND, state: TrayMenuState) -> PlatformResult<Self> {
        let tray = Self { hwnd, state };
        tray.register()?;
        Ok(tray)
    }

    /// `NIM_ADD` + `NIM_SETVERSION`; also the recovery path after `TaskbarCreated`.
    pub(super) fn register(&self) -> PlatformResult<()> {
        let mut data = icon_data(self.hwnd);
        data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP;
        data.uCallbackMessage = WM_TRAY;
        data.hIcon = load_icon();
        let tip: Vec<u16> = TOOLTIP.encode_utf16().collect();
        data.szTip[..tip.len()].copy_from_slice(&tip);
        // SAFETY: `data` is fully initialized and only read during the calls.
        unsafe {
            // After an Explorer restart the old icon is gone; a stale one makes ADD fail, so
            // fall back to MODIFY.
            if !Shell_NotifyIconW(NIM_ADD, &data).as_bool()
                && !Shell_NotifyIconW(NIM_MODIFY, &data).as_bool()
            {
                return Err(last_os_error("Shell_NotifyIconW(NIM_ADD)"));
            }
            data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            if !Shell_NotifyIconW(NIM_SETVERSION, &data).as_bool() {
                warn!("tray icon kept the legacy callback version");
            }
        }
        ICON_HWND.store(self.hwnd.0 as usize, Ordering::SeqCst);
        Ok(())
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        delete_icon(self.hwnd);
    }
}

fn delete_icon(hwnd: HWND) {
    let data = icon_data(hwnd);
    // SAFETY: NIM_DELETE only reads hWnd/uID; deleting a missing icon just fails.
    if !unsafe { Shell_NotifyIconW(NIM_DELETE, &data) }.as_bool() {
        debug!("tray icon was already gone");
    }
    ICON_HWND.store(0, Ordering::SeqCst);
}

/// Removes the tray icon from any thread. Idempotent; for `diagnostics::register_crash_cleanup`.
pub fn remove_tray_icon_on_crash() {
    let raw = ICON_HWND.load(Ordering::SeqCst);
    if raw != 0 {
        delete_icon(HWND(raw as *mut _));
    }
}

/// Handles `WM_TRAY` (version 4 layout: event in LOWORD(lParam), anchor in wParam) and
/// returns what the user picked. Runs a modal menu loop: callers must not hold borrows.
pub(super) fn on_tray_message(
    hwnd: HWND,
    wparam: WPARAM,
    lparam: LPARAM,
    state: TrayMenuState,
) -> Option<TrayAction> {
    let event = (lparam.0 as u32) & 0xffff;
    if event != WM_CONTEXTMENU && event != NIN_SELECT && event != NIN_KEYSELECT {
        return None;
    }
    let x = (wparam.0 & 0xffff) as u16 as i16 as i32;
    let y = ((wparam.0 >> 16) & 0xffff) as u16 as i16 as i32;
    let picked = show_menu(hwnd, x, y, state)?;
    Item::from_id(picked)?.action(state)
}

fn build_menu(state: TrayMenuState) -> PlatformResult<HMENU> {
    // SAFETY: the menu is created here and destroyed by the caller; strings outlive each call.
    unsafe {
        let menu = CreatePopupMenu()
            .map_err(|e| super::window_manager::os_error("CreatePopupMenu", &e))?;
        for entry in LAYOUT {
            let result = match entry {
                None => AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null()),
                Some(item) => {
                    let label = HSTRING::from(item.label(state));
                    AppendMenuW(menu, item.flags(state), item.id(), &label)
                }
            };
            if let Err(e) = result {
                let _ = DestroyMenu(menu);
                return Err(super::window_manager::os_error("AppendMenuW", &e));
            }
        }
        Ok(menu)
    }
}

fn show_menu(hwnd: HWND, x: i32, y: i32, state: TrayMenuState) -> Option<usize> {
    let menu = match build_menu(state) {
        Ok(m) => m,
        Err(e) => {
            warn!(error = %e, "tray menu could not be built");
            return None;
        }
    };
    track(hwnd, menu, x, y)
}

/// Shows a Dock context menu at screen (`x`, `y`) and returns the picked entry index.
///
/// Trade-off: a popup menu only closes on an outside click when its owner is the foreground
/// window, so the (hidden) platform window takes the foreground while the menu is open; the
/// user's app loses activation for that time. Afterwards, if nothing else took the foreground,
/// it is handed back to the window that had it, so the Dock never keeps the focus.
pub(super) fn show_context_menu(
    hwnd: HWND,
    x: i32,
    y: i32,
    entries: &[MenuEntry],
) -> Option<usize> {
    // SAFETY: plain query.
    let before = unsafe { GetForegroundWindow() };
    // SAFETY: the menu is created and destroyed here (in `track`); labels outlive each call.
    let menu = unsafe {
        let menu = match CreatePopupMenu() {
            Ok(m) => m,
            Err(e) => {
                warn!(error = %e, "context menu could not be created");
                return None;
            }
        };
        for (i, entry) in entries.iter().enumerate() {
            let result = match entry {
                None => AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null()),
                Some((label, enabled, checked)) => {
                    let mut flags = MF_STRING;
                    if !*enabled {
                        flags |= MF_GRAYED;
                    }
                    if *checked {
                        flags |= MF_CHECKED;
                    }
                    AppendMenuW(menu, flags, i + 1, &HSTRING::from(label.as_str()))
                }
            };
            if let Err(e) = result {
                warn!(error = %e, "context menu entry not added");
            }
        }
        menu
    };
    let picked = track(hwnd, menu, x, y).map(|id| id - 1);
    // SAFETY: plain queries; handing the foreground back is allowed while we hold it.
    unsafe {
        // Not to a hidden window (the hidden taskbar would be shown again).
        if GetForegroundWindow() == hwnd
            && !before.is_invalid()
            && before != hwnd
            && IsWindowVisible(before).as_bool()
        {
            let _ = SetForegroundWindow(before);
        }
    }
    picked
}

/// Runs the modal menu loop and destroys `menu`. Returns the picked command id (> 0).
fn track(hwnd: HWND, menu: HMENU, x: i32, y: i32) -> Option<usize> {
    // SAFETY: documented tray-menu pattern: foreground our window so the menu closes on an
    // outside click, then WM_NULL so the next click works (KB135788).
    let picked = unsafe {
        let _ = SetForegroundWindow(hwnd);
        let id = TrackPopupMenuEx(
            menu,
            (TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON).0,
            x,
            y,
            hwnd,
            None,
        );
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        id.0
    };
    usize::try_from(picked).ok().filter(|&id| id != 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetMenuItemCount, GetMenuItemInfoW, GetMenuState, MENUITEMINFOW, MF_BYPOSITION, MIIM_STRING,
    };

    const SHOWN: TrayMenuState = TrayMenuState {
        dock_visible: true,
        autostart: false,
    };

    #[test]
    fn layout_ids_are_unique_and_resolve() {
        for item in LAYOUT.iter().flatten() {
            assert_eq!(Item::from_id(item.id()), Some(*item));
        }
        assert_eq!(Item::from_id(0), None);
        assert_eq!(Item::from_id(999), None);
    }

    #[test]
    fn labels_and_actions_follow_state() {
        let hidden = TrayMenuState {
            dock_visible: false,
            autostart: true,
        };
        assert_eq!(Item::ToggleDock.label(SHOWN), "Ocultar Dock");
        assert_eq!(Item::ToggleDock.label(hidden), "Mostrar Dock");
        assert_eq!(
            Item::Autostart.action(SHOWN),
            Some(TrayAction::SetAutostart(true))
        );
        assert_eq!(
            Item::Autostart.action(hidden),
            Some(TrayAction::SetAutostart(false))
        );
        assert_eq!(Item::Header.action(SHOWN), None);
        assert_eq!(Item::CheckUpdates.action(SHOWN), None);
        assert_eq!(
            Item::Quit.action(SHOWN),
            Some(TrayAction::Command(Command::Quit))
        );
        assert_eq!(
            Item::OpenSettings.action(SHOWN),
            Some(TrayAction::Command(Command::OpenControlCenter {
                control: None
            }))
        );
        assert!(MENU_HEADER.starts_with("WinMcDock 0."));
    }

    #[test]
    fn native_menu_has_layout_flags() {
        let state = TrayMenuState {
            dock_visible: true,
            autostart: true,
        };
        let menu = build_menu(state).unwrap();
        unsafe {
            assert_eq!(GetMenuItemCount(Some(menu)), LAYOUT.len() as i32);
            let flags = |pos: u32| GetMenuState(menu, pos, MF_BYPOSITION);
            assert_ne!(flags(0) & MF_GRAYED.0, 0, "header disabled");
            assert_ne!(flags(1) & MF_SEPARATOR.0, 0);
            assert_ne!(flags(5) & MF_CHECKED.0, 0, "autostart checked");
            assert_ne!(flags(7) & MF_GRAYED.0, 0, "updates disabled");
            let mut buf = [0u16; 64];
            let mut info = MENUITEMINFOW {
                cbSize: size_of::<MENUITEMINFOW>() as u32,
                fMask: MIIM_STRING,
                dwTypeData: windows::core::PWSTR(buf.as_mut_ptr()),
                cch: buf.len() as u32,
                ..Default::default()
            };
            GetMenuItemInfoW(menu, 7, true, &mut info).unwrap();
            assert_eq!(
                String::from_utf16_lossy(&buf[..info.cch as usize]),
                MENU_CHECK_UPDATES
            );
            DestroyMenu(menu).unwrap();
        }
    }

    /// Manual: run once with the other ignored tests. Adds the icon once and removes it once.
    #[test]
    #[ignore = "shows a real tray icon"]
    fn integration_tray_icon_add_restore_remove() {
        let thread =
            super::super::events::spawn_with(0, Box::new(|_| {}), Box::new(|_| {})).unwrap();
        let hwnd = HWND(thread.raw_hwnd() as *mut _);
        let ident = windows::Win32::UI::Shell::NOTIFYICONIDENTIFIER {
            cbSize: size_of::<windows::Win32::UI::Shell::NOTIFYICONIDENTIFIER>() as u32,
            hWnd: hwnd,
            uID: ICON_UID,
            ..Default::default()
        };
        let present =
            || unsafe { windows::Win32::UI::Shell::Shell_NotifyIconGetRect(&ident) }.is_ok();
        let wait = |want: bool| {
            let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
            while present() != want && std::time::Instant::now() < end {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            present() == want
        };
        assert!(!present(), "probe must fail before the icon exists");
        let delete = || unsafe { Shell_NotifyIconW(NIM_DELETE, &icon_data(hwnd)) }.as_bool();
        assert!(!delete(), "NIM_DELETE must fail before the icon exists");
        thread
            .post_command(super::super::events::PlatformCommand::SetTray(SHOWN))
            .unwrap();
        assert!(wait(true), "icon not added");
        // The thread records the owner right after NIM_ADD returns; give it a moment.
        std::thread::sleep(std::time::Duration::from_millis(100));
        assert_eq!(ICON_HWND.load(Ordering::SeqCst), hwnd.0 as usize);
        // Explorer-restart path without restarting Explorer: ADD fails on the live icon, MODIFY keeps it.
        let taskbar_created = unsafe {
            windows::Win32::UI::WindowsAndMessaging::RegisterWindowMessageW(windows::core::w!(
                "TaskbarCreated"
            ))
        };
        unsafe { PostMessageW(Some(hwnd), taskbar_created, WPARAM(0), LPARAM(0)) }.unwrap();
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(present(), "icon lost after TaskbarCreated");
        thread.shutdown().unwrap();
        // A second delete fails only if shutdown already removed the icon (and cleans up otherwise).
        assert!(!delete(), "icon not removed on shutdown");
        assert_eq!(ICON_HWND.load(Ordering::SeqCst), 0);
    }
}
