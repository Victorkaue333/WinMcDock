//! Runtime capability probe for this Windows build and session (RF-022).
//! Cheap, read-only queries; no side effects. Uses COM (audio, network list).

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Media::Audio::eRender;
use windows::Win32::Networking::NetworkListManager::{INetworkListManager, NetworkListManager};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW,
};
use windows::core::w;

use super::audio::default_endpoint;
use super::ensure_com;
use crate::core::{Capabilities, CapabilityLevel};

use CapabilityLevel::{Degraded, Supported, Unavailable};

/// Windows app mode (`AppsUseLightTheme`, 1 = light). Missing value or failure = dark.
pub fn apps_use_light_theme() -> bool {
    let mut value = 0u32;
    let mut len = size_of::<u32>() as u32;
    // SAFETY: `value`/`len` describe a writable DWORD; constant key and value names.
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&mut len),
        )
    };
    rc == ERROR_SUCCESS && value == 1
}

/// Windows "Animation effects" setting (`SPI_GETCLIENTAREAANIMATION`); `false` = the user
/// asked for reduced motion. A failed query counts as animations on.
pub fn animations_enabled() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    };
    use windows::core::BOOL;
    let mut on = BOOL(1);
    // SAFETY: this action writes exactly one BOOL into `on`, which outlives the call.
    let r = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut on).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    r.is_err() || on.as_bool()
}

/// Windows 11 22H2: first build with the system backdrop APIs.
const BACKDROP_MIN_BUILD: u32 = 22621;
/// `BatteryFlag`: no system battery / status unknown.
const NO_BATTERY: u8 = 128;
const UNKNOWN_BATTERY: u8 = 255;

pub fn probe() -> Capabilities {
    let build = windows_build();
    let caps = Capabilities {
        backdrop_blur: match build {
            // PoC-04 decides between the DWM backdrop and the tinted layered-window fallback.
            Some(b) if b >= BACKDROP_MIN_BUILD => Degraded("layered window: tinted fallback"),
            Some(_) => Unavailable("requires Windows 11 22H2"),
            None => Unavailable("unknown Windows build"),
        },
        window_enumeration: Supported,
        window_activation: Degraded("foreground rules"),
        thumbnails: Supported,
        badges: Unavailable("not in this version"),
        // Icons are not listed (no public API, PoC-14); the chevron opens the system flyout.
        third_party_tray: Degraded("system flyout via Win+B; icons not listed (PoC-14)"),
        volume: if default_endpoint(eRender).is_ok() {
            Supported
        } else {
            Unavailable("no audio output device")
        },
        // No microphone trait yet.
        microphone: Unavailable("not implemented"),
        // ADR-021: undocumented IPolicyConfig behind this probe; Sound settings otherwise.
        output_device_switch: if super::audio_devices::switch_available() {
            Degraded("undocumented API (ADR-021); falls back to Sound settings")
        } else {
            Unavailable("no public API; open ms-settings:sound")
        },
        network_status: if network_list_responds() {
            Supported
        } else {
            Unavailable("network list manager unavailable")
        },
        battery: battery_level(),
        keyboard_language: Supported,
        autostart: Supported,
        multi_monitor: Supported,
        show_desktop: Supported,
        mic_activity: super::mic::mic_activity_capability(),
        wifi: if super::wifi::adapter_present() {
            Supported
        } else {
            Unavailable("no Wi-Fi adapter")
        },
        bluetooth: match super::bluetooth::radio_on(super::bluetooth::RadioType::Bluetooth) {
            Ok(Some(_)) => Supported,
            Ok(None) => Unavailable("no Bluetooth radio"),
            Err(_) => Unavailable("radio API unavailable"),
        },
    };
    tracing::info!(?build, ?caps, "capabilities probed");
    caps
}

fn windows_build() -> Option<u32> {
    let mut buf = [0u16; 32];
    let mut len = size_of_val(&buf) as u32;
    // SAFETY: `buf`/`len` describe a writable buffer; constant key and value names.
    let rc = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion"),
            w!("CurrentBuildNumber"),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut len),
        )
    };
    if rc != ERROR_SUCCESS {
        tracing::warn!(code = rc.0, "could not read CurrentBuildNumber");
        return None;
    }
    parse_build(&String::from_utf16_lossy(&buf))
}

fn parse_build(s: &str) -> Option<u32> {
    s.trim_end_matches('\0').trim().parse().ok()
}

fn network_list_responds() -> bool {
    ensure_com();
    // SAFETY: documented in-proc COM class; one read-only query.
    let nlm: windows::core::Result<INetworkListManager> =
        unsafe { CoCreateInstance(&NetworkListManager, None, CLSCTX_ALL) };
    // SAFETY: plain getter on a live interface.
    match nlm.and_then(|n| unsafe { n.GetConnectivity() }) {
        Ok(_) => true,
        Err(e) => {
            tracing::warn!(error = %e, "INetworkListManager did not respond");
            false
        }
    }
}

fn battery_level() -> CapabilityLevel {
    let mut s = SYSTEM_POWER_STATUS::default();
    // SAFETY: valid out struct.
    match unsafe { GetSystemPowerStatus(&mut s) } {
        Ok(()) => battery_from_flag(s.BatteryFlag),
        Err(e) => {
            tracing::warn!(error = %e, "GetSystemPowerStatus failed");
            Unavailable("power status unavailable")
        }
    }
}

fn battery_from_flag(flag: u8) -> CapabilityLevel {
    match flag {
        NO_BATTERY => Unavailable("no battery"),
        UNKNOWN_BATTERY => Unavailable("battery status unknown"),
        _ => Supported,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_build_number() {
        assert_eq!(parse_build("26300\0\0\0"), Some(26300));
        assert_eq!(parse_build("abc"), None);
    }

    #[test]
    fn battery_flags() {
        assert_eq!(battery_from_flag(128), Unavailable("no battery"));
        assert_eq!(
            battery_from_flag(255),
            Unavailable("battery status unknown")
        );
        assert_eq!(battery_from_flag(8), Supported); // charging
        assert_eq!(battery_from_flag(0), Supported);
    }

    #[test]
    #[ignore = "real system probe; run with --ignored"]
    fn real_probe() {
        let t0 = std::time::Instant::now();
        let caps = probe();
        println!("probe took {:?}; build {:?}", t0.elapsed(), windows_build());
        for (name, level) in caps.entries() {
            println!("  {name}: {level:?}");
        }
        assert!(windows_build().is_some());
    }
}
