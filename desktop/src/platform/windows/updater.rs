//! In-place update of the portable exe (ADR-019, Proposta; not wired to the UI yet).
//! Every function blocks: call it from a worker thread, never from the UI thread (ADR-012).
//! Nothing here runs unless the user asked for it; no data beyond the HTTPS request is sent.

use std::ffi::c_void;
use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use tracing::{info, warn};
use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
use windows::Win32::Networking::WinHttp::{
    INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
    WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle, WinHttpConnect,
    WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
    WinHttpSendRequest, WinHttpSetTimeouts,
};
use windows::Win32::Security::Cryptography::{
    BCRYPT_HASH_HANDLE, BCRYPT_SHA256_ALG_HANDLE, BCryptCreateHash, BCryptDestroyHash,
    BCryptFinishHash, BCryptHashData,
};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
use windows::core::{HSTRING, PCWSTR, w};

use crate::core::update::{
    self, EXE_ASSET, MAX_EXE_BYTES, MAX_RELEASE_JSON_BYTES, MAX_SUMS_BYTES, Release, UpdateError,
    UpdateOffer,
};

const RESOLVE_TIMEOUT_MS: i32 = 10_000;
const CONNECT_TIMEOUT_MS: i32 = 10_000;
const SEND_TIMEOUT_MS: i32 = 30_000;
const RECEIVE_TIMEOUT_MS: i32 = 30_000;
const CHUNK: usize = 64 * 1024;

fn os_err(api: &'static str) -> impl Fn(windows::core::Error) -> UpdateError {
    move |e| {
        warn!(api, code = e.code().0, "update system call failed");
        UpdateError::Os {
            api,
            code: e.code().0,
        }
    }
}

/// Owns a WinHTTP handle (session, connection or request).
struct Internet(*mut c_void);

impl Internet {
    fn new(handle: *mut c_void, api: &'static str) -> Result<Self, UpdateError> {
        if handle.is_null() {
            return Err(os_err(api)(windows::core::Error::from_thread()));
        }
        Ok(Self(handle))
    }
}

impl Drop for Internet {
    fn drop(&mut self) {
        // SAFETY: the handle is non-null, came from WinHttpOpen/Connect/OpenRequest and is
        // closed exactly once; children are dropped before parents (reverse declaration order).
        if let Err(e) = unsafe { WinHttpCloseHandle(self.0) } {
            warn!(code = e.code().0, "WinHttpCloseHandle failed");
        }
    }
}

/// HTTPS GET into `sink`, refusing bodies over `max_bytes` while streaming. WinHTTP checks
/// the certificate and, by default, never follows an HTTPS → HTTP redirect.
fn http_get(url: &str, max_bytes: u64, sink: &mut impl Write) -> Result<u64, UpdateError> {
    let (host, path) = update::split_https_url(url).ok_or(UpdateError::UntrustedUrl)?;
    let agent = HSTRING::from(update::USER_AGENT);
    // SAFETY: `agent` outlives the call; null proxy name/bypass with automatic proxy.
    let session = Internet::new(
        unsafe {
            WinHttpOpen(
                &agent,
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                PCWSTR::null(),
                PCWSTR::null(),
                0,
            )
        },
        "WinHttpOpen",
    )?;
    // SAFETY: `session` is a live session handle.
    unsafe {
        WinHttpSetTimeouts(
            session.0,
            RESOLVE_TIMEOUT_MS,
            CONNECT_TIMEOUT_MS,
            SEND_TIMEOUT_MS,
            RECEIVE_TIMEOUT_MS,
        )
    }
    .map_err(os_err("WinHttpSetTimeouts"))?;
    let host = HSTRING::from(host);
    // SAFETY: live session handle; `host` outlives the call.
    let connection = Internet::new(
        unsafe { WinHttpConnect(session.0, &host, INTERNET_DEFAULT_HTTPS_PORT, 0) },
        "WinHttpConnect",
    )?;
    let path = HSTRING::from(path);
    // SAFETY: live connection handle; strings outlive the call; null accept-types list.
    let request = Internet::new(
        unsafe {
            WinHttpOpenRequest(
                connection.0,
                w!("GET"),
                &path,
                PCWSTR::null(),
                PCWSTR::null(),
                std::ptr::null(),
                WINHTTP_FLAG_SECURE,
            )
        },
        "WinHttpOpenRequest",
    )?;
    // SAFETY: live request handle; no extra headers and no body.
    unsafe { WinHttpSendRequest(request.0, None, None, 0, 0, 0) }
        .map_err(os_err("WinHttpSendRequest"))?;
    // SAFETY: live request handle; the reserved pointer must be null.
    unsafe { WinHttpReceiveResponse(request.0, std::ptr::null_mut()) }
        .map_err(os_err("WinHttpReceiveResponse"))?;

    let mut status: u32 = 0;
    let mut len = size_of::<u32>() as u32;
    // SAFETY: FLAG_NUMBER writes one u32 into `status`; `len` holds its size.
    unsafe {
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&raw mut status).cast()),
            &mut len,
            std::ptr::null_mut(),
        )
    }
    .map_err(os_err("WinHttpQueryHeaders"))?;
    match status {
        200 => {}
        403 | 429 => return Err(UpdateError::RateLimited),
        404 => return Err(UpdateError::NotFound),
        other => return Err(UpdateError::HttpStatus(other)),
    }

    let mut buf = vec![0u8; CHUNK];
    let mut total: u64 = 0;
    loop {
        let mut read: u32 = 0;
        // SAFETY: `buf` is writable for `buf.len()` bytes; `read` receives the count.
        unsafe { WinHttpReadData(request.0, buf.as_mut_ptr().cast(), CHUNK as u32, &mut read) }
            .map_err(os_err("WinHttpReadData"))?;
        if read == 0 {
            return Ok(total);
        }
        total += u64::from(read);
        if total > max_bytes {
            return Err(UpdateError::TooLarge);
        }
        sink.write_all(&buf[..read as usize])?;
    }
}

/// Asks GitHub once for the latest published release.
pub fn fetch_latest_release() -> Result<Release, UpdateError> {
    let mut body = Vec::new();
    http_get(
        &update::latest_release_url(),
        MAX_RELEASE_JSON_BYTES,
        &mut body,
    )?;
    update::parse_release(&body)
}

/// Owns a CNG hash object.
struct HashObject(BCRYPT_HASH_HANDLE);

impl Drop for HashObject {
    fn drop(&mut self) {
        // SAFETY: the handle came from BCryptCreateHash and is destroyed exactly once.
        if let Err(e) = unsafe { BCryptDestroyHash(self.0) }.ok() {
            warn!(code = e.code().0, "BCryptDestroyHash failed");
        }
    }
}

/// SHA-256 of a file through CNG, read in chunks.
pub fn sha256_file(path: &Path) -> Result<[u8; 32], UpdateError> {
    let mut file = File::open(path)?;
    let mut handle = BCRYPT_HASH_HANDLE::default();
    // SAFETY: the SHA-256 pseudo-handle needs no provider; CNG allocates the hash object.
    unsafe { BCryptCreateHash(BCRYPT_SHA256_ALG_HANDLE, &mut handle, None, None, 0) }
        .ok()
        .map_err(os_err("BCryptCreateHash"))?;
    let hash = HashObject(handle);
    let mut buf = vec![0u8; CHUNK];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        // SAFETY: live hash handle; the slice is valid for the call.
        unsafe { BCryptHashData(hash.0, &buf[..n], 0) }
            .ok()
            .map_err(os_err("BCryptHashData"))?;
    }
    let mut digest = [0u8; 32];
    // SAFETY: live hash handle; SHA-256 output is exactly 32 bytes.
    unsafe { BCryptFinishHash(hash.0, &mut digest, 0) }
        .ok()
        .map_err(os_err("BCryptFinishHash"))?;
    Ok(digest)
}

// ---- files next to the exe ----

fn sibling(exe: &Path, suffix: &str) -> PathBuf {
    let stem = exe
        .file_stem()
        .map_or_else(|| "windock".into(), |s| s.to_string_lossy().into_owned());
    exe.with_file_name(format!("{stem}.{suffix}.exe"))
}

/// Previous version kept during the swap: `windock.old.exe`.
pub fn old_path(exe: &Path) -> PathBuf {
    sibling(exe, "old")
}

/// Download target, verified before it replaces anything: `windock.new.exe`.
pub fn staged_path(exe: &Path) -> PathBuf {
    sibling(exe, "new")
}

fn remove_if_exists(path: &Path) -> std::io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// `NotWritable` for a folder like Program Files, so the UI can offer the manual download.
pub fn ensure_writable(dir: &Path) -> Result<(), UpdateError> {
    let probe = dir.join(".windock-write-probe");
    let _ = remove_if_exists(&probe);
    match OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(file) => {
            drop(file);
            remove_if_exists(&probe)?;
            Ok(())
        }
        Err(e) if e.kind() == ErrorKind::PermissionDenied => Err(UpdateError::NotWritable),
        Err(e) => Err(e.into()),
    }
}

/// Downloads `SHA256SUMS` and the exe of `offer` next to `exe`, checks size and SHA-256 and
/// returns the staged path. Any failure removes the partial file.
pub fn download_verified(offer: &UpdateOffer, exe: &Path) -> Result<PathBuf, UpdateError> {
    let dir = exe.parent().ok_or(UpdateError::NotWritable)?;
    ensure_writable(dir)?;

    let mut sums = Vec::new();
    http_get(&offer.sums.browser_download_url, MAX_SUMS_BYTES, &mut sums)?;
    let sums = String::from_utf8(sums).map_err(|_| UpdateError::ChecksumMissing(EXE_ASSET))?;
    let expected = update::expected_sha256(&sums, EXE_ASSET)?;

    let staged = staged_path(exe);
    remove_if_exists(&staged)?;
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&staged)?;
    let result = (|| {
        let mut out = BufWriter::new(file);
        let size = http_get(&offer.exe.browser_download_url, MAX_EXE_BYTES, &mut out)?;
        out.into_inner().map_err(|e| e.into_error())?.sync_all()?;
        if size != offer.exe.size {
            return Err(UpdateError::SizeMismatch);
        }
        if sha256_file(&staged)? != expected {
            return Err(UpdateError::ChecksumMismatch);
        }
        Ok(())
    })();
    if let Err(e) = result {
        warn!(error = %e, "update download rejected");
        if let Err(rm) = remove_if_exists(&staged) {
            warn!(error = %rm, "partial update file not removed");
        }
        return Err(e);
    }
    info!(version = %offer.version, "update downloaded and verified");
    Ok(staged)
}

// ---- swap, rollback, relaunch ----

/// Moves the running `exe` aside to `*.old.exe` (Windows allows renaming a running image)
/// and puts `staged` in its place. Restores the original if the second move fails.
pub fn swap_in(exe: &Path, staged: &Path) -> Result<(), UpdateError> {
    let old = old_path(exe);
    remove_if_exists(&old)?;
    fs::rename(exe, &old)?;
    if let Err(e) = fs::rename(staged, exe) {
        warn!(error = %e, "new exe not moved into place; restoring");
        fs::rename(&old, exe).map_err(UpdateError::RollbackFailed)?;
        return Err(e.into());
    }
    Ok(())
}

/// Puts `*.old.exe` back over `exe` (the new exe, not running yet).
pub fn roll_back(exe: &Path) -> Result<(), UpdateError> {
    fs::rename(old_path(exe), exe).map_err(UpdateError::RollbackFailed)
}

/// Swaps `staged` in and starts it with `--after-update=<this pid>`; rolls back if it cannot
/// start. On `Ok` the caller exits; the new process waits for that (see `wait_for_exit`).
pub fn install_and_relaunch(exe: &Path, staged: &Path) -> Result<u32, UpdateError> {
    swap_in(exe, staged)?;
    match Command::new(exe)
        .arg(update::after_update_arg(std::process::id()))
        .spawn()
    {
        Ok(child) => {
            info!(pid = child.id(), "updated exe started");
            Ok(child.id())
        }
        Err(e) => {
            warn!(error = %e, "updated exe did not start; rolling back");
            roll_back(exe)?;
            Err(e.into())
        }
    }
}

/// Waits for the process that ran the update to exit, so this one can take the single-instance
/// mutex. `true` if it is gone (or was already gone).
pub fn wait_for_exit(pid: u32, timeout: Duration) -> bool {
    // SAFETY: SYNCHRONIZE-only handle, closed below.
    let Ok(process) = (unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) }) else {
        return true;
    };
    let ms = u32::try_from(timeout.as_millis()).unwrap_or(u32::MAX);
    // SAFETY: live process handle with SYNCHRONIZE access.
    let done = unsafe { WaitForSingleObject(process, ms) } == WAIT_OBJECT_0;
    // SAFETY: the handle came from OpenProcess and is closed exactly once.
    if let Err(e) = unsafe { CloseHandle(process) } {
        warn!(code = e.code().0, "process handle not closed");
    }
    done
}

/// Run at start: removes `*.old.exe` and a stale `*.new.exe`. Failure is logged, never fatal.
pub fn cleanup_after_update(exe: &Path) {
    for path in [old_path(exe), staged_path(exe)] {
        if let Err(e) = remove_if_exists(&path) {
            warn!(error = %e, file = ?path.file_name(), "leftover update file not removed");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static N: AtomicU32 = AtomicU32::new(0);
            let n = N.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("winmcdock-updater-test-{}-{n}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn hex(d: &[u8]) -> String {
        d.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn sha256_matches_known_vectors_across_chunks() {
        let dir = TempDir::new();
        let cases: [(&[u8], &str); 2] = [
            (
                b"",
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            ),
            (
                b"abc",
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            ),
        ];
        for (i, (data, want)) in cases.iter().enumerate() {
            let p = dir.0.join(format!("v{i}"));
            fs::write(&p, data).unwrap();
            assert_eq!(hex(&sha256_file(&p).unwrap()), *want);
        }
        // One million 'a' (FIPS 180-2 vector) spans 16 chunks.
        let p = dir.0.join("million");
        fs::write(&p, vec![b'a'; 1_000_000]).unwrap();
        assert_eq!(
            hex(&sha256_file(&p).unwrap()),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn sibling_paths_keep_the_exe_folder() {
        let exe = Path::new(r"C:\Apps\WinMcDock\windock.exe");
        assert_eq!(
            old_path(exe),
            Path::new(r"C:\Apps\WinMcDock\windock.old.exe")
        );
        assert_eq!(
            staged_path(exe),
            Path::new(r"C:\Apps\WinMcDock\windock.new.exe")
        );
    }

    #[test]
    fn swap_then_roll_back_restores_the_original() {
        let dir = TempDir::new();
        let exe = dir.0.join("windock.exe");
        let staged = staged_path(&exe);
        fs::write(&exe, "v1").unwrap();
        fs::write(&staged, "v2").unwrap();
        fs::write(old_path(&exe), "stale").unwrap();

        swap_in(&exe, &staged).unwrap();
        assert_eq!(fs::read_to_string(&exe).unwrap(), "v2");
        assert_eq!(fs::read_to_string(old_path(&exe)).unwrap(), "v1");
        assert!(!staged.exists());

        roll_back(&exe).unwrap();
        assert_eq!(fs::read_to_string(&exe).unwrap(), "v1");
        assert!(!old_path(&exe).exists());
    }

    #[test]
    fn swap_with_missing_download_leaves_the_exe_untouched() {
        let dir = TempDir::new();
        let exe = dir.0.join("windock.exe");
        fs::write(&exe, "v1").unwrap();
        assert!(swap_in(&exe, &staged_path(&exe)).is_err());
        assert_eq!(fs::read_to_string(&exe).unwrap(), "v1");
        assert!(!old_path(&exe).exists());
    }

    #[test]
    fn relaunch_that_cannot_start_rolls_back() {
        let dir = TempDir::new();
        let exe = dir.0.join("windock.exe");
        let staged = staged_path(&exe);
        fs::write(&exe, "v1").unwrap();
        // Not a PE image: CreateProcess fails with ERROR_BAD_EXE_FORMAT.
        fs::write(&staged, "not an executable").unwrap();
        assert!(install_and_relaunch(&exe, &staged).is_err());
        assert_eq!(fs::read_to_string(&exe).unwrap(), "v1");
        assert!(!old_path(&exe).exists());
    }

    #[test]
    fn cleanup_removes_leftovers_and_tolerates_absence() {
        let dir = TempDir::new();
        let exe = dir.0.join("windock.exe");
        fs::write(old_path(&exe), "old").unwrap();
        fs::write(staged_path(&exe), "new").unwrap();
        cleanup_after_update(&exe);
        assert!(!old_path(&exe).exists() && !staged_path(&exe).exists());
        cleanup_after_update(&exe);
    }

    #[test]
    fn writable_temp_folder_passes_the_probe() {
        let dir = TempDir::new();
        ensure_writable(&dir.0).unwrap();
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 0);
    }

    /// Used as a running dummy process by the tests below; idle unless the env var is set.
    #[test]
    fn sleep_helper() {
        if let Ok(ms) = std::env::var("WINMCDOCK_UPDATER_SLEEP_MS") {
            std::thread::sleep(Duration::from_millis(ms.parse().unwrap_or(0)));
        }
    }

    fn spawn_sleeper(exe: &Path, ms: u64) -> std::process::Child {
        Command::new(exe)
            .args(["--exact", "platform::windows::updater::tests::sleep_helper"])
            .env("WINMCDOCK_UPDATER_SLEEP_MS", ms.to_string())
            .spawn()
            .unwrap()
    }

    #[test]
    fn running_exe_can_be_swapped_and_rolled_back() {
        let dir = TempDir::new();
        let exe = dir.0.join("windock.exe");
        fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
        let mut child = spawn_sleeper(&exe, 5_000);
        fs::write(staged_path(&exe), "v2").unwrap();

        let swapped = swap_in(&exe, &staged_path(&exe));
        let rolled = swapped.is_ok().then(|| roll_back(&exe));
        let _ = child.kill();
        let _ = child.wait();
        swapped.unwrap();
        rolled.unwrap().unwrap();
        assert!(fs::metadata(&exe).unwrap().len() > 2);
    }

    #[test]
    fn wait_for_exit_sees_exit_and_times_out_on_a_live_process() {
        let dir = TempDir::new();
        let exe = dir.0.join("sleeper.exe");
        fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
        let mut child = spawn_sleeper(&exe, 5_000);
        assert!(!wait_for_exit(child.id(), Duration::from_millis(50)));
        let _ = child.kill();
        let pid = child.id();
        let _ = child.wait();
        assert!(wait_for_exit(pid, Duration::from_secs(5)));
    }

    /// Calls the GitHub API once. 200 parses; 403 (rate limit) and 404 (private repo or no
    /// release yet) are reported, not failed. Run with `--ignored`.
    #[test]
    #[ignore = "network: one request to api.github.com"]
    fn github_latest_release_responds() {
        match fetch_latest_release() {
            Ok(r) => {
                eprintln!("latest release: {} ({} assets)", r.tag_name, r.assets.len());
                let current: update::Version = env!("CARGO_PKG_VERSION").parse().unwrap();
                eprintln!("offer: {:?}", update::select_update(&r, &current));
            }
            Err(e @ (UpdateError::NotFound | UpdateError::RateLimited)) => {
                eprintln!("github answered: {e}");
            }
            Err(e) => panic!("unexpected: {e}"),
        }
    }
}
