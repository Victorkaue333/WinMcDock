//! `SystemAudio`: default render endpoint volume and mute (Core Audio), plus
//! [`watch_volume`] for change notifications. Calls are cheap but cross into the audio
//! service; keep them off the UI thread.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc;
use std::thread::JoinHandle;

use windows::Win32::Foundation::ERROR_NOT_FOUND;
use windows::Win32::Media::Audio::Endpoints::{
    IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl,
    IAudioMeterInformation,
};
use windows::Win32::Media::Audio::{
    AUDIO_VOLUME_NOTIFICATION_DATA, EDataFlow, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator,
    eConsole, eRender,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};

use super::WindowsPlatform;
use super::{ensure_com, os_err};
use crate::platform::{PlatformError, PlatformResult, SystemAudio};

impl SystemAudio for WindowsPlatform {
    fn volume(&self) -> PlatformResult<f32> {
        let ep = endpoint_volume()?;
        // SAFETY: plain COM getter on a live interface.
        unsafe { ep.GetMasterVolumeLevelScalar() }.map_err(os_err("GetMasterVolumeLevelScalar"))
    }

    fn set_volume(&self, level: f32) -> PlatformResult<()> {
        let ep = endpoint_volume()?;
        // SAFETY: level in 0..=1; null event context.
        unsafe { ep.SetMasterVolumeLevelScalar(clamp_level(level), std::ptr::null()) }
            .map_err(os_err("SetMasterVolumeLevelScalar"))
    }

    fn is_muted(&self) -> PlatformResult<bool> {
        let ep = endpoint_volume()?;
        // SAFETY: plain COM getter on a live interface.
        Ok(unsafe { ep.GetMute() }
            .map_err(os_err("GetMute"))?
            .as_bool())
    }

    fn set_muted(&self, muted: bool) -> PlatformResult<()> {
        let ep = endpoint_volume()?;
        // SAFETY: null event context.
        unsafe { ep.SetMute(muted, std::ptr::null()) }.map_err(os_err("SetMute"))
    }
}

/// Peak level of the default render endpoint (`IAudioMeterInformation`), for the island's
/// visual level bars only: no capture, no loopback, nothing stored. Both calls cross into the
/// audio service: use it from a worker thread, like the rest of this module.
pub struct PeakMeter(IAudioMeterInformation);

impl PeakMeter {
    pub fn open() -> PlatformResult<Self> {
        let device = default_endpoint(eRender)?;
        // SAFETY: documented activation of an endpoint interface on a live device.
        unsafe { device.Activate::<IAudioMeterInformation>(CLSCTX_ALL, None) }
            .map(Self)
            .map_err(os_err("Activate(IAudioMeterInformation)"))
    }

    /// 0.0..=1.0 peak of the last audio period.
    pub fn peak(&self) -> PlatformResult<f32> {
        // SAFETY: plain COM getter on a live interface.
        unsafe { self.0.GetPeakValue() }.map_err(os_err("GetPeakValue"))
    }
}

/// Contract: 0..=1; out-of-range is clamped and NaN becomes 0.
fn clamp_level(level: f32) -> f32 {
    if level.is_nan() {
        0.0
    } else {
        level.clamp(0.0, 1.0)
    }
}

/// Default endpoint for `flow` (console role). No device → `Unavailable`.
pub(super) fn default_endpoint(flow: EDataFlow) -> PlatformResult<IMMDevice> {
    ensure_com();
    // SAFETY: standard in-proc creation of the MMDevice enumerator.
    let en: IMMDeviceEnumerator =
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
            .map_err(os_err("CoCreateInstance(MMDeviceEnumerator)"))?;
    // SAFETY: valid enum values.
    unsafe { en.GetDefaultAudioEndpoint(flow, eConsole) }.map_err(|e| {
        if e.code() == ERROR_NOT_FOUND.to_hresult() {
            tracing::info!("no default audio endpoint");
            PlatformError::Unavailable {
                feature: "audio endpoint",
            }
        } else {
            os_err("GetDefaultAudioEndpoint")(e)
        }
    })
}

/// Resolved on every call: the default device can change at any time.
fn endpoint_volume() -> PlatformResult<IAudioEndpointVolume> {
    let dev = default_endpoint(eRender)?;
    // SAFETY: activation of a documented interface with default params.
    unsafe { dev.Activate(CLSCTX_ALL, None) }.map_err(os_err("IMMDevice::Activate"))
}

/// COM object for `IAudioEndpointVolumeCallback`; refcount and vtable come from `#[implement]`.
#[windows_core::implement(IAudioEndpointVolumeCallback)]
struct VolumeCallback {
    sink: Box<dyn Fn(f32, bool) + Send + Sync>,
}

impl IAudioEndpointVolumeCallback_Impl for VolumeCallback_Impl {
    fn OnNotify(&self, data: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> windows::core::Result<()> {
        // SAFETY: the audio service passes a valid struct (or null) for the duration of the call.
        if let Some(d) = unsafe { data.as_ref() } {
            let (level, muted) = (d.fMasterVolume, d.bMuted.as_bool());
            // A panic must not unwind into the audio service.
            if catch_unwind(AssertUnwindSafe(|| (self.sink)(level, muted))).is_err() {
                tracing::error!("volume sink panicked");
            }
        }
        Ok(())
    }
}

/// Live volume/mute notifications; unregisters when dropped.
///
/// shortcut: bound to the device that was default at creation; recreate on default-device
/// change once an `IMMNotificationClient` watcher exists.
pub struct VolumeWatch {
    stop: Option<mpsc::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for VolumeWatch {
    fn drop(&mut self) {
        drop(self.stop.take());
        if let Some(t) = self.thread.take()
            && t.join().is_err()
        {
            tracing::error!("volume watch thread panicked");
        }
    }
}

/// Calls `sink(level 0..=1, muted)` on every change of the default output endpoint,
/// from a Core Audio thread. The registration lives on its own MTA thread so the COM
/// objects never cross threads.
pub fn watch_volume(
    sink: impl Fn(f32, bool) + Send + Sync + 'static,
) -> PlatformResult<VolumeWatch> {
    let (ready_tx, ready_rx) = mpsc::channel::<PlatformResult<()>>();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let thread = std::thread::Builder::new()
        .name("winmcdock-volume-watch".into())
        .spawn(move || {
            // SAFETY: balanced below on this same thread.
            let inited = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
            let registered = endpoint_volume().and_then(|ep| {
                let cb: IAudioEndpointVolumeCallback = VolumeCallback {
                    sink: Box::new(sink),
                }
                .into();
                // SAFETY: `cb` stays alive until unregistered below.
                unsafe { ep.RegisterControlChangeNotify(&cb) }
                    .map_err(os_err("RegisterControlChangeNotify"))?;
                Ok((ep, cb))
            });
            match registered {
                Err(e) => {
                    let _ = ready_tx.send(Err(e));
                }
                Ok((ep, cb)) => {
                    let _ = ready_tx.send(Ok(()));
                    let _ = stop_rx.recv(); // returns when VolumeWatch drops the sender
                    // SAFETY: same callback object that was registered.
                    if let Err(e) = unsafe { ep.UnregisterControlChangeNotify(&cb) } {
                        tracing::warn!(error = %e, "UnregisterControlChangeNotify failed");
                    }
                }
            }
            if inited {
                // SAFETY: COM objects of this thread were dropped above.
                unsafe { CoUninitialize() };
            }
        })?;
    match ready_rx.recv() {
        Ok(Ok(())) => Ok(VolumeWatch {
            stop: Some(stop_tx),
            thread: Some(thread),
        }),
        Ok(Err(e)) => {
            let _ = thread.join();
            Err(e)
        }
        Err(_) => {
            let _ = thread.join();
            tracing::error!("volume watch thread ended before registering");
            Err(PlatformError::Os {
                api: "watch_volume",
                code: 0,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_level() {
        assert_eq!(clamp_level(-0.5), 0.0);
        assert_eq!(clamp_level(0.42), 0.42);
        assert_eq!(clamp_level(7.0), 1.0);
        assert_eq!(clamp_level(f32::NAN), 0.0);
    }

    /// One ±2% change of the real default output volume, restored right away (even on
    /// failure). Mute is not touched.
    #[test]
    #[ignore = "changes the real volume by 2% and restores it; run with --ignored"]
    fn real_volume_change_and_callback() {
        struct Restore(f32);
        impl Drop for Restore {
            fn drop(&mut self) {
                let _ = WindowsPlatform.set_volume(self.0);
            }
        }
        let p = WindowsPlatform;
        let original = match p.volume() {
            Err(PlatformError::Unavailable { .. }) => {
                println!("no audio endpoint: Unavailable (no panic)");
                return;
            }
            r => r.unwrap(),
        };
        let target = if original > 0.98 {
            original - 0.02
        } else {
            original + 0.02
        };
        let (tx, rx) = mpsc::channel();
        let tx = std::sync::Mutex::new(tx);
        let watch = watch_volume(move |v, m| {
            let _ = tx.lock().map(|t| t.send((v, m)));
        })
        .unwrap();
        let guard = Restore(original);
        p.set_volume(target).unwrap();
        let got = rx.recv_timeout(std::time::Duration::from_secs(2));
        let read_back = p.volume();
        drop(guard);
        let restored = p.volume().unwrap();
        drop(watch);
        println!(
            "volume: original={original:.4} target={target:.4} read_back={read_back:?} callback={got:?} restored={restored:.4}"
        );
        assert!((read_back.unwrap() - target).abs() < 0.005);
        assert!((got.unwrap().0 - target).abs() < 0.005);
        assert!((restored - original).abs() < 0.005);
    }
}
