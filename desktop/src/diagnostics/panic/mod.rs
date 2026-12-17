//! Panic hook that logs the panic and restores system state (ADR-009, RNF-016).

use std::sync::{Mutex, PoisonError, TryLockError};

static CLEANUPS: Mutex<Vec<fn()>> = Mutex::new(Vec::new());

/// Registers a function run on every panic (any thread), e.g. to show the native taskbar
/// again. Cleanups must be idempotent and must not panic (a panic there aborts).
pub fn register_crash_cleanup(cleanup: fn()) {
    CLEANUPS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(cleanup);
}

/// On every panic: runs the registered cleanups, logs, then chains the previous hook.
pub fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        // Restore first: a stuck log writer must not block it.
        run_crash_cleanups();
        tracing::error!(panic = %info, "panic");
        previous(info);
    }));
}

fn run_crash_cleanups() {
    // try_lock: the panic may have happened while this thread held the lock.
    let cleanups = match CLEANUPS.try_lock() {
        Ok(list) => list.clone(),
        Err(TryLockError::Poisoned(p)) => p.into_inner().clone(),
        Err(TryLockError::WouldBlock) => {
            tracing::error!("crash cleanups skipped: list is locked");
            return;
        }
    };
    for cleanup in cleanups {
        cleanup();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static CALLS: AtomicUsize = AtomicUsize::new(0);

    fn count() {
        CALLS.fetch_add(1, Ordering::SeqCst);
    }

    #[test]
    fn every_panic_runs_cleanups() {
        register_crash_cleanup(count);
        install_panic_hook();
        for _ in 0..2 {
            let joined = std::thread::spawn(|| panic!("test panic")).join();
            assert!(joined.is_err());
        }
        assert_eq!(CALLS.load(Ordering::SeqCst), 2);
    }
}
