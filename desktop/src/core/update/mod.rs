//! User-initiated update check (ADR-019, Proposta): which GitHub Release is newer, which
//! assets to fetch and what the published `SHA256SUMS` says. Pure: no network, no file system.

use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

use serde::Deserialize;

/// The only place that names the repository the updater trusts.
pub const GITHUB_OWNER: &str = "Victorkaue333";
pub const GITHUB_REPO: &str = "WinMcDock";

/// Generic agent: GitHub requires one; it carries no machine or user data.
pub const USER_AGENT: &str = "WinMcDock-Updater";
/// Release asset the updater installs: the raw exe, so no unzip is needed.
pub const EXE_ASSET: &str = "windock.exe";
/// Release asset with one `sha256  name` line per artifact (ADR-011, ADR-014).
pub const SUMS_ASSET: &str = "SHA256SUMS";
/// Passed to the relaunched exe as `--after-update=<old pid>`.
pub const AFTER_UPDATE_FLAG: &str = "--after-update";

pub const MAX_RELEASE_JSON_BYTES: u64 = 1 << 20;
pub const MAX_SUMS_BYTES: u64 = 64 << 10;
pub const MAX_EXE_BYTES: u64 = 64 << 20;

#[derive(Debug, thiserror::Error)]
pub enum UpdateError {
    #[error("invalid version `{0}`")]
    InvalidVersion(String),
    #[error("release response is not valid: {0}")]
    BadReleaseJson(String),
    #[error("release has no `{0}` asset")]
    MissingAsset(&'static str),
    #[error("download URL is outside the trusted repository")]
    UntrustedUrl,
    #[error("asset is empty or larger than allowed")]
    TooLarge,
    #[error("downloaded size differs from the release")]
    SizeMismatch,
    #[error("SHA256SUMS has no valid line for `{0}`")]
    ChecksumMissing(&'static str),
    #[error("SHA-256 of the download does not match SHA256SUMS")]
    ChecksumMismatch,
    #[error("GitHub refused the request (rate limit)")]
    RateLimited,
    #[error("no published release found")]
    NotFound,
    #[error("unexpected HTTP status {0}")]
    HttpStatus(u32),
    #[error("{api} failed with code {code:#x}")]
    Os { api: &'static str, code: i32 },
    #[error("the folder of the exe is not writable")]
    NotWritable,
    #[error("rollback failed; the previous version is kept as *.old.exe: {0}")]
    RollbackFailed(#[source] std::io::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// `https://api.github.com/repos/<owner>/<repo>/releases/latest`.
pub fn latest_release_url() -> String {
    format!("https://api.github.com/repos/{GITHUB_OWNER}/{GITHUB_REPO}/releases/latest")
}

/// Every asset URL the updater accepts starts with this.
pub fn download_prefix() -> String {
    format!("https://github.com/{GITHUB_OWNER}/{GITHUB_REPO}/releases/download/")
}

/// Splits an `https://host/path` URL for WinHTTP. No port, user info or odd host characters.
pub fn split_https_url(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix("https://")?;
    let slash = rest.find('/')?;
    let (host, path) = rest.split_at(slash);
    let host_ok = !host.is_empty()
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-');
    let path_ok = !path
        .bytes()
        .any(|b| b.is_ascii_whitespace() || b.is_ascii_control());
    (host_ok && path_ok).then_some((host, path))
}

fn is_trusted_asset_url(url: &str) -> bool {
    url.starts_with(&download_prefix()) && !url.contains("..") && split_https_url(url).is_some()
}

// ---- SemVer 2.0 precedence ----

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum PreId {
    // Declared first: numeric identifiers sort before alphanumeric ones (SemVer §11.4.3).
    Num(u64),
    Alpha(String),
}

/// `MAJOR.MINOR.PATCH[-pre][+build]`, optional leading `v`. Build metadata is dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pre: Vec<PreId>,
}

impl Version {
    pub fn is_prerelease(&self) -> bool {
        !self.pre.is_empty()
    }
}

fn numeric(s: &str) -> Option<u64> {
    let leading_zero = s.len() > 1 && s.starts_with('0');
    if s.is_empty() || leading_zero || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

impl FromStr for Version {
    type Err = UpdateError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bad = || UpdateError::InvalidVersion(s.to_owned());
        let body = s.strip_prefix(['v', 'V']).unwrap_or(s);
        let body = body.split_once('+').map_or(body, |(v, _build)| v);
        let (core, pre) = match body.split_once('-') {
            Some((c, p)) => (c, Some(p)),
            None => (body, None),
        };
        let mut parts = core.split('.');
        let (Some(ma), Some(mi), Some(pa), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(bad());
        };
        let pre = match pre {
            None => Vec::new(),
            Some(p) => p
                .split('.')
                .map(|id| {
                    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                    {
                        None
                    } else if id.bytes().all(|b| b.is_ascii_digit()) {
                        numeric(id).map(PreId::Num)
                    } else {
                        Some(PreId::Alpha(id.to_owned()))
                    }
                })
                .collect::<Option<Vec<_>>>()
                .ok_or_else(bad)?,
        };
        Ok(Self {
            major: numeric(ma).ok_or_else(bad)?,
            minor: numeric(mi).ok_or_else(bad)?,
            patch: numeric(pa).ok_or_else(bad)?,
            pre,
        })
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        for (i, id) in self.pre.iter().enumerate() {
            f.write_str(if i == 0 { "-" } else { "." })?;
            match id {
                PreId::Num(n) => write!(f, "{n}")?,
                PreId::Alpha(a) => f.write_str(a)?,
            }
        }
        Ok(())
    }
}

// ---- GitHub release model (only the fields used) ----

#[derive(Debug, Clone, Deserialize)]
pub struct Release {
    pub tag_name: String,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub browser_download_url: String,
    pub size: u64,
}

pub fn parse_release(json: &[u8]) -> Result<Release, UpdateError> {
    serde_json::from_slice(json).map_err(|e| UpdateError::BadReleaseJson(e.to_string()))
}

/// A newer stable release with both assets present and their URLs inside the trusted repo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateOffer {
    pub version: Version,
    /// Release page for "Ver novidades"; built from the tag, never taken from the response.
    pub page_url: String,
    pub exe: ReleaseAsset,
    pub sums: ReleaseAsset,
}

/// `Ok(None)` when the release is not strictly newer (no downgrade, no reinstall) or is a
/// draft/prerelease.
pub fn select_update(
    release: &Release,
    current: &Version,
) -> Result<Option<UpdateOffer>, UpdateError> {
    if release.draft || release.prerelease {
        return Ok(None);
    }
    let version: Version = release.tag_name.parse()?;
    if version <= *current {
        return Ok(None);
    }
    let find = |name: &'static str, cap: u64| -> Result<ReleaseAsset, UpdateError> {
        let asset = release
            .assets
            .iter()
            .find(|a| a.name == name)
            .ok_or(UpdateError::MissingAsset(name))?;
        if !is_trusted_asset_url(&asset.browser_download_url) {
            return Err(UpdateError::UntrustedUrl);
        }
        if asset.size == 0 || asset.size > cap {
            return Err(UpdateError::TooLarge);
        }
        Ok(asset.clone())
    };
    Ok(Some(UpdateOffer {
        page_url: format!(
            "https://github.com/{GITHUB_OWNER}/{GITHUB_REPO}/releases/tag/{}",
            release.tag_name
        ),
        exe: find(EXE_ASSET, MAX_EXE_BYTES)?,
        sums: find(SUMS_ASSET, MAX_SUMS_BYTES)?,
        version,
    }))
}

// ---- SHA256SUMS ----

fn parse_hex32(s: &str) -> Option<[u8; 32]> {
    let b = s.as_bytes();
    if b.len() != 64 {
        return None;
    }
    let nibble = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = (nibble(b[2 * i])? << 4) | nibble(b[2 * i + 1])?;
    }
    Some(out)
}

/// Digest for `name` in a `sha256sum` file (`hex  name` or `hex *name`). A malformed or
/// repeated line for `name` is refused rather than guessed.
pub fn expected_sha256(sums: &str, name: &'static str) -> Result<[u8; 32], UpdateError> {
    let mut found = None;
    for line in sums.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let Some((hash, file)) = line.split_once(char::is_whitespace) else {
            continue;
        };
        let file = file.trim_start();
        let file = file.strip_prefix('*').unwrap_or(file);
        if file != name {
            continue;
        }
        if found.is_some() {
            return Err(UpdateError::ChecksumMissing(name));
        }
        found = Some(parse_hex32(hash).ok_or(UpdateError::ChecksumMissing(name))?);
    }
    found.ok_or(UpdateError::ChecksumMissing(name))
}

// ---- relaunch flag ----

/// `--after-update=<pid>` for the relaunched process.
pub fn after_update_arg(old_pid: u32) -> String {
    format!("{AFTER_UPDATE_FLAG}={old_pid}")
}

/// PID of the process that just replaced the exe, if this run was started by the updater.
pub fn after_update_pid<I, S>(args: I) -> Option<u32>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter().find_map(|a| {
        a.as_ref()
            .strip_prefix(AFTER_UPDATE_FLAG)?
            .strip_prefix('=')?
            .parse()
            .ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        s.parse().unwrap()
    }

    #[test]
    fn semver_precedence_matches_the_spec_example() {
        // SemVer 2.0 §11: 1.0.0-alpha < alpha.1 < alpha.beta < beta < beta.2 < beta.11 < rc.1 < 1.0.0
        let ordered = [
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-beta.2",
            "1.0.0-beta.11",
            "1.0.0-rc.1",
            "1.0.0",
            "1.0.1",
            "1.1.0",
            "2.0.0",
        ];
        for pair in ordered.windows(2) {
            assert!(v(pair[0]) < v(pair[1]), "{} < {}", pair[0], pair[1]);
        }
    }

    #[test]
    fn numeric_parts_compare_as_numbers_not_text() {
        assert!(v("0.10.0") > v("0.9.9"));
        assert!(v("0.1.10") > v("0.1.2"));
    }

    #[test]
    fn leading_v_and_build_metadata_are_ignored() {
        assert_eq!(v("v0.2.0"), v("0.2.0"));
        assert_eq!(v("0.2.0+abc.5"), v("0.2.0"));
        assert_eq!(v("v1.0.0-rc.1+x").to_string(), "1.0.0-rc.1");
    }

    #[test]
    fn malformed_versions_are_refused() {
        for bad in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "01.2.3",
            "1.2.x",
            "1.2.3-",
            "1.2.3-a..b",
            "1.2.3-01",
            "1.2.3-é",
            " 1.2.3",
        ] {
            assert!(bad.parse::<Version>().is_err(), "{bad:?} must not parse");
        }
    }

    fn asset(name: &str) -> ReleaseAsset {
        ReleaseAsset {
            name: name.into(),
            browser_download_url: format!("{}v0.2.0/{name}", download_prefix()),
            size: 1234,
        }
    }

    fn release(tag: &str, assets: Vec<ReleaseAsset>) -> Release {
        Release {
            tag_name: tag.into(),
            draft: false,
            prerelease: false,
            assets,
        }
    }

    #[test]
    fn newer_release_with_both_assets_is_offered() {
        let r = release(
            "v0.2.0",
            vec![
                asset("WinMcDock-0.2.0-windows-x64.zip"),
                asset(EXE_ASSET),
                asset(SUMS_ASSET),
            ],
        );
        let offer = select_update(&r, &v("0.1.0")).unwrap().unwrap();
        assert_eq!(offer.version, v("0.2.0"));
        assert_eq!(offer.exe.name, EXE_ASSET);
        assert_eq!(offer.sums.name, SUMS_ASSET);
        assert!(offer.page_url.ends_with("/releases/tag/v0.2.0"));
    }

    #[test]
    fn same_older_draft_and_prerelease_are_not_offered() {
        let both = || vec![asset(EXE_ASSET), asset(SUMS_ASSET)];
        assert!(
            select_update(&release("v0.1.0", both()), &v("0.1.0"))
                .unwrap()
                .is_none()
        );
        assert!(
            select_update(&release("v0.0.9", both()), &v("0.1.0"))
                .unwrap()
                .is_none()
        );
        let mut draft = release("v0.2.0", both());
        draft.draft = true;
        assert!(select_update(&draft, &v("0.1.0")).unwrap().is_none());
        let mut pre = release("v0.2.0", both());
        pre.prerelease = true;
        assert!(select_update(&pre, &v("0.1.0")).unwrap().is_none());
    }

    #[test]
    fn missing_or_foreign_assets_are_refused() {
        let r = release("v0.2.0", vec![asset(EXE_ASSET)]);
        assert!(matches!(
            select_update(&r, &v("0.1.0")),
            Err(UpdateError::MissingAsset(SUMS_ASSET))
        ));
        for url in [
            "https://evil.example/Victorkaue333/WinMcDock/releases/download/v0.2.0/windock.exe",
            "http://github.com/Victorkaue333/WinMcDock/releases/download/v0.2.0/windock.exe",
            "https://github.com/Other/WinMcDock/releases/download/v0.2.0/windock.exe",
            "https://github.com/Victorkaue333/WinMcDock/releases/download/../../x/windock.exe",
        ] {
            let mut exe = asset(EXE_ASSET);
            exe.browser_download_url = url.into();
            let r = release("v0.2.0", vec![exe, asset(SUMS_ASSET)]);
            assert!(
                matches!(
                    select_update(&r, &v("0.1.0")),
                    Err(UpdateError::UntrustedUrl)
                ),
                "{url}"
            );
        }
        let mut huge = asset(EXE_ASSET);
        huge.size = MAX_EXE_BYTES + 1;
        let r = release("v0.2.0", vec![huge, asset(SUMS_ASSET)]);
        assert!(matches!(
            select_update(&r, &v("0.1.0")),
            Err(UpdateError::TooLarge)
        ));
    }

    #[test]
    fn release_json_parses_with_unknown_fields() {
        let json = br#"{"url":"x","tag_name":"v0.2.0","name":"0.2.0","draft":false,
            "prerelease":false,"body":"notes","assets":[{"id":1,"name":"windock.exe",
            "browser_download_url":"https://github.com/Victorkaue333/WinMcDock/releases/download/v0.2.0/windock.exe",
            "size":5000,"content_type":"application/octet-stream"}]}"#;
        let r = parse_release(json).unwrap();
        assert_eq!(r.tag_name, "v0.2.0");
        assert_eq!(r.assets.len(), 1);
        assert!(parse_release(b"{}").is_err());
        assert!(parse_release(b"not json").is_err());
    }

    const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    #[test]
    fn sums_accept_text_and_binary_mode_and_any_case() {
        let sums = format!(
            "{zero}  WinMcDock-0.2.0-windows-x64.zip\r\n{}  *windock.exe\n",
            ABC.to_uppercase(),
            zero = "0".repeat(64)
        );
        let d = expected_sha256(&sums, EXE_ASSET).unwrap();
        assert_eq!(d[0], 0xba);
        assert_eq!(d[31], 0xad);
        let text = format!("{ABC}  windock.exe");
        assert_eq!(expected_sha256(&text, EXE_ASSET).unwrap(), d);
    }

    #[test]
    fn sums_refuse_missing_malformed_and_duplicate_lines() {
        assert!(expected_sha256("", EXE_ASSET).is_err());
        assert!(expected_sha256(&format!("{ABC}  windock.exe.bak"), EXE_ASSET).is_err());
        assert!(expected_sha256("abc123  windock.exe", EXE_ASSET).is_err());
        assert!(expected_sha256(&format!("{}  windock.exe", "g".repeat(64)), EXE_ASSET).is_err());
        let dup = format!("{ABC}  windock.exe\n{ABC}  windock.exe");
        assert!(expected_sha256(&dup, EXE_ASSET).is_err());
    }

    #[test]
    fn https_urls_split_and_reject_ports_and_userinfo() {
        assert_eq!(
            split_https_url("https://api.github.com/repos/a/b/releases/latest"),
            Some(("api.github.com", "/repos/a/b/releases/latest"))
        );
        for bad in [
            "http://github.com/x",
            "https://github.com",
            "https://github.com:8443/x",
            "https://user@github.com/x",
            "https:///x",
            "https://github.com/a b",
        ] {
            assert!(split_https_url(bad).is_none(), "{bad}");
        }
        assert!(split_https_url(&latest_release_url()).is_some());
    }

    #[test]
    fn after_update_flag_roundtrips() {
        let arg = after_update_arg(4242);
        assert_eq!(after_update_pid(["windock.exe", arg.as_str()]), Some(4242));
        assert_eq!(after_update_pid(["windock.exe"]), None);
        assert_eq!(after_update_pid(["--after-update=x"]), None);
        assert_eq!(after_update_pid(["--after-updatex=1"]), None);
    }
}
