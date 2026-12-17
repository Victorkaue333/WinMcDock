//! Update status for the "Sobre e atualizações" page (ADR-019). Pure data, no Slint: the
//! pt-BR texts live in `about.slint`, keyed by the codes below.

use crate::core::update::{UpdateError, UpdateOffer};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UpdateView {
    /// Nothing asked yet in this run.
    #[default]
    Idle,
    Checking,
    UpToDate,
    /// GitHub answered 404: no published release yet.
    NoRelease,
    Available {
        version: String,
    },
    /// Downloading, verifying and swapping the exe.
    Installing {
        version: String,
    },
    /// `version` is the offer still on hand (retry and "Ver novidades" stay possible).
    Failed {
        failure: UpdateFailure,
        version: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateFailure {
    Network,
    RateLimited,
    /// The exe folder refuses writes (e.g. Program Files): manual download.
    NotWritable,
    /// Missing asset, bad JSON, size or SHA-256 mismatch, foreign URL: nothing was changed.
    BadRelease,
    /// The previous version stayed as `windock.old.exe`.
    RollbackFailed,
    Other,
}

impl From<&UpdateError> for UpdateFailure {
    fn from(e: &UpdateError) -> Self {
        match e {
            UpdateError::RateLimited => Self::RateLimited,
            UpdateError::Os { .. } | UpdateError::HttpStatus(_) => Self::Network,
            UpdateError::NotWritable => Self::NotWritable,
            // A check maps 404 to `NoRelease` first; here it is an asset gone from the release.
            UpdateError::NotFound
            | UpdateError::InvalidVersion(_)
            | UpdateError::BadReleaseJson(_)
            | UpdateError::MissingAsset(_)
            | UpdateError::UntrustedUrl
            | UpdateError::TooLarge
            | UpdateError::SizeMismatch
            | UpdateError::ChecksumMissing(_)
            | UpdateError::ChecksumMismatch => Self::BadRelease,
            UpdateError::RollbackFailed(_) => Self::RollbackFailed,
            UpdateError::Io(_) => Self::Other,
        }
    }
}

impl UpdateView {
    /// Result of a check: a 404 is "nothing published yet", not an error.
    pub fn after_check(result: &Result<Option<UpdateOffer>, UpdateError>) -> Self {
        match result {
            Ok(Some(offer)) => Self::Available {
                version: offer.version.to_string(),
            },
            Ok(None) => Self::UpToDate,
            Err(UpdateError::NotFound) => Self::NoRelease,
            Err(e) => Self::Failed {
                failure: e.into(),
                version: None,
            },
        }
    }

    /// `true` while a worker runs: a second click is ignored.
    pub fn busy(&self) -> bool {
        matches!(self, Self::Checking | Self::Installing { .. })
    }

    /// (`Settings.update-state`, `Settings.update-version`, `Settings.update-error`).
    pub(super) fn codes(&self) -> (i32, &str, i32) {
        match self {
            Self::Idle => (0, "", 0),
            Self::Checking => (1, "", 0),
            Self::UpToDate => (2, "", 0),
            Self::NoRelease => (3, "", 0),
            Self::Available { version } => (4, version, 0),
            Self::Installing { version } => (5, version, 0),
            Self::Failed { failure, version } => {
                let code = match failure {
                    UpdateFailure::Network => 0,
                    UpdateFailure::RateLimited => 1,
                    UpdateFailure::NotWritable => 2,
                    UpdateFailure::BadRelease => 3,
                    UpdateFailure::RollbackFailed => 4,
                    UpdateFailure::Other => 5,
                };
                (6, version.as_deref().unwrap_or(""), code)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::update::{ReleaseAsset, Version};

    fn offer(v: &str) -> UpdateOffer {
        let asset = ReleaseAsset {
            name: "x".into(),
            browser_download_url: String::new(),
            size: 1,
        };
        UpdateOffer {
            version: v.parse::<Version>().unwrap(),
            page_url: String::new(),
            exe: asset.clone(),
            sums: asset,
        }
    }

    #[test]
    fn check_results_map_to_page_states() {
        assert_eq!(
            UpdateView::after_check(&Ok(Some(offer("0.2.0")))).codes(),
            (4, "0.2.0", 0)
        );
        assert_eq!(UpdateView::after_check(&Ok(None)).codes().0, 2);
        // Private repo or nothing published: friendly state, not an error.
        assert_eq!(
            UpdateView::after_check(&Err(UpdateError::NotFound)),
            UpdateView::NoRelease
        );
        assert_eq!(
            UpdateView::after_check(&Err(UpdateError::RateLimited)).codes(),
            (6, "", 1)
        );
        assert_eq!(
            UpdateView::after_check(&Err(UpdateError::HttpStatus(500))).codes(),
            (6, "", 0)
        );
        assert_eq!(
            UpdateView::after_check(&Err(UpdateError::BadReleaseJson("x".into()))).codes(),
            (6, "", 3)
        );
    }

    #[test]
    fn install_failures_keep_the_offer_version() {
        let v = UpdateView::Failed {
            failure: (&UpdateError::NotWritable).into(),
            version: Some("0.2.0".into()),
        };
        assert_eq!(v.codes(), (6, "0.2.0", 2));
        assert_eq!(
            UpdateFailure::from(&UpdateError::ChecksumMismatch),
            UpdateFailure::BadRelease
        );
        assert_eq!(
            UpdateFailure::from(&UpdateError::RollbackFailed(std::io::Error::other("x"))),
            UpdateFailure::RollbackFailed
        );
    }

    #[test]
    fn only_running_work_is_busy() {
        assert!(UpdateView::Checking.busy());
        assert!(
            UpdateView::Installing {
                version: "1.0.0".into()
            }
            .busy()
        );
        assert!(!UpdateView::Idle.busy());
        assert!(!UpdateView::NoRelease.busy());
    }
}
