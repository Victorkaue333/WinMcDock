//! Third-party notifications through `UserNotificationListener` (PoC-11): the island's recent
//! notices. Notification content is user data: never log it (debug-level app names at most).

use std::sync::mpsc;
use std::time::{Duration, SystemTime};

use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::Management::{
    UserNotificationListener, UserNotificationListenerAccessStatus as Status,
};
use windows::UI::Notifications::{KnownNotificationBindings, NotificationKinds};
use windows::Win32::UI::Shell::{
    QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState,
};

use super::os_err;
use crate::platform::{PlatformError, PlatformResult};

/// The user's consent state for reading notifications.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationAccess {
    Allowed,
    Denied,
    /// Never asked.
    Unspecified,
}

fn access(s: Status) -> NotificationAccess {
    match s {
        Status::Allowed => NotificationAccess::Allowed,
        Status::Denied => NotificationAccess::Denied,
        _ => NotificationAccess::Unspecified,
    }
}

fn listener() -> PlatformResult<UserNotificationListener> {
    UserNotificationListener::Current().map_err(os_err("UserNotificationListener::Current"))
}

/// Current consent state; never prompts.
pub fn notification_access() -> PlatformResult<NotificationAccess> {
    listener()?
        .GetAccessStatus()
        .map(access)
        .map_err(os_err("UserNotificationListener::GetAccessStatus"))
}

/// Asks for consent (may show a Windows prompt). `Ok(None)` = no answer within `timeout`.
pub fn request_notification_access(
    timeout: Duration,
) -> PlatformResult<Option<NotificationAccess>> {
    let (tx, rx) = mpsc::channel();
    listener()?
        .RequestAccessAsync()
        .and_then(|op| {
            op.when(move |r| {
                let _ = tx.send(r);
            })
        })
        .map_err(os_err("UserNotificationListener::RequestAccessAsync"))?;
    match rx.recv_timeout(timeout) {
        Ok(r) => r
            .map(|s| Some(access(s)))
            .map_err(os_err("UserNotificationListener::RequestAccessAsync")),
        Err(mpsc::RecvTimeoutError::Timeout) => Ok(None),
        Err(mpsc::RecvTimeoutError::Disconnected) => Err(PlatformError::Os {
            api: "UserNotificationListener::RequestAccessAsync",
            code: 0,
        }),
    }
}

/// Starts a consent request (may show a Windows prompt) without waiting for the answer.
/// UI thread: `RequestAccessAsync` must be called from it.
pub fn ask_notification_access() -> PlatformResult<()> {
    listener()?
        .RequestAccessAsync()
        .map(drop)
        .map_err(os_err("UserNotificationListener::RequestAccessAsync"))
}

/// Display name of the source app of each current toast. Needs `Allowed`. Blocking.
pub fn toast_app_names() -> PlatformResult<Vec<String>> {
    let read = || -> windows::core::Result<Vec<String>> {
        let list = UserNotificationListener::Current()?
            .GetNotificationsAsync(NotificationKinds::Toast)?
            .join()?;
        (0..list.Size()?)
            .map(|i| {
                Ok(list
                    .GetAt(i)?
                    .AppInfo()?
                    .DisplayInfo()?
                    .DisplayName()?
                    .to_string_lossy())
            })
            .collect()
    };
    read().map_err(os_err("UserNotificationListener::GetNotificationsAsync"))
}

pub use crate::core::notice::Notice;

/// Toasts now in the notification center, newest first. Needs `Allowed`. Blocking.
pub fn recent_notices() -> PlatformResult<Vec<Notice>> {
    let read = || -> windows::core::Result<Vec<Notice>> {
        let list = listener_raw()?
            .GetNotificationsAsync(NotificationKinds::Toast)?
            .join()?;
        let mut out = Vec::new();
        for i in 0..list.Size()? {
            let n = list.GetAt(i)?;
            let app = n.AppInfo()?;
            let title = n
                .Notification()
                .and_then(|x| x.Visual())
                .and_then(|v| v.GetBinding(&KnownNotificationBindings::ToastGeneric()?))
                .and_then(|b| b.GetTextElements())
                .and_then(|t| t.GetAt(0))
                .and_then(|t| t.Text())
                .map(|t| t.to_string_lossy())
                .unwrap_or_default();
            out.push(Notice {
                id: n.Id()?,
                app_name: app.DisplayInfo()?.DisplayName()?.to_string_lossy(),
                app_id: app
                    .AppUserModelId()
                    .ok()
                    .map(|a| a.to_string_lossy())
                    .filter(|a| !a.is_empty()),
                title,
                arrived: n
                    .CreationTime()
                    .ok()
                    .and_then(|t| SystemTime::try_from(t).ok()),
            });
        }
        out.sort_by_key(|n| std::cmp::Reverse(n.arrived));
        Ok(out)
    };
    read().map_err(os_err("UserNotificationListener::GetNotificationsAsync"))
}

/// A full-screen app, a D3D full-screen game or presentation mode owns the screen
/// (`SHQueryUserNotificationState`): the island stays out of the way then.
pub fn full_screen_busy() -> PlatformResult<bool> {
    // SAFETY: documented shell query; no pointers cross the call.
    let state = unsafe { SHQueryUserNotificationState() }
        .map_err(os_err("SHQueryUserNotificationState"))?;
    Ok(matches!(
        state,
        QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE
    ))
}

fn listener_raw() -> windows::core::Result<UserNotificationListener> {
    UserNotificationListener::Current()
}

/// Live notice changes; unsubscribes when dropped.
pub struct NoticeWatch {
    listener: UserNotificationListener,
    token: i64,
}

impl Drop for NoticeWatch {
    fn drop(&mut self) {
        if let Err(e) = self.listener.RemoveNotificationChanged(self.token) {
            tracing::debug!(code = e.code().0, "NotificationChanged removal failed");
        }
    }
}

/// Calls `on_change` (from a system thread) whenever a toast is added or removed. Event-driven;
/// may be refused without package identity, then the caller reads on demand instead.
pub fn watch_notices(on_change: impl Fn() + Send + Sync + 'static) -> PlatformResult<NoticeWatch> {
    let listener = listener()?;
    let token = listener
        .NotificationChanged(&TypedEventHandler::new(move |_, _| {
            on_change();
            Ok(())
        }))
        .map_err(os_err("UserNotificationListener::NotificationChanged"))?;
    Ok(NoticeWatch { listener, token })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn describe(r: &PlatformResult<impl std::fmt::Debug>) -> String {
        match r {
            Err(PlatformError::Os { api, code }) => format!("Err {api} HRESULT {code:#010x}"),
            other => format!("{other:?}"),
        }
    }

    /// Passive: reads the current notices (lengths only) and tries to subscribe to changes
    /// for 20 s, counting events. Never prompts, never opens anything.
    #[test]
    #[ignore = "reads the real notification center for ~20 s; run with --ignored"]
    fn real_notices_passive_probe() {
        let t0 = Instant::now();
        let r = recent_notices();
        println!(
            "recent_notices: {} in {:?}",
            r.as_ref()
                .map(Vec::len)
                .map_err(ToString::to_string)
                .err()
                .unwrap_or_else(|| format!("{} notices", r.as_ref().map_or(0, Vec::len))),
            t0.elapsed()
        );
        if let Ok(v) = &r {
            for n in v.iter().take(5) {
                println!("  {n:?}");
            }
        }
        let count = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let c = count.clone();
        let w = watch_notices(move || {
            c.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        });
        println!(
            "watch_notices: {}",
            w.as_ref()
                .map(|_| "subscribed".to_owned())
                .unwrap_or_else(|e| e.to_string())
        );
        std::thread::sleep(Duration::from_secs(20));
        println!(
            "NotificationChanged events in 20 s: {}",
            count.load(std::sync::atomic::Ordering::Relaxed)
        );
        drop(w);
    }

    /// The island's poll for 60 s (12 reads, every 5 s, plus the full-screen query), with this
    /// process's CPU time and working set. Counts only; no notice content is printed.
    #[test]
    #[ignore = "reads the real notification center for 60 s; run with --ignored --nocapture"]
    fn real_poll_cost_60s() {
        use windows::Win32::Foundation::FILETIME;
        use windows::Win32::System::ProcessStatus::{
            GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
        };
        use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
        let cpu = || {
            let (mut c, mut e, mut k, mut u) = Default::default();
            // SAFETY: pseudo-handle of this process; out-params are valid locals.
            unsafe { GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u) }
                .unwrap();
            let t = |f: FILETIME| (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime);
            Duration::from_nanos((t(k) + t(u)) * 100)
        };
        let ws_kib = || {
            let mut m = PROCESS_MEMORY_COUNTERS::default();
            // SAFETY: cb matches the struct passed; pseudo-handle of this process.
            unsafe {
                GetProcessMemoryInfo(
                    GetCurrentProcess(),
                    &mut m,
                    size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
                )
            }
            .unwrap();
            m.WorkingSetSize / 1024
        };
        let (c0, w0, t0) = (cpu(), ws_kib(), Instant::now());
        let (mut ok, mut busy, mut slowest) = (0, 0, Duration::ZERO);
        for _ in 0..12 {
            let r = Instant::now();
            busy += usize::from(full_screen_busy().unwrap_or(false));
            ok += usize::from(recent_notices().is_ok());
            slowest = slowest.max(r.elapsed());
            std::thread::sleep(Duration::from_secs(5));
        }
        let (dc, wall) = (cpu() - c0, t0.elapsed());
        println!(
            "ISLAND_POLL reads_ok={ok}/12 busy={busy} slowest={slowest:?} cpu={dc:?} wall={wall:?} \
             cpu_pct_one_core={:.3} ws_kib {w0}->{}",
            100.0 * dc.as_secs_f64() / wall.as_secs_f64(),
            ws_kib()
        );
    }

    /// Repeatable: `Current()` and `GetAccessStatus()` only, on a thread without COM init
    /// (implicit MTA). Never prompts.
    #[test]
    #[ignore = "queries the real notification listener; run with --ignored"]
    fn real_notification_access_status() {
        let t0 = Instant::now();
        let r = notification_access();
        println!(
            "access status (implicit MTA): {} in {:?}",
            describe(&r),
            t0.elapsed()
        );
    }

    /// Run ONCE on the maintainer's PC: may show a consent prompt (never answered here; 20 s
    /// timeout). From an STA thread, like the Dock's UI thread. Prints counts and name
    /// lengths only.
    #[test]
    #[ignore = "may show a Windows consent prompt; run once by hand"]
    fn real_notification_request_access_once() {
        super::super::ensure_com();
        // Proves the binary has no package identity (expect an error HRESULT).
        match windows::ApplicationModel::Package::Current() {
            Ok(_) => println!("Package::Current: Ok (HAS package identity)"),
            Err(e) => println!("Package::Current: Err HRESULT {:#010x}", e.code().0),
        }
        let before = notification_access();
        println!("STA: status before: {}", describe(&before));
        let t0 = Instant::now();
        let r = request_notification_access(Duration::from_secs(20));
        println!(
            "RequestAccessAsync: {} after {:?}",
            describe(&r),
            t0.elapsed()
        );
        println!("status after: {}", describe(&notification_access()));
        if matches!(notification_access(), Ok(NotificationAccess::Allowed)) {
            let names = toast_app_names();
            println!(
                "toasts: {}",
                describe(&names.map(|n| (n.len(), n.iter().map(String::len).collect::<Vec<_>>())))
            );
        }
    }
}
