//! Now-playing media through GSMTC (`Windows.Media.Control`, PoC-20): reads the current
//! session, follows it by events (no polling) and sends transport commands. Works from an
//! unpackaged exe. Title and artist are user data: never log them, only their length.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime};

use windows::Foundation::TypedEventHandler;
use windows::Graphics::Imaging::{
    BitmapAlphaMode, BitmapDecoder, BitmapInterpolationMode, BitmapPixelFormat, BitmapTransform,
    ColorManagementMode, ExifOrientationMode,
};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Storage::Streams::{DataReader, IRandomAccessStreamWithContentType};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};

use super::os_err;
use crate::core::RgbaImage;
pub use crate::core::media::MediaSnapshot;
use crate::platform::{PlatformError, PlatformResult};

/// Cover art larger than this is refused instead of loaded.
const MAX_THUMBNAIL_BYTES: u64 = 8 * 1024 * 1024;

fn manager() -> PlatformResult<Manager> {
    Manager::RequestAsync()
        .and_then(|op| op.join())
        .map_err(os_err("GSMTC RequestAsync"))
}

/// `None` when no app has a media session: windows-rs reports the null as an S_OK error.
fn current_session(m: &Manager) -> PlatformResult<Option<Session>> {
    match m.GetCurrentSession() {
        Ok(s) => Ok(Some(s)),
        Err(e) if e.code().is_ok() => Ok(None),
        Err(e) => Err(os_err("GSMTC GetCurrentSession")(e)),
    }
}

fn read_snapshot(s: &Session) -> windows::core::Result<MediaSnapshot> {
    let props = s.TryGetMediaPropertiesAsync()?.join()?;
    let timeline = s.GetTimelineProperties()?;
    let start = Duration::try_from(timeline.StartTime()?).unwrap_or_default();
    let end = Duration::try_from(timeline.EndTime()?).unwrap_or_default();
    Ok(MediaSnapshot {
        app_id: s.SourceAppUserModelId()?.to_string_lossy(),
        title: props.Title()?.to_string_lossy(),
        artist: props.Artist()?.to_string_lossy(),
        playing: s.GetPlaybackInfo()?.PlaybackStatus()? == Status::Playing,
        position: Duration::try_from(timeline.Position()?).unwrap_or_default(),
        duration: end.saturating_sub(start),
        // A zero DateTime (year 1601) means "never reported".
        position_at: SystemTime::try_from(timeline.LastUpdatedTime()?)
            .ok()
            .filter(|t| *t > SystemTime::UNIX_EPOCH),
        has_thumbnail: props.Thumbnail().is_ok(),
    })
}

/// The current session, or `None` if nothing is playing. Blocking (cross-process call);
/// call from a worker thread.
pub fn current_media() -> PlatformResult<Option<MediaSnapshot>> {
    match current_session(&manager()?)? {
        None => Ok(None),
        Some(s) => read_snapshot(&s)
            .map(Some)
            .map_err(os_err("GSMTC read session")),
    }
}

/// Opens the cover art stream of `s`; `None` when there is none or it is too large.
fn open_thumbnail(
    s: &Session,
) -> windows::core::Result<Option<IRandomAccessStreamWithContentType>> {
    let props = s.TryGetMediaPropertiesAsync()?.join()?;
    let thumb = match props.Thumbnail() {
        Ok(t) => t,
        Err(e) if e.code().is_ok() => return Ok(None),
        Err(e) => return Err(e),
    };
    let stream = thumb.OpenReadAsync()?.join()?;
    let size = stream.Size()?;
    if size > MAX_THUMBNAIL_BYTES {
        tracing::warn!(size, "media thumbnail too large; ignored");
        return Ok(None);
    }
    Ok(Some(stream))
}

/// Encoded cover art (PNG/JPEG bytes as the app gave them) of the current session, or `None`.
/// Blocking; call from a worker thread.
pub fn current_thumbnail() -> PlatformResult<Option<Vec<u8>>> {
    let Some(s) = current_session(&manager()?)? else {
        return Ok(None);
    };
    let read = || -> windows::core::Result<Option<Vec<u8>>> {
        let Some(stream) = open_thumbnail(&s)? else {
            return Ok(None);
        };
        let reader = DataReader::CreateDataReader(&stream)?;
        // Fits: size <= MAX_THUMBNAIL_BYTES < u32::MAX.
        let loaded = reader.LoadAsync(stream.Size()? as u32)?.join()?;
        let mut buf = vec![0u8; loaded as usize];
        reader.ReadBytes(&mut buf)?;
        Ok(Some(buf))
    };
    read().map_err(os_err("GSMTC thumbnail"))
}

/// Cover art of the current session decoded in memory and scaled down so its longer side is
/// at most `max_px`. Never touches the disk. Blocking; call from a worker thread.
pub fn current_cover(max_px: u32) -> PlatformResult<Option<RgbaImage>> {
    let Some(s) = current_session(&manager()?)? else {
        return Ok(None);
    };
    let read = || -> windows::core::Result<Option<RgbaImage>> {
        let Some(stream) = open_thumbnail(&s)? else {
            return Ok(None);
        };
        let decoder = BitmapDecoder::CreateAsync(&stream)?.join()?;
        let (w, h) = (decoder.PixelWidth()?, decoder.PixelHeight()?);
        if w == 0 || h == 0 {
            return Ok(None);
        }
        let k = (max_px.max(1) as f32 / w.max(h) as f32).min(1.0);
        let (sw, sh) = (
            ((w as f32 * k).round() as u32).max(1),
            ((h as f32 * k).round() as u32).max(1),
        );
        let t = BitmapTransform::new()?;
        t.SetScaledWidth(sw)?;
        t.SetScaledHeight(sh)?;
        t.SetInterpolationMode(BitmapInterpolationMode::Fant)?;
        let data = decoder
            .GetPixelDataTransformedAsync(
                BitmapPixelFormat::Rgba8,
                BitmapAlphaMode::Straight,
                &t,
                ExifOrientationMode::IgnoreExifOrientation,
                ColorManagementMode::DoNotColorManage,
            )?
            .join()?;
        Ok(RgbaImage::new(sw, sh, data.DetachPixelData()?.to_vec()))
    };
    read().map_err(os_err("GSMTC cover decode"))
}

fn command(
    operation: &'static str,
    send: impl FnOnce(&Session) -> windows::core::Result<bool>,
) -> PlatformResult<()> {
    let s = current_session(&manager()?)?.ok_or(PlatformError::NotFound)?;
    match send(&s) {
        Ok(true) => Ok(()),
        Ok(false) => Err(PlatformError::Denied { operation }),
        Err(e) => Err(os_err(operation)(e)),
    }
}

/// Toggles play/pause of the current session. `Denied` if the app refused. Blocking.
pub fn play_pause() -> PlatformResult<()> {
    command("media play/pause", |s| s.TryTogglePlayPauseAsync()?.join())
}

/// Skips to the next track of the current session. Blocking.
pub fn next() -> PlatformResult<()> {
    command("media next", |s| s.TrySkipNextAsync()?.join())
}

/// Skips to the previous track of the current session. Blocking.
pub fn previous() -> PlatformResult<()> {
    command("media previous", |s| s.TrySkipPreviousAsync()?.join())
}

enum Msg {
    SessionChanged,
    Changed,
    Stop,
}

/// Event registrations on one session: media properties, playback info, timeline.
struct Bound {
    session: Session,
    tokens: [Option<i64>; 3],
}

fn subscribe(b: &mut Bound, tx: &mpsc::Sender<Msg>) -> windows::core::Result<()> {
    let (t1, t2, t3) = (tx.clone(), tx.clone(), tx.clone());
    b.tokens[0] = Some(b.session.MediaPropertiesChanged(&TypedEventHandler::new(
        move |_, _| {
            let _ = t1.send(Msg::Changed);
            Ok(())
        },
    ))?);
    b.tokens[1] = Some(
        b.session
            .PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
                let _ = t2.send(Msg::Changed);
                Ok(())
            }))?,
    );
    b.tokens[2] = Some(
        b.session
            .TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| {
                let _ = t3.send(Msg::Changed);
                Ok(())
            }))?,
    );
    Ok(())
}

fn unbind(b: Bound) {
    let s = &b.session;
    let [m, p, t] = b.tokens;
    let removed = [
        m.map(|t| s.RemoveMediaPropertiesChanged(t)),
        p.map(|t| s.RemovePlaybackInfoChanged(t)),
        t.map(|t| s.RemoveTimelinePropertiesChanged(t)),
    ];
    for r in removed.into_iter().flatten() {
        if let Err(e) = r {
            tracing::warn!(code = e.code().0, "GSMTC event removal failed");
        }
    }
}

fn bind(m: &Manager, tx: &mpsc::Sender<Msg>) -> Option<Bound> {
    let session = current_session(m).ok()??; // errors are logged by os_err
    let mut b = Bound {
        session,
        tokens: [None; 3],
    };
    if let Err(e) = subscribe(&mut b, tx) {
        tracing::warn!(code = e.code().0, "GSMTC session subscription failed");
        unbind(b);
        return None;
    }
    Some(b)
}

/// Runs on the watch thread: the only place that reads the session and calls the sink.
/// WinRT handlers just post a message, so no cross-process call runs inside a callback.
fn run_watch(
    tx: mpsc::Sender<Msg>,
    rx: mpsc::Receiver<Msg>,
    ready: mpsc::Sender<PlatformResult<()>>,
    sink: impl Fn(Option<MediaSnapshot>),
) {
    let manager = match manager() {
        Ok(m) => m,
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };
    let t = tx.clone();
    let token = match manager.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
        let _ = t.send(Msg::SessionChanged);
        Ok(())
    })) {
        Ok(token) => token,
        Err(e) => {
            let _ = ready.send(Err(os_err("GSMTC CurrentSessionChanged")(e)));
            return;
        }
    };
    let _ = ready.send(Ok(()));

    let mut bound: Option<Bound> = None;
    let mut last: Option<Option<MediaSnapshot>> = None;
    let mut rebind = true;
    loop {
        if rebind {
            if let Some(b) = bound.take() {
                unbind(b);
            }
            bound = bind(&manager, &tx);
        }
        let snapshot = match &bound {
            None => Some(None),
            Some(b) => match read_snapshot(&b.session) {
                Ok(s) => Some(Some(s)),
                // Transient during a track switch; the next event retries.
                Err(e) => {
                    tracing::debug!(code = e.code().0, "GSMTC read failed");
                    None
                }
            },
        };
        if let Some(s) = snapshot
            && last.as_ref() != Some(&s)
        {
            // A panic in the sink must not kill the watch.
            if catch_unwind(AssertUnwindSafe(|| sink(s.clone()))).is_err() {
                tracing::error!("media sink panicked");
            }
            last = Some(s);
        }
        // Coalesce a burst (a track change fires several events) into one read.
        let Ok(first) = rx.recv() else { break };
        let (mut stop, mut session_changed) = (false, false);
        for m in std::iter::once(first).chain(rx.try_iter()) {
            match m {
                Msg::Stop => stop = true,
                Msg::SessionChanged => session_changed = true,
                Msg::Changed => {}
            }
        }
        if stop {
            break;
        }
        rebind = session_changed;
    }
    if let Some(b) = bound.take() {
        unbind(b);
    }
    if let Err(e) = manager.RemoveCurrentSessionChanged(token) {
        tracing::warn!(
            code = e.code().0,
            "GSMTC RemoveCurrentSessionChanged failed"
        );
    }
}

/// Live media notifications; unsubscribes everything when dropped.
pub struct MediaWatch {
    tx: mpsc::Sender<Msg>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for MediaWatch {
    fn drop(&mut self) {
        // Handlers hold sender clones, so the channel never closes by itself.
        let _ = self.tx.send(Msg::Stop);
        if let Some(t) = self.thread.take()
            && t.join().is_err()
        {
            tracing::error!("media watch thread panicked");
        }
    }
}

/// Calls `sink` with the current snapshot (`None` = no session) once at start and after every
/// change, from the watch thread. Event-driven (GSMTC events), no polling; identical
/// consecutive snapshots are dropped.
pub fn watch_media(
    sink: impl Fn(Option<MediaSnapshot>) + Send + 'static,
) -> PlatformResult<MediaWatch> {
    let (tx, rx) = mpsc::channel::<Msg>();
    let (ready_tx, ready_rx) = mpsc::channel::<PlatformResult<()>>();
    let handler_tx = tx.clone();
    let thread = std::thread::Builder::new()
        .name("winmcdock-media-watch".into())
        .spawn(move || {
            // SAFETY: balanced below on this same thread; WinRT runs in this MTA.
            let inited = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
            run_watch(handler_tx, rx, ready_tx, sink);
            if inited {
                // SAFETY: every WinRT object of this thread was dropped in run_watch.
                unsafe { CoUninitialize() };
            }
        })?;
    match ready_rx.recv() {
        Ok(Ok(())) => Ok(MediaWatch {
            tx,
            thread: Some(thread),
        }),
        Ok(Err(e)) => {
            let _ = thread.join();
            Err(e)
        }
        Err(_) => {
            let _ = thread.join();
            tracing::error!("media watch thread ended before subscribing");
            Err(PlatformError::Os {
                api: "watch_media",
                code: 0,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

    /// Process CPU time (user + kernel).
    fn cpu_time() -> Duration {
        let (mut c, mut e, mut k, mut u) = Default::default();
        // SAFETY: pseudo-handle of this process; out-params are valid locals.
        unsafe { GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u) }.unwrap();
        let t = |f: FILETIME| (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime);
        Duration::from_nanos((t(k) + t(u)) * 100)
    }

    /// (working set, private bytes) in KiB.
    fn memory_kib() -> (usize, usize) {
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
        (m.WorkingSetSize / 1024, m.PrivateUsage / 1024)
    }

    /// Passive PoC-20 probe on the real session: reads, the cover size, then a 30 s watch with
    /// CPU, memory and event counts. Never sends a command. Prints lengths only.
    #[test]
    #[ignore = "reads the real media session for ~31 s; run with --ignored --test-threads=1"]
    fn real_media_passive_probe() {
        let mem_start = memory_kib();
        // The test thread has no COM init: windows-core falls back to the implicit MTA.
        let t0 = Instant::now();
        let snap = current_media();
        println!(
            "current_media (no explicit init) in {:?}: {snap:?}",
            t0.elapsed()
        );
        let t0 = Instant::now();
        match current_thumbnail() {
            Ok(Some(b)) => println!("thumbnail: {} bytes in {:?}", b.len(), t0.elapsed()),
            other => println!("thumbnail: {:?}", other.map(|o| o.map(|b| b.len()))),
        }
        let t0 = Instant::now();
        match current_cover(128) {
            Ok(Some(c)) => println!("cover decoded: {c:?} in {:?}", t0.elapsed()),
            other => println!("cover: {:?}", other.map(|o| o.is_some())),
        }

        let (tx, rx) = mpsc::channel::<(Instant, SystemTime, Option<MediaSnapshot>)>();
        let mem0 = memory_kib();
        let t0 = Instant::now();
        let watch = watch_media(move |s| {
            let _ = tx.send((Instant::now(), SystemTime::now(), s));
        })
        .unwrap();
        let first = rx.recv_timeout(Duration::from_secs(5));
        println!(
            "watch_media: first snapshot {:?} after start",
            first.as_ref().map(|(at, _, _)| at.duration_since(t0))
        );
        // Our own handlers, to see which of the four events actually fire.
        let counts: std::sync::Arc<[std::sync::atomic::AtomicU32; 4]> = Default::default();
        let hit = |i: usize| {
            let c = counts.clone();
            move || {
                c[i].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        };
        let (h0, h1, h2, h3) = (hit(0), hit(1), hit(2), hit(3));
        let m = manager().unwrap();
        let tok0 = m
            .CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
                h0();
                Ok(())
            }))
            .unwrap();
        let session = current_session(&m).unwrap();
        let toks = session.as_ref().map(|s| {
            let a = s.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
                h1();
                Ok(())
            }));
            let b = s.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
                h2();
                Ok(())
            }));
            let c = s.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| {
                h3();
                Ok(())
            }));
            (a.unwrap(), b.unwrap(), c.unwrap())
        });
        let cpu0 = cpu_time();
        let w0 = Instant::now();
        let mut events = Vec::new();
        while let Some(left) = Duration::from_secs(30).checked_sub(w0.elapsed()) {
            match rx.recv_timeout(left) {
                Ok(e) => events.push(e),
                Err(_) => break,
            }
        }
        let cpu = cpu_time() - cpu0;
        let wall = w0.elapsed();
        let mem1 = memory_kib();
        m.RemoveCurrentSessionChanged(tok0).unwrap();
        if let (Some(s), Some((a, b, c))) = (&session, toks) {
            s.RemoveMediaPropertiesChanged(a).unwrap();
            s.RemovePlaybackInfoChanged(b).unwrap();
            s.RemoveTimelinePropertiesChanged(c).unwrap();
        }
        let kinds: Vec<u32> = counts
            .iter()
            .map(|c| c.load(std::sync::atomic::Ordering::Relaxed))
            .collect();
        println!("raw events (session changed, properties, playback, timeline): {kinds:?}");
        drop(watch);
        let mem2 = memory_kib();
        let lat: Vec<_> = events
            .iter()
            .filter_map(|(_, now, s)| now.duration_since(s.as_ref()?.position_at?).ok())
            .collect();
        println!(
            "window {wall:?}: {} events, cpu {cpu:?} ({:.3}% of one core)",
            events.len(),
            cpu.as_secs_f64() / wall.as_secs_f64() * 100.0
        );
        println!("now - LastUpdatedTime per event: {lat:?}");
        for (_, _, s) in &events {
            println!("  event: {s:?}");
        }
        println!("memory KiB at test start (before any WinRT): {mem_start:?}");
        println!(
            "memory KiB (ws, private): before {mem0:?}, after 30 s {mem1:?}, after drop {mem2:?}"
        );
    }
}
