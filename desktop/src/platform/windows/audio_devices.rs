//! Audio output devices for the volume panel (ADR-021): the list and its changes through the
//! documented `IMMDeviceEnumerator`/`IMMNotificationClient`, and the default-device switch
//! through the undocumented `IPolicyConfig`, the one exception ADR-021 accepts. Every call
//! crosses into the audio service: workers only. Device ids and names are never logged.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc;
use std::thread::JoinHandle;

use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::{
    DEVICE_STATE, DEVICE_STATE_ACTIVE, EDataFlow, ERole, IMMDevice, IMMDeviceEnumerator,
    IMMNotificationClient, IMMNotificationClient_Impl, MMDeviceEnumerator, eCommunications,
    eConsole, eMultimedia, eRender,
};
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize, STGM_READ,
};
use windows::core::{GUID, PCWSTR, PWSTR};

use super::{ensure_com, os_err};
use crate::core::tray_panel::OutputDevice;
use crate::platform::{PlatformError, PlatformResult};

/// `PKEY_Device_FriendlyName` (functiondiscoverykeys_devpkey.h); declared here to avoid the
/// `Win32_Devices_FunctionDiscovery` feature for one constant.
const PKEY_DEVICE_FRIENDLY_NAME: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
    pid: 14,
};

/// `CPolicyConfigClient` (undocumented). Same CLSID/IID/method order in EarTrumpet's
/// `PolicyConfigClient.cs`/`IPolicyConfig.cs` and `audioswitch`'s `IPolicyConfig.h`.
const CLSID_POLICY_CONFIG_CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

// Method names mirror the C++ declaration so the slots can be checked against it.
#[allow(non_snake_case)]
mod policy {
    use windows::Win32::Media::Audio::ERole;
    use windows::core::{HRESULT, IUnknown, PCWSTR, interface};

    /// Undocumented `IPolicyConfig` (Windows 7 and later). Only `SetDefaultEndpoint` is called;
    /// the slots before it exist to keep the vtable order and are never called.
    #[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
    pub unsafe trait IPolicyConfig: IUnknown {
        fn GetMixFormat(&self) -> HRESULT;
        fn GetDeviceFormat(&self) -> HRESULT;
        fn ResetDeviceFormat(&self) -> HRESULT;
        fn SetDeviceFormat(&self) -> HRESULT;
        fn GetProcessingPeriod(&self) -> HRESULT;
        fn SetProcessingPeriod(&self) -> HRESULT;
        fn GetShareMode(&self) -> HRESULT;
        fn SetShareMode(&self) -> HRESULT;
        fn GetPropertyValue(&self) -> HRESULT;
        fn SetPropertyValue(&self) -> HRESULT;
        fn SetDefaultEndpoint(&self, device_id: PCWSTR, role: ERole) -> HRESULT;
    }

    /// The generated methods are private to this module.
    ///
    /// # Safety
    /// `device_id` must point to a NUL-terminated UTF-16 string alive for the call.
    pub(super) unsafe fn set_default_endpoint(
        pc: &IPolicyConfig,
        device_id: PCWSTR,
        role: ERole,
    ) -> HRESULT {
        // SAFETY: forwarded caller contract; slot order checked by the layout test.
        unsafe { pc.SetDefaultEndpoint(device_id, role) }
    }
}
use policy::IPolicyConfig;

fn enumerator() -> PlatformResult<IMMDeviceEnumerator> {
    ensure_com();
    // SAFETY: standard in-proc creation of the MMDevice enumerator.
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
        .map_err(os_err("CoCreateInstance(MMDeviceEnumerator)"))
}

/// Active output endpoints with their friendly names; the multimedia default is marked.
pub fn output_devices() -> PlatformResult<Vec<OutputDevice>> {
    let en = enumerator()?;
    // SAFETY: valid enum values on a live enumerator.
    let default = unsafe { en.GetDefaultAudioEndpoint(eRender, eMultimedia) }
        .ok()
        .and_then(|d| device_id(&d));
    // SAFETY: valid enum values on a live enumerator.
    let all = unsafe { en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) }
        .map_err(os_err("EnumAudioEndpoints"))?;
    // SAFETY: plain getter on a live collection.
    let count = unsafe { all.GetCount() }.map_err(os_err("IMMDeviceCollection::GetCount"))?;
    let mut out = Vec::new();
    for i in 0..count {
        // SAFETY: `i` is below the collection's count.
        let Ok(dev) = (unsafe { all.Item(i) }) else {
            continue;
        };
        let Some(id) = device_id(&dev) else { continue };
        let name = friendly_name(&dev).unwrap_or_else(|| "Dispositivo de áudio".to_owned());
        out.push(OutputDevice {
            is_default: default.as_deref() == Some(id.as_str()),
            id,
            name,
        });
    }
    Ok(out)
}

fn device_id(dev: &IMMDevice) -> Option<String> {
    // SAFETY: the returned string is CoTaskMem-allocated; freed right after the copy.
    unsafe {
        let p: PWSTR = dev.GetId().ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s
    }
}

fn friendly_name(dev: &IMMDevice) -> Option<String> {
    // SAFETY: read-only property store; the PROPVARIANT is cleared and the allocated string
    // freed with the allocator that produced them.
    unsafe {
        let store = dev.OpenPropertyStore(STGM_READ).ok()?;
        let mut value = store.GetValue(&PKEY_DEVICE_FRIENDLY_NAME).ok()?;
        let text = PropVariantToStringAlloc(&value);
        let _ = PropVariantClear(&mut value);
        let text = text.ok()?;
        let out = text.to_string().ok();
        CoTaskMemFree(Some(text.0 as *const _));
        out.filter(|s| !s.is_empty())
    }
}

fn policy_config() -> PlatformResult<IPolicyConfig> {
    ensure_com();
    // SAFETY: in-proc creation of a system COM class; `QueryInterface` (inside) fails cleanly
    // if this build no longer has the interface.
    unsafe { CoCreateInstance(&CLSID_POLICY_CONFIG_CLIENT, None, CLSCTX_ALL) }
        .map_err(os_err("CoCreateInstance(PolicyConfigClient)"))
}

/// Read-only probe: the undocumented class and interface exist on this build.
pub fn switch_available() -> bool {
    policy_config().is_ok()
}

/// Makes `id` the default output for every role (console, multimedia, communications), like
/// the Windows picker. Any failure is returned; the caller falls back to Sound settings.
pub fn set_default_output(id: &str) -> PlatformResult<()> {
    let pc = policy_config()?;
    let wide: Vec<u16> = id.encode_utf16().chain(Some(0)).collect();
    for role in [eConsole, eMultimedia, eCommunications] {
        // SAFETY: `wide` is NUL-terminated and outlives the call; slot order cross-checked
        // against two independent definitions (see `CLSID_POLICY_CONFIG_CLIENT`).
        unsafe { policy::set_default_endpoint(&pc, PCWSTR(wide.as_ptr()), role) }
            .ok()
            .map_err(os_err("IPolicyConfig::SetDefaultEndpoint"))?;
    }
    Ok(())
}

/// `IMMNotificationClient`: any add/remove/state/default change of an output calls `sink`
/// (from an audio service thread). Property changes are ignored: they fire constantly.
#[windows_core::implement(IMMNotificationClient)]
struct DeviceClient {
    sink: Box<dyn Fn() + Send + Sync>,
}

impl DeviceClient_Impl {
    fn notify(&self) {
        // A panic must not unwind into the audio service.
        if catch_unwind(AssertUnwindSafe(|| (self.sink)())).is_err() {
            tracing::error!("device change sink panicked");
        }
    }
}

impl IMMNotificationClient_Impl for DeviceClient_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> windows::core::Result<()> {
        self.notify();
        Ok(())
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> windows::core::Result<()> {
        self.notify();
        Ok(())
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> windows::core::Result<()> {
        self.notify();
        Ok(())
    }
    fn OnDefaultDeviceChanged(
        &self,
        flow: EDataFlow,
        role: ERole,
        _: &PCWSTR,
    ) -> windows::core::Result<()> {
        // One switch reports three roles; the multimedia one stands for all.
        if flow == eRender && role == eMultimedia {
            self.notify();
        }
        Ok(())
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> windows::core::Result<()> {
        Ok(())
    }
}

/// Live output-device changes; unregisters when dropped.
pub struct DeviceWatch {
    stop: Option<mpsc::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for DeviceWatch {
    fn drop(&mut self) {
        drop(self.stop.take());
        if let Some(t) = self.thread.take()
            && t.join().is_err()
        {
            tracing::error!("device watch thread panicked");
        }
    }
}

/// Calls `sink` on every output-device change. The registration lives on its own MTA thread
/// so the COM objects never cross threads (same shape as `audio::watch_volume`).
pub fn watch_devices(sink: impl Fn() + Send + Sync + 'static) -> PlatformResult<DeviceWatch> {
    let (ready_tx, ready_rx) = mpsc::channel::<PlatformResult<()>>();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let thread = std::thread::Builder::new()
        .name("winmcdock-device-watch".into())
        .spawn(move || {
            // SAFETY: balanced below on this same thread.
            let inited = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
            let registered = enumerator().and_then(|en| {
                let client: IMMNotificationClient = DeviceClient {
                    sink: Box::new(sink),
                }
                .into();
                // SAFETY: `client` stays alive until unregistered below.
                unsafe { en.RegisterEndpointNotificationCallback(&client) }
                    .map_err(os_err("RegisterEndpointNotificationCallback"))?;
                Ok((en, client))
            });
            match registered {
                Err(e) => {
                    let _ = ready_tx.send(Err(e));
                }
                Ok((en, client)) => {
                    let _ = ready_tx.send(Ok(()));
                    let _ = stop_rx.recv(); // returns when DeviceWatch drops the sender
                    // SAFETY: same client object that was registered.
                    if let Err(e) = unsafe { en.UnregisterEndpointNotificationCallback(&client) } {
                        tracing::warn!(error = %e, "UnregisterEndpointNotificationCallback failed");
                    }
                }
            }
            if inited {
                // SAFETY: COM objects of this thread were dropped above.
                unsafe { CoUninitialize() };
            }
        })?;
    match ready_rx.recv() {
        Ok(Ok(())) => Ok(DeviceWatch {
            stop: Some(stop_tx),
            thread: Some(thread),
        }),
        Ok(Err(e)) => {
            let _ = thread.join();
            Err(e)
        }
        Err(_) => {
            let _ = thread.join();
            Err(PlatformError::Os {
                api: "watch_devices",
                code: 0,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `SetDefaultEndpoint` must be the 11th method after IUnknown: a wrong slot would call
    /// another setter on the user's real device.
    #[test]
    fn set_default_endpoint_slot_is_eleventh() {
        let ptr = size_of::<usize>();
        assert_eq!(size_of::<windows::core::IUnknown_Vtbl>(), 3 * ptr);
        assert_eq!(
            std::mem::offset_of!(policy::IPolicyConfig_Vtbl, SetDefaultEndpoint),
            (3 + 10) * ptr
        );
    }

    /// Read-only: lists the outputs (names and default flag only) and probes the switch
    /// interface without calling it. Never changes the default device.
    #[test]
    #[ignore = "reads this PC's devices; run with --ignored"]
    fn lists_outputs_read_only() {
        match output_devices() {
            Ok(list) => {
                assert!(list.iter().filter(|d| d.is_default).count() <= 1);
                for d in &list {
                    println!("{} default={}", d.name, d.is_default);
                }
            }
            Err(e) => println!("no output list: {e}"),
        }
        println!("IPolicyConfig available: {}", switch_available());
        let watch = watch_devices(|| {});
        assert!(watch.is_ok(), "{:?}", watch.err());
    }
}
