//! Auto-hide (RF-013) for the Dock copies, and the frame geometry every Dock window shares.

use std::time::Duration;

use tracing::warn;

use super::{Mirror, MultiDock};
use crate::animation::autohide::{Inputs, Phase, Timing};
use crate::core::BgraFrame;
use crate::platform::{PhysicalRect, SurfaceInput};

/// Rows at the monitor's bottom edge kept hit-testable (alpha 1: invisible but it takes the
/// pointer), so touching the edge reveals a hidden Dock and keeps a shown one there.
const EDGE_PX: u32 = 2;

/// Places a Dock frame for auto-hide. `hidden` is `None` with auto-hide off: frame and bounds
/// stay as they are. Otherwise the frame slides down by `hidden` (0..=1) of the way to the
/// work area's bottom, is cropped or padded to end exactly there, and its last [`EDGE_PX`]
/// rows become the trigger strip; fully hidden, only that strip is left.
pub(in crate::application) fn slide(
    frame: &mut BgraFrame,
    bounds: PhysicalRect,
    work: PhysicalRect,
    hidden: Option<f32>,
) -> PhysicalRect {
    let Some(hidden) = hidden else {
        return bounds;
    };
    let w = frame.width();
    let bottom = work.y + work.height as i32;
    let edge = EDGE_PX as i32;
    let travel = (bottom - edge - bounds.y).max(0);
    let y = (bounds.y + (hidden.clamp(0.0, 1.0) * travel as f32).round() as i32).min(bottom - edge);
    let out_h = (bottom - y) as u32;
    let Some(empty) = BgraFrame::new(0, 0, Vec::new()) else {
        return bounds;
    };
    let mut px = std::mem::replace(frame, empty).into_pixels();
    let row = w as usize * 4;
    // Crops the rows below the edge, or pads with transparent rows down to it.
    px.resize(row * out_h as usize, 0);
    let strip = &mut px[row * (out_h - EDGE_PX) as usize..];
    for p in strip.as_chunks_mut::<4>().0 {
        if p[3] == 0 {
            *p = [0, 0, 0, 1];
        }
    }
    match BgraFrame::new(w, out_h, px) {
        Some(f) => *frame = f,
        None => {
            warn!(w, out_h, "auto-hide frame size mismatch");
            return bounds;
        }
    }
    PhysicalRect {
        x: bounds.x,
        y,
        width: w,
        height: out_h,
    }
}

impl MultiDock {
    /// Pointer over a copy. `true` = only its trigger strip is showing: the input is consumed.
    pub(in crate::application) fn autohide_input(
        &mut self,
        id: crate::platform::MonitorId,
        input: &SurfaceInput,
        enabled: bool,
    ) -> bool {
        let Some(d) = self.mirrors.iter_mut().find(|d| d.monitor.id == id) else {
            return false;
        };
        if !enabled {
            return false;
        }
        match input {
            SurfaceInput::Move { .. } => d.inside = true,
            SurfaceInput::Leave => d.inside = false,
            _ => {}
        }
        edge_only(d)
    }

    /// Advances every copy; each hides on its own. Returns (sliding, next wake, changed).
    pub(in crate::application) fn autohide_update(
        &mut self,
        now: Duration,
        enabled: bool,
        held: bool,
        t: Timing,
    ) -> (bool, Option<Duration>, bool) {
        let (mut sliding, mut wake, mut changed) = (false, None::<Duration>, false);
        for d in &mut self.mirrors {
            let before = d.autohide;
            let inputs = Inputs {
                enabled,
                pointer_inside: d.inside,
                held,
            };
            d.autohide.update(now, inputs, t);
            sliding |= d.autohide.sliding();
            changed |= before != d.autohide;
            if let Some(w) = d.autohide.wake_in(now, t) {
                wake = Some(wake.map_or(w, |v| v.min(w)));
            }
        }
        (sliding, wake, changed)
    }
}

fn edge_only(d: &Mirror) -> bool {
    matches!(
        d.autohide.phase(),
        Phase::Hidden | Phase::ShowPending { .. }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: i32, y: i32, width: u32, height: u32) -> PhysicalRect {
        PhysicalRect {
            x,
            y,
            width,
            height,
        }
    }

    fn frame(w: u32, h: u32) -> BgraFrame {
        BgraFrame::new(w, h, vec![9; (w * h * 4) as usize]).unwrap()
    }

    const WORK: PhysicalRect = PhysicalRect {
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
    };

    /// Auto-hide off: the present path gets the very frame and bounds it had.
    #[test]
    fn off_leaves_frame_and_bounds_untouched() {
        let mut f = frame(4, 3);
        let before = f.clone();
        let b = rect(10, 1070, 4, 3);
        assert_eq!(slide(&mut f, b, WORK, None), b);
        assert_eq!(f, before);
    }

    #[test]
    fn shown_frame_is_padded_to_the_edge_with_an_invisible_strip() {
        // Frame ends 8 px above the bottom (margin): padded with transparent rows.
        let mut f = frame(2, 10);
        let b = slide(&mut f, rect(5, 1062, 2, 10), WORK, Some(0.0));
        assert_eq!(b, rect(5, 1062, 2, 18));
        assert_eq!(f.height(), 18);
        let px = f.pixels();
        assert_eq!(&px[..8], &[9; 8]);
        // Padding is clear, then the last two rows take the pointer at alpha 1.
        assert_eq!(&px[10 * 8..16 * 8], &[0; 48]);
        let (strip, _) = px[16 * 8..].as_chunks::<4>();
        assert!(strip.iter().all(|p| *p == [0, 0, 0, 1]));
    }

    #[test]
    fn sliding_crops_at_the_edge_and_hidden_leaves_only_the_strip() {
        let mut f = frame(2, 40);
        let b = slide(&mut f, rect(0, 1040, 2, 40), WORK, Some(0.5));
        assert_eq!(b, rect(0, 1059, 2, 21));
        assert_eq!(f.height(), 21);
        // Opaque content keeps its alpha in the strip rows.
        assert!(f.pixels()[19 * 8..].iter().all(|&v| v == 9));

        let mut f = frame(2, 40);
        let b = slide(&mut f, rect(0, 1040, 2, 40), WORK, Some(1.0));
        assert_eq!(b, rect(0, 1078, 2, 2));
        assert_eq!(f.pixels().len(), 2 * 2 * 4);
    }

    #[test]
    fn frame_below_the_work_area_is_cropped_to_it() {
        // Negative margin: the frame reaches 4 px past the bottom.
        let mut f = frame(1, 10);
        let b = slide(&mut f, rect(0, 1074, 1, 10), WORK, Some(0.0));
        assert_eq!(b, rect(0, 1074, 1, 6));
        assert_eq!(f.height(), 6);
    }
}
