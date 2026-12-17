//! Local log file with size-based rotation (RNF-014). Nothing leaves the machine.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tracing::level_filters::LevelFilter;

use super::DiagnosticsError;

pub const LOG_FILE_NAME: &str = "windock.log";
const MAX_BYTES: u64 = 2 * 1024 * 1024;
const KEEP_ROTATED: u32 = 3;

/// Installs the global subscriber writing to `<dir>/windock.log`.
/// `level` is the raw value of `WINMCDOCK_LOG` (trace|debug|info|warn|error|off).
///
/// Privacy: window titles and user paths are logged only at debug/trace.
pub fn init_logging(dir: &Path, level: Option<&str>) -> Result<(), DiagnosticsError> {
    fs::create_dir_all(dir).map_err(DiagnosticsError::LogFile)?;
    let file = RotatingFile::open(dir.join(LOG_FILE_NAME), MAX_BYTES, KEEP_ROTATED)
        .map_err(DiagnosticsError::LogFile)?;
    tracing_subscriber::fmt()
        .with_writer(Mutex::new(file))
        .with_max_level(parse_level(level))
        .try_init()
        .map_err(|_| DiagnosticsError::AlreadyInitialized)
}

/// Unknown or missing values mean `info`.
pub fn parse_level(value: Option<&str>) -> LevelFilter {
    match value.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        Some("off") => LevelFilter::OFF,
        Some("error") => LevelFilter::ERROR,
        Some("warn") => LevelFilter::WARN,
        Some("debug") => LevelFilter::DEBUG,
        Some("trace") => LevelFilter::TRACE,
        _ => LevelFilter::INFO,
    }
}

/// Append-only file that shifts itself to `.1`, `.2`, ... once it would exceed `max_bytes`.
pub(crate) struct RotatingFile {
    path: PathBuf,
    file: Option<File>,
    written: u64,
    max_bytes: u64,
    keep: u32,
}

impl RotatingFile {
    pub(crate) fn open(path: PathBuf, max_bytes: u64, keep: u32) -> io::Result<Self> {
        let mut this = Self {
            path,
            file: None,
            written: 0,
            max_bytes,
            keep,
        };
        this.reopen()?;
        if this.written >= max_bytes {
            this.rotate()?;
        }
        Ok(this)
    }

    fn reopen(&mut self) -> io::Result<()> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        self.written = file.metadata()?.len();
        self.file = Some(file);
        Ok(())
    }

    fn rotated(&self, n: u32) -> PathBuf {
        let mut name = self.path.as_os_str().to_owned();
        name.push(format!(".{n}"));
        PathBuf::from(name)
    }

    fn rotate(&mut self) -> io::Result<()> {
        // Windows cannot rename an open file: close it first.
        self.file = None;
        for n in (1..self.keep).rev() {
            // Gaps in the chain (first rotations) are expected; rename replaces the target.
            let _ = fs::rename(self.rotated(n), self.rotated(n + 1));
        }
        let renamed = fs::rename(&self.path, self.rotated(1));
        self.reopen()?;
        if renamed.is_err() {
            // Keep appending; retry only after another full chunk instead of on every line.
            self.written = 0;
        }
        renamed
    }
}

impl Write for RotatingFile {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.written > 0 && self.written + buf.len() as u64 > self.max_bytes {
            // A failed rotation still leaves a usable file; the line is not lost.
            let _ = self.rotate();
        }
        if self.file.is_none() {
            self.reopen()?;
        }
        let file = self
            .file
            .as_mut()
            .ok_or_else(|| io::Error::other("log file closed"))?;
        let n = file.write(buf)?;
        self.written += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.as_mut().map_or(Ok(()), File::flush)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_parsing() {
        assert_eq!(parse_level(None), LevelFilter::INFO);
        assert_eq!(parse_level(Some(" DEBUG ")), LevelFilter::DEBUG);
        assert_eq!(parse_level(Some("bogus")), LevelFilter::INFO);
        assert_eq!(parse_level(Some("off")), LevelFilter::OFF);
    }

    #[test]
    fn rotates_by_size_and_keeps_three() {
        let dir = std::env::temp_dir().join(format!("winmcdock-log-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join(LOG_FILE_NAME);

        let mut f = RotatingFile::open(path.clone(), 10, 3).unwrap();
        for i in 0..6 {
            f.write_all(format!("line-{i}-xx\n").as_bytes()).unwrap();
        }
        drop(f);

        let mut names: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(
            names,
            [
                "windock.log",
                "windock.log.1",
                "windock.log.2",
                "windock.log.3"
            ]
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "line-5-xx\n");
        assert_eq!(
            fs::read_to_string(dir.join("windock.log.1")).unwrap(),
            "line-4-xx\n"
        );

        // Reopening an oversized file rotates immediately.
        fs::write(&path, "x".repeat(20)).unwrap();
        let f = RotatingFile::open(path.clone(), 10, 3).unwrap();
        drop(f);
        assert_eq!(fs::read_to_string(&path).unwrap(), "");
        let _ = fs::remove_dir_all(&dir);
    }
}
