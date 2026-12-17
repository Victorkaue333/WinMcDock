//! Notices for the island (RF-033): which toasts are new since the last read and the line
//! the pill shows. Notification content is user data: callers never log it.

use std::collections::HashSet;
use std::fmt;
use std::time::SystemTime;

/// One toast in the notification center. `Debug` prints lengths only (privacy).
#[derive(Clone, PartialEq, Eq)]
pub struct Notice {
    /// Listener id, stable while the toast stays in the notification center.
    pub id: u32,
    pub app_name: String,
    /// AUMID of the source app, when Windows reports one (used to open it).
    pub app_id: Option<String>,
    /// First text line of the toast (its title).
    pub title: String,
    pub arrived: Option<SystemTime>,
}

impl fmt::Debug for Notice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Notice")
            .field("id", &self.id)
            .field("app_name_len", &self.app_name.len())
            .field("app_id", &self.app_id.is_some())
            .field("title_len", &self.title.len())
            .finish()
    }
}

/// "App · title", or the app alone for a toast without text.
pub fn notice_line(n: &Notice) -> String {
    if n.title.is_empty() {
        n.app_name.clone()
    } else {
        format!("{} · {}", n.app_name, n.title)
    }
}

/// Notices of `list` (newest first) absent from `seen`: the newest one and how many more came
/// with it. `None` when nothing is new.
pub fn fresh<'a>(seen: &HashSet<u32>, list: &'a [Notice]) -> Option<(&'a Notice, usize)> {
    let mut fresh = list.iter().filter(|n| !seen.contains(&n.id));
    let newest = fresh.next()?;
    Some((newest, fresh.count()))
}

/// The pill's line for `newest`, plus the burst count when more arrived in the same read.
pub fn toast_line(newest: &Notice, more: usize) -> String {
    let line = notice_line(newest);
    if more > 0 {
        format!("{line}  +{more}")
    } else {
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notice(id: u32, app: &str, title: &str) -> Notice {
        Notice {
            id,
            app_name: app.into(),
            app_id: None,
            title: title.into(),
            arrived: None,
        }
    }

    #[test]
    fn fresh_is_the_newest_unseen_and_counts_the_rest() {
        let list = [
            notice(4, "Chat", "Oi"),
            notice(3, "Mail", ""),
            notice(1, "Old", "x"),
        ];
        let (newest, more) = fresh(&[1, 2].into(), &list).unwrap();
        assert_eq!((newest.id, more), (4, 1));
        assert_eq!(toast_line(newest, more), "Chat · Oi  +1");
        let (newest, more) = fresh(&[1, 4].into(), &list).unwrap();
        assert_eq!(toast_line(newest, more), "Mail");
        assert!(fresh(&[1, 3, 4].into(), &list).is_none());
    }
}
