//! Windows adapter (windows-rs): implements the `platform` traits with Win32, Shell, DWM
//! and Core Audio. The only place, with `platform/linux`, where `unsafe` and FFI are allowed;
//! every `unsafe` block carries a `// SAFETY:` comment.

pub mod app_autostart;
pub mod appbar;
pub mod audio;
pub mod audio_devices;
pub mod autostart;
pub mod bluetooth;
pub mod catalog;
pub mod desktop;
pub mod display;
pub mod dock_window;
pub mod drop_target;
pub mod events;
pub mod icons;
pub mod input_lang;
pub mod instance;
pub mod island_window;
pub mod launcher;
pub mod media;
pub mod mic;
pub mod notifications;
pub mod primary_bar;
pub mod probe;
pub mod process_control;
pub mod process_stats;
pub mod recycle_bin;
pub mod shell_keys;
pub mod taskbar;
pub mod taskbar_pins;
pub mod thumbnail;
pub mod tray;
pub mod tray_panel_window;
pub mod uia;
pub mod updater;
pub mod wifi;
pub mod window_manager;

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, RPC_E_CHANGED_MODE};
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, CoIncrementMTAUsage, CoInitializeEx, CoUninitialize,
};

use crate::platform::PlatformError;

/// The Windows adapter. Each `platform` trait is implemented in its own module.
#[derive(Debug, Default)]
pub struct WindowsPlatform;

// ---- shared helpers for the adapter files (catalog, audio, icons, probe) ----

/// Owns this thread's COM initialization; released when the thread exits.
struct ComApartment(bool);

impl ComApartment {
    fn init() -> Self {
        keep_com_alive();
        // SAFETY: runs once per thread (thread-local below); balanced by CoUninitialize in Drop.
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        if hr == RPC_E_CHANGED_MODE {
            // Thread is already MTA: COM works, but the apartment is not ours to release.
            return Self(false);
        }
        if hr.is_err() {
            tracing::warn!(code = hr.0, "CoInitializeEx failed");
            return Self(false);
        }
        Self(true)
    }
}

impl Drop for ComApartment {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: balances the successful CoInitializeEx of this same thread.
            unsafe { CoUninitialize() };
        }
    }
}

thread_local! {
    static COM: ComApartment = ComApartment::init();
}

/// Keeps COM loaded for the whole process (once). windows-rs caches agile WinRT factories
/// process-wide; when a short-lived worker's `CoUninitialize` was the last COM user, COM
/// unloaded their DLLs and the next call through the cache crashed (Network panel, 0xc0000005).
pub fn keep_com_alive() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        // SAFETY: documented call; the cookie is deliberately never released.
        if let Err(e) = unsafe { CoIncrementMTAUsage() } {
            tracing::warn!(code = e.code().0, "CoIncrementMTAUsage failed");
        }
    });
}

/// Makes sure COM is initialized (STA, or the MTA already present) on the calling thread.
pub(crate) fn ensure_com() {
    COM.with(|_| ());
}

/// Maps a windows-rs error to `PlatformError`, logging it. File/path not found → `NotFound`.
pub(crate) fn os_err(api: &'static str) -> impl Fn(windows::core::Error) -> PlatformError {
    move |e| {
        let code = e.code();
        if code == ERROR_FILE_NOT_FOUND.to_hresult() || code == ERROR_PATH_NOT_FOUND.to_hresult() {
            tracing::debug!(api, "target not found");
            return PlatformError::NotFound;
        }
        tracing::warn!(api, code = code.0, "OS call failed");
        PlatformError::Os { api, code: code.0 }
    }
}

/// Absolute drive or UNC path. Anything else (including `{GUID}\App.exe` AUMIDs) is an AUMID.
pub(crate) fn is_file_path(s: &str) -> bool {
    let b = s.as_bytes();
    (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/'))
        || s.starts_with("\\\\")
}
