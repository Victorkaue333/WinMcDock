//! Accessibility model of the Dock (ADR-022): the flat tree a screen reader sees and the
//! keyboard focus moves. Pure: names come from the caller, rects are already in screen px.

use super::{AppId, DockItem, SystemControlKind};

/// UI Automation control type of a node; the root is always a ToolBar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum A11yRole {
    /// Activatable item (Invoke pattern).
    Button,
    /// Read-only item (the clock).
    ListItem,
}

/// Screen rectangle in physical px.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScreenRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl ScreenRect {
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct A11yNode {
    /// Stable across item changes (part of the UIA runtime id); never the index.
    pub key: u32,
    /// Index in `DockScene::items`.
    pub item: usize,
    pub name: String,
    pub role: A11yRole,
    /// "Aberto, fixado, em primeiro plano" (UIA ItemStatus); empty for non-apps.
    pub status: String,
    pub rect: ScreenRect,
}

/// Whether keyboard focus and the tree include the item. Dividers are decoration.
pub fn focusable(item: &DockItem) -> bool {
    !matches!(item, DockItem::Divider)
}

/// Stable key: FNV-1a of the app identity, fixed small values for the rest.
pub fn item_key(item: &DockItem) -> u32 {
    match item {
        DockItem::Start => 1,
        DockItem::Search => 2,
        DockItem::TaskView => 3,
        DockItem::RecycleBin { .. } => 4,
        DockItem::Settings => 5,
        DockItem::Divider => 6,
        DockItem::Clock => 7,
        DockItem::ShowDesktop => 8,
        // App keys are masked below 0x8000_0000, so the top bit keeps these apart.
        DockItem::Minimized { window, .. } => 0x8000_0000 | (window.0 as u32 & 0x7fff_ffff),
        DockItem::SystemControl(k) => {
            16 + match k {
                SystemControlKind::Volume => 0,
                SystemControlKind::Microphone => 1,
                SystemControlKind::Network => 2,
                SystemControlKind::Language => 3,
                SystemControlKind::Battery => 4,
                SystemControlKind::TrayOverflow => 5,
            }
        }
        // Apps: 256..2^31 (below 256 = fixed keys above; high bit = minimized windows).
        DockItem::App(a) => (fnv1a(a.app_id.as_str()) & 0x7fff_ffff).max(256),
    }
}

fn fnv1a(s: &str) -> u32 {
    s.bytes().fold(0x811c_9dc5u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// Status of an app item in pt-BR; empty for other items.
pub fn status_text(item: &DockItem, foreground: Option<&AppId>) -> String {
    let DockItem::App(a) = item else {
        return String::new();
    };
    let mut parts = Vec::new();
    if a.running {
        parts.push("aberto");
    }
    if a.pinned {
        parts.push("fixado");
    }
    if foreground == Some(&a.app_id) {
        parts.push("em primeiro plano");
    }
    let mut s = parts.join(", ");
    if let Some(first) = s.get(0..1) {
        s.replace_range(0..1, &first.to_uppercase());
    }
    s
}

/// The Dock's children in display order. `label` is the item's visible name (the tooltip
/// text); the clock is named from `clock`. Items without a name are left out.
pub fn build_tree(
    items: &[DockItem],
    label: impl Fn(&DockItem) -> Option<String>,
    clock: &str,
    foreground: Option<&AppId>,
    rects: &[ScreenRect],
) -> Vec<A11yNode> {
    items
        .iter()
        .enumerate()
        .filter(|(_, it)| focusable(it))
        .filter_map(|(i, it)| {
            let (name, role) = match it {
                DockItem::Clock => (
                    format!("Relógio {clock}").trim_end().to_owned(),
                    A11yRole::ListItem,
                ),
                DockItem::Minimized { name, .. } => {
                    (format!("{name} (minimizada)"), A11yRole::Button)
                }
                _ => (label(it)?, A11yRole::Button),
            };
            Some(A11yNode {
                key: item_key(it),
                item: i,
                name,
                role,
                status: status_text(it, foreground),
                rect: rects.get(i).copied().unwrap_or_default(),
            })
        })
        .collect()
}

/// What changed between two published trees, for the UIA events to raise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeChange {
    None,
    /// Same children; names, states or rects differ (property change).
    Values,
    /// Children added, removed or reordered.
    Structure,
}

pub fn diff(old: &[A11yNode], new: &[A11yNode]) -> TreeChange {
    if old.len() != new.len() || old.iter().zip(new).any(|(a, b)| a.key != b.key) {
        TreeChange::Structure
    } else if old != new {
        TreeChange::Values
    } else {
        TreeChange::None
    }
}

/// A keyboard move in focus mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusMove {
    Next,
    Previous,
    First,
    Last,
}

/// Next focused item index, skipping dividers; stops at the ends (no wrap, like the
/// macOS Dock). From no focus, Next/First land on the first item and Previous/Last on the last.
pub fn move_focus(items: &[DockItem], from: Option<usize>, mv: FocusMove) -> Option<usize> {
    let ok = |i: &usize| items.get(*i).is_some_and(focusable);
    let first = (0..items.len()).find(ok);
    let last = (0..items.len()).rev().find(ok);
    match (mv, from) {
        (FocusMove::First, _) | (FocusMove::Next, None) => first,
        (FocusMove::Last, _) | (FocusMove::Previous, None) => last,
        (FocusMove::Next, Some(f)) => (f + 1..items.len())
            .find(ok)
            .or(Some(f).filter(ok))
            .or(last),
        (FocusMove::Previous, Some(f)) => (0..f.min(items.len()))
            .rev()
            .find(ok)
            .or(Some(f).filter(ok))
            .or(first),
    }
}

/// Index of the item with `key` now, for focus that follows an item across list changes.
pub fn index_of_key(items: &[DockItem], key: u32) -> Option<usize> {
    items
        .iter()
        .position(|it| focusable(it) && item_key(it) == key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::AppItem;

    fn app(id: &str, name: &str, pinned: bool, running: bool) -> DockItem {
        DockItem::App(AppItem {
            app_id: AppId::from_app_user_model_id(id),
            display_name: name.into(),
            pinned,
            running,
            windows: Vec::new(),
            attention: false,
        })
    }

    fn items() -> Vec<DockItem> {
        vec![
            DockItem::Start,
            app("a.edge", "Edge", true, true),
            app("b.code", "Code", false, true),
            DockItem::Divider,
            DockItem::SystemControl(SystemControlKind::Volume),
            DockItem::Clock,
        ]
    }

    fn label(it: &DockItem) -> Option<String> {
        match it {
            DockItem::Start => Some("Iniciar".into()),
            DockItem::App(a) => Some(a.display_name.clone()),
            DockItem::SystemControl(_) => Some("Volume: 62%".into()),
            _ => None,
        }
    }

    #[test]
    fn tree_has_names_roles_and_order_without_dividers() {
        let its = items();
        let rects: Vec<ScreenRect> = (0..its.len() as i32)
            .map(|i| ScreenRect {
                x: i * 10,
                y: 0,
                width: 10,
                height: 10,
            })
            .collect();
        let t = build_tree(&its, label, "10:31", None, &rects);
        let names: Vec<&str> = t.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(
            names,
            ["Iniciar", "Edge", "Code", "Volume: 62%", "Relógio 10:31"]
        );
        assert_eq!(t[4].role, A11yRole::ListItem);
        assert!(t[..4].iter().all(|n| n.role == A11yRole::Button));
        assert_eq!(t[3].item, 4);
        assert_eq!(t[3].rect.x, 40);
    }

    #[test]
    fn app_states_are_spoken() {
        let its = items();
        let fg = AppId::from_app_user_model_id("a.edge");
        let t = build_tree(&its, label, "", Some(&fg), &[]);
        assert_eq!(t[1].status, "Aberto, fixado, em primeiro plano");
        assert_eq!(t[2].status, "Aberto");
        assert_eq!(t[0].status, "");
        assert_eq!(t[4].name, "Relógio");
    }

    #[test]
    fn keys_are_stable_and_distinct() {
        let its = items();
        let keys: Vec<u32> = its.iter().map(item_key).collect();
        let mut uniq = keys.clone();
        uniq.sort_unstable();
        uniq.dedup();
        assert_eq!(uniq.len(), keys.len());
        assert_eq!(
            item_key(&app("a.edge", "Other name", false, false)),
            keys[1]
        );
        assert!(keys[1..3].iter().all(|k| (256..0x8000_0000).contains(k)));
    }

    #[test]
    fn minimized_window_keys_never_meet_app_keys() {
        let min = |w: u64| DockItem::Minimized {
            window: crate::core::WindowId(w),
            app_id: AppId::from_app_user_model_id("a.edge"),
            name: "Edge".into(),
        };
        assert!(item_key(&min(0x1234)) >= 0x8000_0000);
        assert_ne!(item_key(&min(1)), item_key(&min(2)));
    }

    #[test]
    fn diff_tells_structure_from_values() {
        let its = items();
        let a = build_tree(&its, label, "10:31", None, &[]);
        let b = build_tree(&its, label, "10:32", None, &[]);
        assert_eq!(diff(&a, &a), TreeChange::None);
        assert_eq!(diff(&a, &b), TreeChange::Values);
        assert_eq!(diff(&a, &a[1..]), TreeChange::Structure);
    }

    #[test]
    fn focus_moves_skip_dividers_and_stop_at_ends() {
        let its = items();
        assert_eq!(move_focus(&its, None, FocusMove::Next), Some(0));
        assert_eq!(move_focus(&its, None, FocusMove::Previous), Some(5));
        assert_eq!(move_focus(&its, Some(2), FocusMove::Next), Some(4));
        assert_eq!(move_focus(&its, Some(4), FocusMove::Previous), Some(2));
        assert_eq!(move_focus(&its, Some(5), FocusMove::Next), Some(5));
        assert_eq!(move_focus(&its, Some(0), FocusMove::Previous), Some(0));
        assert_eq!(move_focus(&its, Some(2), FocusMove::First), Some(0));
        assert_eq!(move_focus(&its, Some(2), FocusMove::Last), Some(5));
        assert_eq!(move_focus(&[], None, FocusMove::Next), None);
        // Stale index after the list shrank lands on a valid item.
        assert_eq!(move_focus(&its[..2], Some(9), FocusMove::Next), Some(1));
        assert_eq!(move_focus(&its[..2], Some(9), FocusMove::Previous), Some(1));
    }

    #[test]
    fn focus_follows_the_item_by_key() {
        let its = items();
        let k = item_key(&its[2]);
        assert_eq!(index_of_key(&its[1..], k), Some(1));
        assert_eq!(index_of_key(&its[..1], k), None);
    }
}
