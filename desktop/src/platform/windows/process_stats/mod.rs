//! WinMcDock's own resource use, for the Control Center "Desempenho" page. Read on demand only
//! (the page samples once per second while it is visible); nothing is stored or sent.

use std::time::Duration;

use windows::Win32::Foundation::{CloseHandle, FILETIME};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::ProcessStatus::{
    GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentProcessId, GetProcessHandleCount, GetProcessTimes,
};

use super::os_err;
use crate::platform::PlatformResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessStats {
    /// Bytes in physical memory now (Task Manager "Memória").
    pub working_set: u64,
    /// Committed bytes only this process can use.
    pub private_bytes: u64,
    /// Kernel + user CPU time since the process started, summed over threads.
    pub cpu_time: Duration,
    /// `None` when the process snapshot failed; the other numbers stay valid.
    pub threads: Option<u32>,
    pub handles: u32,
}

/// Reads this process's numbers. The process snapshot (thread count) costs a few ms.
pub fn current() -> PlatformResult<ProcessStats> {
    // SAFETY: the pseudo-handle is always valid for this process and needs no closing.
    let me = unsafe { GetCurrentProcess() };
    let mut mem = PROCESS_MEMORY_COUNTERS_EX {
        cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
        ..Default::default()
    };
    // SAFETY: `cb` announces the EX struct, which `mem` is, so the call may fill all of it.
    unsafe {
        GetProcessMemoryInfo(
            me,
            &mut mem as *mut PROCESS_MEMORY_COUNTERS_EX as *mut PROCESS_MEMORY_COUNTERS,
            mem.cb,
        )
    }
    .map_err(os_err("GetProcessMemoryInfo"))?;
    let (mut created, mut exited, mut kernel, mut user) = Default::default();
    // SAFETY: valid process handle; four valid out pointers.
    unsafe { GetProcessTimes(me, &mut created, &mut exited, &mut kernel, &mut user) }
        .map_err(os_err("GetProcessTimes"))?;
    let mut handles = 0u32;
    // SAFETY: valid process handle and out pointer.
    unsafe { GetProcessHandleCount(me, &mut handles) }.map_err(os_err("GetProcessHandleCount"))?;
    Ok(ProcessStats {
        working_set: mem.WorkingSetSize as u64,
        private_bytes: mem.PrivateUsage as u64,
        cpu_time: filetime(kernel) + filetime(user),
        threads: thread_count(),
        handles,
    })
}

/// FILETIME as a duration: 100 ns units.
fn filetime(t: FILETIME) -> Duration {
    let ticks = (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
    Duration::from_nanos(ticks.saturating_mul(100))
}

fn thread_count() -> Option<u32> {
    // SAFETY: no pointers; the returned handle is closed below.
    let snap = match unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) } {
        Ok(h) => h,
        Err(e) => {
            tracing::debug!(error = %e, "process snapshot failed; thread count unknown");
            return None;
        }
    };
    // SAFETY: no pointers.
    let pid = unsafe { GetCurrentProcessId() };
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut found = None;
    // SAFETY: `snap` is a valid snapshot and `entry.dwSize` is set, as both calls require.
    let mut ok = unsafe { Process32FirstW(snap, &mut entry) }.is_ok();
    while ok {
        if entry.th32ProcessID == pid {
            found = Some(entry.cntThreads);
            break;
        }
        // SAFETY: as above.
        ok = unsafe { Process32NextW(snap, &mut entry) }.is_ok();
    }
    // SAFETY: `snap` came from CreateToolhelp32Snapshot and is closed once.
    if let Err(e) = unsafe { CloseHandle(snap) } {
        tracing::debug!(error = %e, "process snapshot handle not closed");
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filetime_is_100ns_units() {
        let t = FILETIME {
            dwLowDateTime: 10_000_000,
            dwHighDateTime: 0,
        };
        assert_eq!(filetime(t), Duration::from_secs(1));
        let big = FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 1,
        };
        assert_eq!(filetime(big), Duration::from_nanos((1u64 << 32) * 100));
    }

    #[test]
    fn reads_own_numbers() {
        let s = current().unwrap();
        assert!(s.working_set > 0 && s.private_bytes > 0 && s.handles > 0);
        assert!(s.threads.is_some_and(|n| n >= 1));
    }
}
