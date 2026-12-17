//! Wi-Fi networks for the network panel (ADR-021), through the documented Native Wifi API
//! (`wlanapi.dll`): list, scan, connect with a saved profile, and change notifications.
//! Blocking calls into the WLAN service: workers only. SSIDs are user data: never logged.

use std::ffi::c_void;

use windows::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_SUCCESS, HANDLE};
use windows::Win32::NetworkManagement::WiFi::{
    L2_NOTIFICATION_DATA, WLAN_AVAILABLE_NETWORK, WLAN_AVAILABLE_NETWORK_CONNECTED,
    WLAN_AVAILABLE_NETWORK_HAS_PROFILE, WLAN_AVAILABLE_NETWORK_LIST, WLAN_CONNECTION_PARAMETERS,
    WLAN_INTERFACE_INFO, WLAN_INTERFACE_INFO_LIST, WLAN_NOTIFICATION_SOURCE_ACM,
    WLAN_NOTIFICATION_SOURCE_NONE, WlanCloseHandle, WlanConnect, WlanEnumInterfaces,
    WlanFreeMemory, WlanGetAvailableNetworkList, WlanOpenHandle, WlanRegisterNotification,
    WlanScan, dot11_BSS_type_any, wlan_connection_mode_profile,
};
use windows::Win32::Networking::NetworkListManager::{
    INetworkListManager, NLM_CONNECTIVITY_DISCONNECTED, NetworkListManager,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::core::{GUID, PCWSTR};

use super::{ensure_com, os_err};
use crate::core::tray_panel::WifiNetwork;
use crate::platform::{PlatformError, PlatformResult};

/// Native Wifi client version for Vista and later.
const CLIENT_VERSION: u32 = 2;

fn wlan_err(api: &'static str, code: u32) -> PlatformError {
    tracing::warn!(api, code, "WLAN call failed");
    PlatformError::Os {
        api,
        code: code as i32,
    }
}

/// An open WLAN client handle; closed on drop.
struct Client(HANDLE);

impl Client {
    fn open() -> PlatformResult<Self> {
        let (mut version, mut h) = (0u32, HANDLE::default());
        // SAFETY: out-pointers to locals; reserved must be null.
        let rc = unsafe { WlanOpenHandle(CLIENT_VERSION, None, &mut version, &mut h) };
        if rc != ERROR_SUCCESS.0 {
            return Err(wlan_err("WlanOpenHandle", rc));
        }
        Ok(Self(h))
    }

    /// GUIDs of the Wi-Fi adapters (usually one).
    fn interfaces(&self) -> PlatformResult<Vec<GUID>> {
        let mut list: *mut WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();
        // SAFETY: valid handle; the list is freed below with WlanFreeMemory.
        let rc = unsafe { WlanEnumInterfaces(self.0, None, &mut list) };
        if rc != ERROR_SUCCESS.0 || list.is_null() {
            return Err(wlan_err("WlanEnumInterfaces", rc));
        }
        // SAFETY: the service returned a list of `dwNumberOfItems` entries laid out from
        // `InterfaceInfo` (a C flexible array), valid until freed.
        let out = unsafe {
            let n = (*list).dwNumberOfItems as usize;
            let first = (&raw const (*list).InterfaceInfo).cast::<WLAN_INTERFACE_INFO>();
            let v = (0..n).map(|i| (*first.add(i)).InterfaceGuid).collect();
            WlanFreeMemory(list as *const c_void);
            v
        };
        Ok(out)
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        // SAFETY: our handle, closed once; also waits for in-flight notification callbacks.
        let rc = unsafe { WlanCloseHandle(self.0, None) };
        if rc != ERROR_SUCCESS.0 {
            tracing::warn!(code = rc, "WlanCloseHandle failed");
        }
    }
}

/// What the Wi-Fi adapter sees.
pub enum WifiList {
    /// No Wi-Fi adapter (or the WLAN service is off).
    NoAdapter,
    /// Windows refused the list: location access is off for desktop apps (recent builds).
    Denied,
    Networks(Vec<WifiNetwork>),
}

/// Visible networks of the first adapter (unmerged; see `core::tray_panel::merge_networks`).
pub fn networks() -> PlatformResult<WifiList> {
    let Ok(client) = Client::open() else {
        return Ok(WifiList::NoAdapter);
    };
    let Some(iface) = client.interfaces()?.first().copied() else {
        return Ok(WifiList::NoAdapter);
    };
    let mut list: *mut WLAN_AVAILABLE_NETWORK_LIST = std::ptr::null_mut();
    // SAFETY: valid handle and interface GUID; the list is freed below.
    let rc = unsafe { WlanGetAvailableNetworkList(client.0, &iface, 0, None, &mut list) };
    if rc == ERROR_ACCESS_DENIED.0 {
        tracing::info!("Wi-Fi list denied (location access)");
        return Ok(WifiList::Denied);
    }
    if rc != ERROR_SUCCESS.0 || list.is_null() {
        return Err(wlan_err("WlanGetAvailableNetworkList", rc));
    }
    // SAFETY: as in `interfaces`: `dwNumberOfItems` entries from `Network`, valid until freed.
    let out = unsafe {
        let n = (*list).dwNumberOfItems as usize;
        let first = (&raw const (*list).Network).cast::<WLAN_AVAILABLE_NETWORK>();
        let v = (0..n).map(|i| network(&*first.add(i))).collect();
        WlanFreeMemory(list as *const c_void);
        v
    };
    Ok(WifiList::Networks(out))
}

fn network(n: &WLAN_AVAILABLE_NETWORK) -> WifiNetwork {
    let len = (n.dot11Ssid.uSSIDLength as usize).min(n.dot11Ssid.ucSSID.len());
    let profile_len = n
        .strProfileName
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(n.strProfileName.len());
    WifiNetwork {
        ssid: String::from_utf8_lossy(&n.dot11Ssid.ucSSID[..len]).into_owned(),
        signal: n.wlanSignalQuality.min(100) as u8,
        secured: n.bSecurityEnabled.as_bool(),
        connected: n.dwFlags & WLAN_AVAILABLE_NETWORK_CONNECTED != 0,
        profile: (n.dwFlags & WLAN_AVAILABLE_NETWORK_HAS_PROFILE != 0 && profile_len > 0)
            .then(|| String::from_utf16_lossy(&n.strProfileName[..profile_len])),
    }
}

/// Asks the adapter for a fresh scan; results arrive through [`WifiWatch`].
pub fn scan() -> PlatformResult<()> {
    let client = Client::open()?;
    for iface in client.interfaces()? {
        // SAFETY: valid handle and GUID; no SSID or IE filter.
        let rc = unsafe { WlanScan(client.0, &iface, None, None, None) };
        if rc != ERROR_SUCCESS.0 {
            return Err(wlan_err("WlanScan", rc));
        }
    }
    Ok(())
}

/// Connects with the saved profile `profile` (no credentials of ours).
pub fn connect(profile: &str) -> PlatformResult<()> {
    let client = Client::open()?;
    // shortcut: first adapter only; PCs with two Wi-Fi adapters connect on the first.
    let iface = client
        .interfaces()?
        .first()
        .copied()
        .ok_or(PlatformError::Unavailable { feature: "Wi-Fi" })?;
    let wide: Vec<u16> = profile.encode_utf16().chain(Some(0)).collect();
    let params = WLAN_CONNECTION_PARAMETERS {
        wlanConnectionMode: wlan_connection_mode_profile,
        strProfile: PCWSTR(wide.as_ptr()),
        pDot11Ssid: std::ptr::null_mut(),
        pDesiredBssidList: std::ptr::null_mut(),
        dot11BssType: dot11_BSS_type_any,
        dwFlags: 0,
    };
    // SAFETY: `params` and `wide` outlive the call; the connection completes asynchronously.
    let rc = unsafe { WlanConnect(client.0, &iface, &params, None) };
    if rc == ERROR_SUCCESS.0 {
        Ok(())
    } else {
        Err(wlan_err("WlanConnect", rc))
    }
}

/// True when Windows has a Wi-Fi adapter it can talk to (capability probe; read-only).
pub fn adapter_present() -> bool {
    Client::open()
        .and_then(|c| c.interfaces())
        .is_ok_and(|v| !v.is_empty())
}

/// Any network connectivity, wired or not (`INetworkListManager`).
pub fn connected() -> bool {
    ensure_com();
    // SAFETY: documented in-proc COM class; one read-only query.
    let nlm: windows::core::Result<INetworkListManager> =
        unsafe { CoCreateInstance(&NetworkListManager, None, CLSCTX_ALL) };
    // SAFETY: plain getter on a live interface.
    match nlm.and_then(|n| unsafe { n.GetConnectivity() }) {
        Ok(c) => c != NLM_CONNECTIVITY_DISCONNECTED,
        Err(e) => {
            os_err("INetworkListManager::GetConnectivity")(e);
            false
        }
    }
}

type Sink = Box<dyn Fn() + Send + Sync>;

/// ACM notifications (scan done, connected, disconnected, radio change) while alive.
pub struct WifiWatch {
    client: Option<Client>,
    sink: *mut Sink,
}

// SAFETY: the WLAN handle is usable from any thread; `sink` is only read by the callback
// (`Send + Sync` closure) and freed in `Drop` after the handle is closed.
unsafe impl Send for WifiWatch {}

unsafe extern "system" fn on_notification(data: *mut L2_NOTIFICATION_DATA, ctx: *mut c_void) {
    // SAFETY: `ctx` is the `Box<Sink>` pointer registered below, alive until the handle is
    // closed (WlanCloseHandle waits for running callbacks); `data` may be null.
    let (Some(_), Some(sink)) = (unsafe { data.as_ref() }, unsafe {
        ctx.cast::<Sink>().as_ref()
    }) else {
        return;
    };
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(sink)).is_err() {
        tracing::error!("Wi-Fi sink panicked");
    }
}

/// Calls `sink` (from a WLAN service thread) on every ACM notification.
pub fn watch(sink: impl Fn() + Send + Sync + 'static) -> PlatformResult<WifiWatch> {
    let client = Client::open()?;
    let sink: *mut Sink = Box::into_raw(Box::new(Box::new(sink) as Sink));
    // SAFETY: the callback and its context stay valid until `Drop` closes the handle.
    let rc = unsafe {
        WlanRegisterNotification(
            client.0,
            WLAN_NOTIFICATION_SOURCE_ACM,
            true,
            Some(on_notification),
            Some(sink as *const c_void),
            None,
            None,
        )
    };
    let w = WifiWatch {
        client: Some(client),
        sink,
    };
    if rc != ERROR_SUCCESS.0 {
        return Err(wlan_err("WlanRegisterNotification", rc));
    }
    Ok(w)
}

impl Drop for WifiWatch {
    fn drop(&mut self) {
        if let Some(c) = self.client.take() {
            // SAFETY: unregisters our callback on our handle.
            let rc = unsafe {
                WlanRegisterNotification(
                    c.0,
                    WLAN_NOTIFICATION_SOURCE_NONE,
                    true,
                    None,
                    None,
                    None,
                    None,
                )
            };
            if rc != ERROR_SUCCESS.0 {
                tracing::warn!(code = rc, "WLAN unregister failed");
            }
            drop(c);
        }
        // SAFETY: from `Box::into_raw` in `watch`; no callback can run once the handle closed.
        drop(unsafe { Box::from_raw(self.sink) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Read-only: lists networks (counts only; SSIDs are not printed) and connectivity.
    /// Never connects, scans or switches the radio.
    #[test]
    #[ignore = "reads this PC's devices; run with --ignored"]
    fn lists_networks_read_only() {
        let t0 = std::time::Instant::now();
        let adapter = adapter_present();
        let list = networks();
        let summary = match &list {
            Ok(WifiList::NoAdapter) => "no adapter".to_owned(),
            Ok(WifiList::Denied) => "denied (location access)".to_owned(),
            Ok(WifiList::Networks(v)) => format!(
                "{} networks, {} connected, {} with profile",
                v.len(),
                v.iter().filter(|n| n.connected).count(),
                v.iter().filter(|n| n.profile.is_some()).count()
            ),
            Err(e) => format!("error: {e}"),
        };
        println!(
            "adapter={adapter} list={summary} connected={} in {:?}",
            connected(),
            t0.elapsed()
        );
        assert!(list.is_ok());
        let w = watch(|| {});
        if adapter {
            assert!(w.is_ok());
        }
    }
}
