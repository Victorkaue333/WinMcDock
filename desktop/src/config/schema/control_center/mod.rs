//! `control_center`: last page and window size of the Control Center.

use serde::{Deserialize, Serialize};

use super::lenient;

/// Size in DIP.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DipSize {
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ControlCenter {
    /// Id of the last page shown; `None` opens the first page.
    pub last_page: Option<String>,
    /// `None` uses [`ControlCenter::DEFAULT_WINDOW_SIZE`].
    #[serde(deserialize_with = "lenient")]
    pub window_size: Option<DipSize>,
}

impl ControlCenter {
    pub const DEFAULT_WINDOW_SIZE: DipSize = DipSize {
        width: 820.0,
        height: 600.0,
    };
    pub const MIN_WINDOW_SIZE: DipSize = DipSize {
        width: 640.0,
        height: 480.0,
    };

    pub fn window_size_or_default(&self) -> DipSize {
        self.window_size.unwrap_or(Self::DEFAULT_WINDOW_SIZE)
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;

    #[test]
    fn control_center_default_size() {
        let c = ControlCenter::default();
        assert_eq!(
            c.window_size_or_default(),
            ControlCenter::DEFAULT_WINDOW_SIZE
        );
    }
}
