//! `updates`: the opt-in update check (ADR-019).

use serde::{Deserialize, Serialize};

/// Update check (ADR-019, RF-034). Off by default: no network call the user did not ask for.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Updates {
    /// One check against GitHub Releases when the app starts.
    pub check_on_start: bool,
}
