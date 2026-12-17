//! Pin list edits from the Control Center ("Itens da Dock"). Indices arrive as the UI's `i32`;
//! anything out of range changes nothing.

use super::PinnedApp;

/// Moves pin `from` to position `to`. Out-of-range or no-op moves change nothing (`false`).
pub fn move_pin(pins: &mut Vec<PinnedApp>, from: i32, to: i32) -> bool {
    let (Ok(from), Ok(to)) = (usize::try_from(from), usize::try_from(to)) else {
        return false;
    };
    if from == to || from >= pins.len() || to >= pins.len() {
        return false;
    }
    let pin = pins.remove(from);
    pins.insert(to, pin);
    true
}

/// Appends `app` to the pins unless an app with the same id is already pinned (same rule as
/// `DockState::pin`).
pub fn add_pin(pins: &mut Vec<PinnedApp>, app: PinnedApp) -> bool {
    if pins.iter().any(|p| p.app_id == app.app_id) {
        return false;
    }
    pins.push(app);
    true
}

/// Removes pin `i`; removing the last one is allowed (empty Dock section).
pub fn remove_pin(pins: &mut Vec<PinnedApp>, i: i32) -> bool {
    match usize::try_from(i) {
        Ok(i) if i < pins.len() => {
            pins.remove(i);
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{AppId, LaunchTarget};
    use std::path::PathBuf;

    fn pin(name: &str) -> PinnedApp {
        PinnedApp {
            app_id: AppId::from_executable_path(name),
            display_name: name.into(),
            target: LaunchTarget::Executable {
                path: PathBuf::from(name),
                args: Vec::new(),
            },
        }
    }

    fn names(pins: &[PinnedApp]) -> Vec<&str> {
        pins.iter().map(|p| p.display_name.as_str()).collect()
    }

    #[test]
    fn pins_move_within_bounds_only() {
        let mut p = vec![pin("a"), pin("b"), pin("c")];
        assert!(move_pin(&mut p, 0, 2));
        assert_eq!(names(&p), ["b", "c", "a"]);
        assert!(move_pin(&mut p, 2, 0));
        assert_eq!(names(&p), ["a", "b", "c"]);
        assert!(move_pin(&mut p, 1, 2));
        assert_eq!(names(&p), ["a", "c", "b"]);
        for (f, t) in [(0, 0), (-1, 0), (0, 3), (3, 0), (0, -1)] {
            assert!(!move_pin(&mut p, f, t));
        }
        assert_eq!(names(&p), ["a", "c", "b"]);
    }

    #[test]
    fn pins_remove_down_to_empty() {
        let mut p = vec![pin("a"), pin("b")];
        assert!(!remove_pin(&mut p, 2));
        assert!(!remove_pin(&mut p, -1));
        assert!(remove_pin(&mut p, 0));
        assert_eq!(names(&p), ["b"]);
        assert!(remove_pin(&mut p, 0));
        assert!(p.is_empty());
        assert!(!remove_pin(&mut p, 0));
    }

    #[test]
    fn pins_add_at_end_once() {
        let mut p = vec![pin("a")];
        assert!(add_pin(&mut p, pin("b")));
        assert!(!add_pin(&mut p, pin("a")));
        assert!(!add_pin(&mut p, pin("b")));
        assert_eq!(names(&p), ["a", "b"]);
    }
}
