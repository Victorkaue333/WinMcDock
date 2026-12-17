//! Island glue (RF-033): the Dock hands its config and the system's theme and motion settings
//! to `application::island`.

use super::App;

impl App {
    /// Called at start, on every config change and on every Windows settings broadcast.
    pub(super) fn sync_island(&self) {
        crate::application::island::apply(
            &self.config,
            self.system_light,
            self.system_reduced_motion,
        );
    }
}
