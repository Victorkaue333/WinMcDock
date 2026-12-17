//! Drag and drop on the Dock: when a press becomes a drag, where a dragged app would land,
//! and the insertion index among the pins. Positions are DIP of the layout being drawn.

use super::{AppId, DockItem};

/// Insertion index for a pointer at `x` (DIP) among slots whose centers are `centers`.
pub fn insertion_index(centers: &[f32], x: f32) -> usize {
    centers.iter().filter(|c| **c < x).count()
}

/// The pointer has left the Dock upwards far enough to unpin on release (DIP above the
/// capsule top).
pub fn leaves_dock(above_capsule_dip: f32, icon_size: f32) -> bool {
    above_capsule_dip > icon_size * 0.9
}

/// Pointer travel (physical px) before a press on an app becomes a drag; below it the
/// release is still a click.
pub const DRAG_THRESHOLD_PX: i32 = 4;

pub fn drag_started(dx: i32, dy: i32) -> bool {
    dx.abs().max(dy.abs()) >= DRAG_THRESHOLD_PX
}

/// Where a drag on the Dock would land.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragTarget {
    /// Among the pins at this index (0 = right after Start/Search, which never move).
    Pin(usize),
    /// Over the Lixeira, or dragged up out of the Dock: unpin on release.
    Unpin,
    /// Nothing changes; the item snaps back.
    Stay,
}

/// Layout facts for `drag_target`, in the pointer's x space: DIP of the layout being drawn
/// (magnified), so the index follows what the user sees, not the unmagnified slots.
#[derive(Debug, Clone, PartialEq)]
pub struct DragZones {
    /// Centres of the pinned items other than the dragged one, in order.
    pub pins: Vec<f32>,
    /// Left edge of each of those pins (drop marker position).
    pub pin_lefts: Vec<f32>,
    /// Right edge of the pinned zone: end of the last pin (or of Start/Search) plus half a
    /// gap. Running apps dropped left of it get pinned.
    pub pins_end: f32,
    /// Lixeira slot `[left, right)`, when shown.
    pub trash: Option<(f32, f32)>,
}

impl DragZones {
    /// `item_x`/`item_size`: the layout being drawn, per item; `gap`: icon spacing, DIP.
    pub fn new(
        items: &[DockItem],
        item_x: &[f32],
        item_size: &[f32],
        gap: f32,
        dragged: Option<&AppId>,
    ) -> Self {
        let half = gap / 2.0;
        let mut z = Self {
            pins: Vec::new(),
            pin_lefts: Vec::new(),
            pins_end: 0.0,
            trash: None,
        };
        let slots = item_x.iter().zip(item_size);
        for (it, (&x, &s)) in items.iter().zip(slots) {
            match it {
                DockItem::Start | DockItem::Search | DockItem::TaskView => {
                    z.pins_end = z.pins_end.max(x + s + half);
                }
                DockItem::App(a) if a.pinned => {
                    z.pins_end = z.pins_end.max(x + s + half);
                    if Some(&a.app_id) != dragged {
                        z.pins.push(x + s / 2.0);
                        z.pin_lefts.push(x - half);
                    }
                }
                DockItem::RecycleBin { .. } => z.trash = Some((x - half, x + s + half)),
                _ => {}
            }
        }
        z
    }

    /// Where the insertion marker for pin index `index` goes.
    pub fn marker(&self, index: usize) -> f32 {
        self.pin_lefts.get(index).copied().unwrap_or(self.pins_end)
    }
}

/// Running apps keep launch order, so an unpinned app only lands when it enters the pinned zone.
pub fn drag_target(x: f32, leaving: bool, pinned: bool, z: &DragZones) -> DragTarget {
    let over_trash = z.trash.is_some_and(|(l, r)| x >= l && x < r);
    if over_trash || leaving {
        return if pinned {
            DragTarget::Unpin
        } else {
            DragTarget::Stay
        };
    }
    if pinned || x < z.pins_end {
        DragTarget::Pin(insertion_index(&z.pins, x))
    } else {
        DragTarget::Stay
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insertion_and_unpin_thresholds() {
        let centers = [10.0, 60.0, 110.0];
        assert_eq!(insertion_index(&centers, 0.0), 0);
        assert_eq!(insertion_index(&centers, 61.0), 2);
        assert_eq!(insertion_index(&centers, 500.0), 3);
        assert!(!leaves_dock(20.0, 44.0));
        assert!(leaves_dock(60.0, 44.0));
        assert!(!drag_started(3, -3), "a small wobble is still a click");
        assert!(drag_started(4, 0));
        assert!(drag_started(0, -5));
    }
}
