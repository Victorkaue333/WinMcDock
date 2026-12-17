//! Which apps are capturing from a microphone right now, like the Windows privacy mic
//! indicator, through documented Core Audio only: every active capture endpoint →
//! `IAudioSessionManager2` → sessions in `AudioSessionStateActive`. Event driven (session
//! created, session state/disconnect, device added/removed/state); no polling. Reads app
//! identity only: no audio is opened, read or stored.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{self, Sender};
use std::thread::JoinHandle;

use windows::Win32::Foundation::{CloseHandle, PROPERTYKEY, S_OK};
use windows::Win32::Media::Audio::{
    AudioSessionDisconnectReason, AudioSessionState, AudioSessionStateActive, DEVICE_STATE,
    DEVICE_STATE_ACTIVE, EDataFlow, ERole, IAudioSessionControl, IAudioSessionControl2,
    IAudioSessionEvents, IAudioSessionEvents_Impl, IAudioSessionManager2,
    IAudioSessionNotification, IAudioSessionNotification_Impl, IMMDeviceEnumerator,
    IMMNotificationClient, IMMNotificationClient_Impl, MMDeviceEnumerator, eCapture,
};
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize,
};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::core::{BOOL, GUID, Interface, PCWSTR, PWSTR, Ref};

use super::audio::default_endpoint;
use super::os_err;
use crate::core::CapabilityLevel;
use crate::core::mic::{MicActivity, MicApp, app_name};
use crate::platform::{PlatformError, PlatformResult};

/// `Supported` when a capture endpoint exists. A device plugged in later is still picked up
/// by a running [`watch_mic`].
pub fn mic_activity_capability() -> CapabilityLevel {
    match default_endpoint(eCapture) {
        Ok(_) => CapabilityLevel::Supported,
        Err(_) => CapabilityLevel::Unavailable("no capture device"),
    }
}

enum Msg {
    Dirty,
    Stop,
}

/// Callbacks only wake the watch thread: enumerating or (un)registering inside a Core Audio
/// callback can deadlock.
#[windows_core::implement(IAudioSessionNotification)]
struct SessionCreated {
    wake: Sender<Msg>,
}

impl IAudioSessionNotification_Impl for SessionCreated_Impl {
    fn OnSessionCreated(&self, _: Ref<IAudioSessionControl>) -> windows::core::Result<()> {
        let _ = self.wake.send(Msg::Dirty);
        Ok(())
    }
}

#[windows_core::implement(IAudioSessionEvents)]
struct SessionEvents {
    wake: Sender<Msg>,
}

impl IAudioSessionEvents_Impl for SessionEvents_Impl {
    fn OnDisplayNameChanged(&self, _: &PCWSTR, _: *const GUID) -> windows::core::Result<()> {
        Ok(())
    }
    fn OnIconPathChanged(&self, _: &PCWSTR, _: *const GUID) -> windows::core::Result<()> {
        Ok(())
    }
    fn OnSimpleVolumeChanged(&self, _: f32, _: BOOL, _: *const GUID) -> windows::core::Result<()> {
        Ok(())
    }
    fn OnChannelVolumeChanged(
        &self,
        _: u32,
        _: *const f32,
        _: u32,
        _: *const GUID,
    ) -> windows::core::Result<()> {
        Ok(())
    }
    fn OnGroupingParamChanged(&self, _: *const GUID, _: *const GUID) -> windows::core::Result<()> {
        Ok(())
    }
    fn OnStateChanged(&self, _: AudioSessionState) -> windows::core::Result<()> {
        let _ = self.wake.send(Msg::Dirty);
        Ok(())
    }
    fn OnSessionDisconnected(&self, _: AudioSessionDisconnectReason) -> windows::core::Result<()> {
        let _ = self.wake.send(Msg::Dirty);
        Ok(())
    }
}

#[windows_core::implement(IMMNotificationClient)]
struct DeviceEvents {
    wake: Sender<Msg>,
}

impl IMMNotificationClient_Impl for DeviceEvents_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> windows::core::Result<()> {
        let _ = self.wake.send(Msg::Dirty);
        Ok(())
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> windows::core::Result<()> {
        let _ = self.wake.send(Msg::Dirty);
        Ok(())
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> windows::core::Result<()> {
        let _ = self.wake.send(Msg::Dirty);
        Ok(())
    }
    fn OnDefaultDeviceChanged(
        &self,
        _: EDataFlow,
        _: ERole,
        _: &PCWSTR,
    ) -> windows::core::Result<()> {
        Ok(())
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> windows::core::Result<()> {
        Ok(())
    }
}

/// Every Core Audio registration of one scan; unregistered on drop. The interfaces are kept
/// alive here because releasing a session control stops its events.
#[derive(Default)]
struct Registrations {
    managers: Vec<(IAudioSessionManager2, IAudioSessionNotification)>,
    sessions: Vec<(IAudioSessionControl, IAudioSessionEvents)>,
}

impl Drop for Registrations {
    fn drop(&mut self) {
        for (ctl, ev) in &self.sessions {
            // SAFETY: the same events object registered on this control in `scan`.
            if let Err(e) = unsafe { ctl.UnregisterAudioSessionNotification(ev) } {
                tracing::debug!(error = %e, "UnregisterAudioSessionNotification failed");
            }
        }
        for (mgr, note) in &self.managers {
            // SAFETY: the same notification object registered on this manager in `scan`.
            if let Err(e) = unsafe { mgr.UnregisterSessionNotification(note) } {
                tracing::debug!(error = %e, "UnregisterSessionNotification failed");
            }
        }
    }
}

/// Registers for events on every active capture endpoint and session, then reads which
/// sessions are active. Registering before reading means no transition is missed.
fn scan(
    en: &IMMDeviceEnumerator,
    wake: &Sender<Msg>,
    skip_pid: Option<u32>,
) -> PlatformResult<(Registrations, MicActivity)> {
    let mut reg = Registrations::default();
    let mut apps = Vec::new();
    // SAFETY: valid enum values on a live enumerator.
    let devices = unsafe { en.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE) }
        .map_err(os_err("EnumAudioEndpoints"))?;
    // SAFETY: plain getter on a live collection.
    let count = unsafe { devices.GetCount() }.map_err(os_err("IMMDeviceCollection::GetCount"))?;
    for i in 0..count {
        // SAFETY: index is below the collection count.
        let Ok(dev) = (unsafe { devices.Item(i) }) else {
            continue;
        };
        // SAFETY: documented activation of the session manager with default params.
        let mgr: IAudioSessionManager2 = match unsafe { dev.Activate(CLSCTX_ALL, None) } {
            Ok(m) => m,
            Err(e) => {
                tracing::warn!(error = %e, "Activate(IAudioSessionManager2) failed");
                continue;
            }
        };
        let note: IAudioSessionNotification = SessionCreated { wake: wake.clone() }.into();
        // SAFETY: `note` is kept in `reg` until unregistered. Called on an MTA thread, which
        // the session manager requires for its notifications.
        match unsafe { mgr.RegisterSessionNotification(&note) } {
            Ok(()) => reg.managers.push((mgr.clone(), note)),
            Err(e) => tracing::warn!(error = %e, "RegisterSessionNotification failed"),
        }
        // SAFETY: plain getter; called after registering, which is what arms the notifications.
        let sessions = match unsafe { mgr.GetSessionEnumerator() } {
            Ok(s) => s,
            Err(e) => {
                tracing::warn!(error = %e, "GetSessionEnumerator failed");
                continue;
            }
        };
        // SAFETY: plain getter on a live enumerator.
        let n = unsafe { sessions.GetCount() }.unwrap_or(0);
        for j in 0..n {
            // SAFETY: index is below the enumerator count.
            let Ok(ctl) = (unsafe { sessions.GetSession(j) }) else {
                continue;
            };
            let ev: IAudioSessionEvents = SessionEvents { wake: wake.clone() }.into();
            // SAFETY: `ev` is kept in `reg` until unregistered.
            match unsafe { ctl.RegisterAudioSessionNotification(&ev) } {
                Ok(()) => reg.sessions.push((ctl.clone(), ev)),
                Err(e) => tracing::debug!(error = %e, "RegisterAudioSessionNotification failed"),
            }
            if let Some(app) = active_app(&ctl, skip_pid) {
                apps.push(app);
            }
        }
    }
    Ok((reg, MicActivity::new(apps)))
}

/// The app behind `ctl` if the session is capturing now; system sounds and `skip_pid` excluded.
fn active_app(ctl: &IAudioSessionControl, skip_pid: Option<u32>) -> Option<MicApp> {
    // SAFETY: plain getter on a live session control.
    if unsafe { ctl.GetState() }.ok()? != AudioSessionStateActive {
        return None;
    }
    let ctl2: IAudioSessionControl2 = ctl.cast().ok()?;
    // SAFETY: plain query; S_OK means system sounds, S_FALSE means not.
    if unsafe { ctl2.IsSystemSoundsSession() } == S_OK {
        return None;
    }
    // SAFETY: plain getter. A multi-process session yields 0 here.
    let pid = unsafe { ctl2.GetProcessId() }.unwrap_or(0);
    if skip_pid == Some(pid) {
        return None;
    }
    let exe = if pid == 0 {
        None
    } else {
        process_image_path(pid)
    };
    // The exe's own description ("Google Chrome") beats the session name and the file stem.
    let name = exe
        .as_deref()
        .and_then(file_description)
        .unwrap_or_else(|| app_name(&session_display_name(ctl), exe.as_deref()));
    Some(MicApp { name, exe })
}

/// `FileDescription` from the exe's version resource, in its first declared language.
fn file_description(path: &str) -> Option<String> {
    let wide: Vec<u16> = path.encode_utf16().chain([0]).collect();
    let file = PCWSTR(wide.as_ptr());
    // SAFETY: `file` is NUL-terminated and outlives both calls; `data` is sized by the first
    // call and only read through `VerQueryValueW`, whose out pointers point into `data`.
    unsafe {
        let size = GetFileVersionInfoSizeW(file, None);
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        GetFileVersionInfoW(file, None, size, data.as_mut_ptr().cast()).ok()?;
        let query = |sub: &str| -> Option<(*const u16, u32)> {
            let sub: Vec<u16> = sub.encode_utf16().chain([0]).collect();
            let (mut ptr, mut len) = (std::ptr::null_mut(), 0u32);
            VerQueryValueW(
                data.as_ptr().cast(),
                PCWSTR(sub.as_ptr()),
                &mut ptr,
                &mut len,
            )
            .as_bool()
            .then_some((ptr as *const u16, len))
            .filter(|(p, l)| !p.is_null() && *l > 0)
        };
        // First (language, code page) pair; 0409/04B0 (US English, Unicode) when absent.
        let lang = query(r"\VarFileInfo\Translation")
            .filter(|(_, l)| *l >= 4)
            .map(|(p, _)| (*p, *p.add(1)))
            .unwrap_or((0x0409, 0x04B0));
        let (p, len) = query(&format!(
            r"\StringFileInfo\{:04x}{:04x}\FileDescription",
            lang.0, lang.1
        ))?;
        // `len` counts UTF-16 units, including the terminating NUL.
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(p, len as usize));
        let text = text.trim_end_matches('\0').trim();
        (!text.is_empty()).then(|| text.to_owned())
    }
}

fn session_display_name(ctl: &IAudioSessionControl) -> String {
    // SAFETY: on success the string is CoTaskMem-allocated and owned by us: read once, freed.
    unsafe {
        let Ok(p) = ctl.GetDisplayName() else {
            return String::new();
        };
        if p.is_null() {
            return String::new();
        }
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as *const _));
        s
    }
}

/// Same lookup as `window_manager::process_image_path` (private there). `None` for
/// protected or elevated processes; the app is still reported, with a generic name.
fn process_image_path(pid: u32) -> Option<String> {
    // SAFETY: the process handle is closed before returning; the buffer outlives the call
    // and `len` carries its capacity in and the written length out.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &raw mut len,
        );
        let _ = CloseHandle(process);
        ok.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

/// Live microphone-use notifications; unregisters everything when dropped.
pub struct MicWatch {
    stop: Sender<Msg>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for MicWatch {
    fn drop(&mut self) {
        // Callbacks hold clones of the sender, so the channel never disconnects by itself.
        let _ = self.stop.send(Msg::Stop);
        if let Some(t) = self.thread.take()
            && t.join().is_err()
        {
            tracing::error!("mic watch thread panicked");
        }
    }
}

/// Calls `on_change` with the current snapshot once before returning, then on every change,
/// from the watch thread. Our own process is never reported.
pub fn watch_mic(
    on_change: impl Fn(MicActivity) + Send + Sync + 'static,
) -> PlatformResult<MicWatch> {
    // SAFETY: plain getter for this process.
    watch_mic_inner(Some(unsafe { GetCurrentProcessId() }), on_change)
}

fn watch_mic_inner(
    skip_pid: Option<u32>,
    on_change: impl Fn(MicActivity) + Send + Sync + 'static,
) -> PlatformResult<MicWatch> {
    let (ready_tx, ready_rx) = mpsc::channel::<PlatformResult<()>>();
    let (tx, rx) = mpsc::channel::<Msg>();
    let wake = tx.clone();
    let thread = std::thread::Builder::new()
        .name("winmcdock-mic-watch".into())
        .spawn(move || {
            // SAFETY: balanced below on this same thread; MTA is required for session events.
            let inited = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
            run_watch(&wake, &rx, skip_pid, &on_change, &ready_tx);
            if inited {
                // SAFETY: every COM object of this thread was dropped inside `run_watch`.
                unsafe { CoUninitialize() };
            }
        })?;
    match ready_rx.recv() {
        Ok(Ok(())) => Ok(MicWatch {
            stop: tx,
            thread: Some(thread),
        }),
        Ok(Err(e)) => {
            let _ = thread.join();
            Err(e)
        }
        Err(_) => {
            let _ = thread.join();
            tracing::error!("mic watch thread ended before registering");
            Err(PlatformError::Os {
                api: "watch_mic",
                code: 0,
            })
        }
    }
}

fn run_watch(
    wake: &Sender<Msg>,
    rx: &mpsc::Receiver<Msg>,
    skip_pid: Option<u32>,
    on_change: &(impl Fn(MicActivity) + Send + Sync),
    ready: &Sender<PlatformResult<()>>,
) {
    // SAFETY: standard in-proc creation of the MMDevice enumerator.
    let en: IMMDeviceEnumerator =
        match unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) } {
            Ok(en) => en,
            Err(e) => {
                let _ = ready.send(Err(os_err("CoCreateInstance(MMDeviceEnumerator)")(e)));
                return;
            }
        };
    let client: IMMNotificationClient = DeviceEvents { wake: wake.clone() }.into();
    // SAFETY: `client` stays alive until unregistered at the end of this function.
    let client_registered = match unsafe { en.RegisterEndpointNotificationCallback(&client) } {
        Ok(()) => true,
        Err(e) => {
            tracing::warn!(error = %e, "device notifications off: hot-plugged mics are missed");
            false
        }
    };
    let mut current: Option<Registrations> = None;
    let mut last: Option<MicActivity> = None;
    loop {
        match scan(&en, wake, skip_pid) {
            Ok((reg, activity)) => {
                // Assigning drops the previous set only after the new one is registered.
                current = Some(reg);
                if last.as_ref() != Some(&activity) {
                    let names: Vec<&str> = activity.apps.iter().map(|a| a.name.as_str()).collect();
                    tracing::debug!(apps = ?names, "mic activity");
                    // A panic must not unwind through this thread's COM state.
                    if catch_unwind(AssertUnwindSafe(|| on_change(activity.clone()))).is_err() {
                        tracing::error!("mic sink panicked");
                    }
                    last = Some(activity);
                }
            }
            Err(e) if last.is_none() => {
                let _ = ready.send(Err(e));
                break;
            }
            Err(e) => tracing::warn!(error = %e, "mic rescan failed"),
        }
        let _ = ready.send(Ok(()));
        // Wait for a change, then coalesce the burst (one state change fires several events).
        let mut stop = !matches!(rx.recv(), Ok(Msg::Dirty));
        while let Ok(m) = rx.try_recv() {
            stop |= matches!(m, Msg::Stop);
        }
        if stop {
            break;
        }
    }
    drop(current);
    if client_registered {
        // SAFETY: same client object that was registered above.
        if let Err(e) = unsafe { en.UnregisterEndpointNotificationCallback(&client) } {
            tracing::warn!(error = %e, "UnregisterEndpointNotificationCallback failed");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::Media::Audio::{AUDCLNT_SHAREMODE_SHARED, IAudioClient};
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

    fn cpu_time() -> Duration {
        let (mut c, mut e, mut k, mut u) = Default::default();
        // SAFETY: pseudo-handle of this process; out-params are valid locals.
        unsafe { GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u) }.unwrap();
        let t = |f: FILETIME| (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime);
        Duration::from_nanos((t(k) + t(u)) * 100)
    }

    fn working_set_kib() -> usize {
        let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
        // SAFETY: cb matches the struct passed; pseudo-handle of this process.
        unsafe {
            GetProcessMemoryInfo(
                GetCurrentProcess(),
                (&raw mut m).cast(),
                size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
            )
        }
        .unwrap();
        m.WorkingSetSize / 1024
    }

    /// Prints the real snapshot, then idles 10 s with the watch registered (CPU, working set).
    #[test]
    fn exe_description_from_version_resource() {
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
        let d = file_description(&format!(r"{windir}\explorer.exe"));
        assert!(
            d.is_some_and(|d| !d.is_empty()),
            "explorer.exe has a FileDescription"
        );
        assert_eq!(file_description(r"C:\no\such\file.exe"), None);
    }

    #[test]
    #[ignore = "reads the real capture sessions and idles 10 s; run with --ignored --nocapture"]
    fn real_mic_snapshot_and_idle_cost() {
        println!("capability: {:?}", mic_activity_capability());
        let ws0 = working_set_kib();
        let (tx, rx) = mpsc::channel();
        let watch = watch_mic(move |a| {
            let _ = tx.send(a);
        })
        .unwrap();
        let first = rx
            .try_recv()
            .expect("initial snapshot before watch_mic returns");
        println!("initial snapshot: {first:?}");
        let ws1 = working_set_kib();
        let cpu0 = cpu_time();
        std::thread::sleep(Duration::from_secs(10));
        let cpu = cpu_time() - cpu0;
        let changes: Vec<_> = rx.try_iter().collect();
        println!(
            "idle 10 s: process CPU {cpu:?}; working set {ws0} KiB -> {ws1} KiB after watch \
             (delta {} KiB), {} KiB after idle; changes during idle: {changes:?}",
            ws1 as isize - ws0 as isize,
            working_set_kib()
        );
        drop(watch);
    }

    /// Opens a shared-mode capture stream on the default mic for ~0.5 s (never reads a
    /// buffer) and checks that our own process shows up, then goes away. Lights the Windows
    /// mic indicator briefly.
    #[test]
    #[ignore = "opens the real default microphone for ~0.5 s (no audio read); run with --ignored"]
    fn real_mic_self_capture_event() {
        // SAFETY: MTA for this test thread; COM objects below are dropped before return.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let dev = match default_endpoint(eCapture) {
            Ok(d) => d,
            Err(e) => {
                println!("no capture device: {e:?}");
                return;
            }
        };
        let (tx, rx) = mpsc::channel();
        let watch = watch_mic_inner(None, move |a| {
            let _ = tx.send((Instant::now(), a));
        })
        .unwrap();
        let (_, before) = rx.recv().unwrap();
        // SAFETY: documented activation with default params.
        let client: IAudioClient = unsafe { dev.Activate(CLSCTX_ALL, None) }.unwrap();
        // SAFETY: the mix format is valid until freed, after Initialize copied it.
        unsafe {
            let fmt = client.GetMixFormat().unwrap();
            let r = client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 1_000_000, 0, fmt, None);
            CoTaskMemFree(Some(fmt as *const _));
            r.unwrap();
        }
        let started = Instant::now();
        // SAFETY: initialized client.
        unsafe { client.Start() }.unwrap();
        let on = rx.recv_timeout(Duration::from_secs(3));
        std::thread::sleep(Duration::from_millis(500));
        let stopped = Instant::now();
        // SAFETY: started client.
        unsafe { client.Stop() }.unwrap();
        let off = rx.recv_timeout(Duration::from_secs(3));
        drop(client);
        drop(watch);
        println!(
            "before={before:?}\n on after {:?}: {:?}\n off after {:?}: {:?}",
            on.as_ref().map(|(t, _)| t.duration_since(started)),
            on.as_ref().map(|(_, a)| a),
            off.as_ref().map(|(t, _)| t.duration_since(stopped)),
            off.as_ref().map(|(_, a)| a),
        );
        let exe = std::env::current_exe().unwrap();
        let has_me = |a: &MicActivity| {
            a.apps
                .iter()
                .any(|x| x.exe.as_deref().map(std::path::Path::new) == Some(exe.as_path()))
        };
        assert!(has_me(&on.unwrap().1), "own capture not reported as active");
        assert!(
            !has_me(&off.unwrap().1),
            "own capture still active after Stop"
        );
    }
}
