//! Dynamic magnification: cosine falloff, linear intensity ramp, exponential smoothing and
//! cumulative layout. Idea from `doc/TECHNICAL-DISCOVERY.md`; original implementation.
//!
//! Coordinates: `x` is in logical px relative to the left edge of the *rest* layout (no
//! magnification). The magnified layout grows to both sides of that origin, so `item_x`
//! can be negative. Icons are bottom-anchored: `item_y_offset` is `-(size - base_size)`
//! (negative = up) relative to the rest top edge.

use super::motion::{MagnifyMode, MotionPolicy, exp_smooth};
use std::f32::consts::PI;
use std::time::Duration;

/// Scale closer than this to its target counts as settled.
const EPS: f32 = 0.001;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MagnifyParams {
    pub max_scale: f32,
    pub influence_radius_px: f32,
    pub ramp_ms: f32,
    /// Exponential rate in 1/s.
    pub smoothing_rate: f32,
    /// "Crescer": only the item under the pointer grows, in place; neighbours keep their slots.
    pub grow_only: bool,
}

impl MagnifyParams {
    /// Radius is 2.5 icon sizes by default.
    pub fn for_icon_size(icon_px: f32) -> Self {
        Self {
            max_scale: 1.6,
            influence_radius_px: 2.5 * icon_px,
            ramp_ms: 120.0,
            smoothing_rate: 24.0,
            grow_only: false,
        }
    }
}

impl Default for MagnifyParams {
    fn default() -> Self {
        Self::for_icon_size(48.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemSpec {
    pub base_size: f32,
    /// `false` for divider, clock and Show Desktop: scale stays 1 but they take part in layout.
    pub magnifiable: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Layout {
    pub item_x: Vec<f32>,
    pub item_size: Vec<f32>,
    pub item_y_offset: Vec<f32>,
    pub total_width: f32,
    gap: f32,
}

impl Layout {
    /// Item whose box (extended by half the gap on each side) contains `x`.
    pub fn hit_test(&self, x: f32) -> Option<usize> {
        let h = self.gap / 2.0;
        self.item_x
            .iter()
            .zip(&self.item_size)
            .position(|(&ix, &s)| x >= ix - h && x < ix + s + h)
    }
}

#[derive(Debug, Clone)]
pub struct Magnifier {
    params: MagnifyParams,
    mode: MagnifyMode,
    items: Vec<ItemSpec>,
    gap: f32,
    rest: Layout,
    centers: Vec<f32>,
    scales: Vec<f32>,
    pointer: Option<f32>,
    /// Last known pointer x, kept so the effect fades out in place.
    last_x: f32,
    intensity: f32,
    active: bool,
}

impl Magnifier {
    pub fn new(params: MagnifyParams) -> Self {
        Self {
            params,
            mode: MagnifyMode::Smooth,
            items: Vec::new(),
            gap: 0.0,
            rest: Layout::default(),
            centers: Vec::new(),
            scales: Vec::new(),
            pointer: None,
            last_x: 0.0,
            intensity: 0.0,
            active: false,
        }
    }

    pub fn set_params(&mut self, params: MagnifyParams) {
        self.params = params;
        self.active = true;
    }

    pub fn set_policy(&mut self, policy: MotionPolicy) {
        self.mode = policy.magnify;
        self.active = true;
    }

    /// Call when the item list, base sizes or gap change.
    pub fn set_items(&mut self, items: &[ItemSpec], gap: f32) {
        self.items = items.to_vec();
        self.gap = gap;
        self.scales.resize(items.len(), 1.0);
        let mut x = 0.0;
        self.rest = Layout {
            gap,
            ..Layout::default()
        };
        self.centers.clear();
        for it in items {
            self.rest.item_x.push(x);
            self.rest.item_size.push(it.base_size);
            self.rest.item_y_offset.push(0.0);
            self.centers.push(x + it.base_size / 2.0);
            x += it.base_size + gap;
        }
        self.rest.total_width = (x - gap).max(0.0);
        self.active = true;
    }

    /// `None` when the pointer left the Dock.
    pub fn set_pointer(&mut self, x: Option<f32>) {
        if x == self.pointer {
            return;
        }
        if let Some(v) = x {
            self.last_x = v;
        }
        self.pointer = x;
        self.active = true;
    }

    /// Advances by `dt`; returns whether another frame is needed. `false` means rest:
    /// no frames must be scheduled (RNF-017).
    pub fn tick(&mut self, dt: Duration) -> bool {
        if !self.active {
            return false;
        }
        let dt = dt.as_secs_f32();
        let enabled = self.mode != MagnifyMode::Disabled;
        let goal = if self.pointer.is_some() && enabled {
            1.0
        } else {
            0.0
        };
        let snap = self.mode != MagnifyMode::Smooth;
        self.intensity = if snap {
            goal
        } else {
            let step = dt * 1000.0 / self.params.ramp_ms.max(1.0);
            if goal > self.intensity {
                (self.intensity + step).min(goal)
            } else {
                (self.intensity - step).max(goal)
            }
        };
        let m = self.params.max_scale - 1.0;
        let r = self.params.influence_radius_px.max(1.0);
        let mut settled = self.intensity == goal;
        let under = self.rest.hit_test(self.last_x);
        for (i, s) in self.scales.iter_mut().enumerate() {
            let target = if !self.items[i].magnifiable {
                1.0
            } else if self.params.grow_only {
                if under == Some(i) {
                    1.0 + m * self.intensity
                } else {
                    1.0
                }
            } else {
                let t = ((self.last_x - self.centers[i]).abs() / r).min(1.0);
                1.0 + m * ((PI * t).cos() + 1.0) / 2.0 * self.intensity
            };
            *s = if snap {
                target
            } else {
                exp_smooth(*s, target, self.params.smoothing_rate, dt)
            };
            if (*s - target).abs() < EPS {
                *s = target;
            } else {
                settled = false;
            }
        }
        self.active = !settled;
        self.active
    }

    pub fn scales(&self) -> &[f32] {
        &self.scales
    }

    /// Layout without magnification; hit-testing against it keeps clicks from "running away"
    /// from the cursor while icons grow (the visual layout shifts under a moving pointer).
    pub fn rest_layout(&self) -> &Layout {
        &self.rest
    }

    pub fn hit_test(&self, x: f32) -> Option<usize> {
        self.rest.hit_test(x)
    }

    /// Hover target on what is drawn.
    pub fn hit_test_visual(&self, x: f32, layout: &Layout) -> Option<usize> {
        layout.hit_test(x)
    }

    /// Magnified layout, centered on the rest layout. If it would exceed `available_width`,
    /// the effective growth is reduced proportionally.
    pub fn layout(&self, available_width: f32) -> Layout {
        if self.params.grow_only {
            return self.grown_in_place();
        }
        let rest_total = self.rest.total_width;
        let grown: f32 = self
            .items
            .iter()
            .zip(&self.scales)
            .map(|(it, s)| it.base_size * (s - 1.0))
            .sum();
        let room = (available_width - rest_total).max(0.0);
        let k = if grown > room && grown > 0.0 {
            room / grown
        } else {
            1.0
        };
        let mut out = Layout {
            gap: self.gap,
            ..Layout::default()
        };
        let mut x = 0.0;
        for (it, s) in self.items.iter().zip(&self.scales) {
            let size = it.base_size * (1.0 + (s - 1.0) * k);
            out.item_x.push(x);
            out.item_size.push(size);
            out.item_y_offset.push(-(size - it.base_size));
            x += size + self.gap;
        }
        out.total_width = (x - self.gap).max(0.0);
        let shift = -(out.total_width - rest_total) / 2.0;
        out.item_x.iter_mut().for_each(|v| *v += shift);
        out
    }

    /// "Crescer": rest slots, each item grown around its own centre (it may overlap the gap).
    fn grown_in_place(&self) -> Layout {
        let mut out = self.rest.clone();
        for (i, (it, s)) in self.items.iter().zip(&self.scales).enumerate() {
            let grow = it.base_size * (s - 1.0);
            out.item_x[i] -= grow / 2.0;
            out.item_size[i] += grow;
            out.item_y_offset[i] = -grow;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::motion::{ReducedMagnify, ReducedMotion};

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn items(n: usize) -> Vec<ItemSpec> {
        (0..n)
            .map(|i| ItemSpec {
                base_size: 48.0,
                magnifiable: i % 7 != 6,
            })
            .collect()
    }

    fn settle(m: &mut Magnifier) {
        for _ in 0..600 {
            m.tick(ms(16));
        }
    }

    fn mag(n: usize) -> Magnifier {
        let mut m = Magnifier::new(MagnifyParams::default());
        m.set_items(&items(n), 8.0);
        m
    }

    #[test]
    fn max_at_center_one_outside_radius_and_symmetric() {
        let mut m = Magnifier::new(MagnifyParams::default());
        let all: Vec<_> = (0..11)
            .map(|_| ItemSpec {
                base_size: 48.0,
                magnifiable: true,
            })
            .collect();
        m.set_items(&all, 8.0);
        let c = m.centers[5];
        m.set_pointer(Some(c));
        settle(&mut m);
        let s = m.scales().to_vec();
        assert!((s[5] - 1.6).abs() < 2e-3);
        for d in 1..=5 {
            assert!((s[5 - d] - s[5 + d]).abs() < 1e-3, "asymmetry at {d}");
        }
        // 56 px pitch, radius 120: items 3+ away are beyond the radius.
        assert_eq!(s[1], 1.0);
        assert_eq!(s[9], 1.0);
        assert!(s[5] > s[4] && s[4] > s[3]);
    }

    #[test]
    fn no_overlap_and_fits_available() {
        for n in 1..=40usize {
            let mut m = mag(n);
            let avail = 700.0f32.max(m.rest.total_width);
            for step in 0..250 {
                let x = -50.0 + (m.rest.total_width + 100.0) * step as f32 / 249.0;
                m.set_pointer(Some(x));
                for _ in 0..40 {
                    m.tick(ms(8));
                }
                let l = m.layout(avail);
                assert!(
                    l.total_width <= avail + 1e-3,
                    "n={n} total={}",
                    l.total_width
                );
                for i in 1..n {
                    assert!(l.item_x[i] >= l.item_x[i - 1] + l.item_size[i - 1] - 1e-3);
                }
            }
        }
    }

    #[test]
    fn dock_grows_to_both_sides() {
        let mut m = mag(9);
        m.set_pointer(Some(m.centers[4]));
        settle(&mut m);
        let l = m.layout(10_000.0);
        let grow = l.total_width - m.rest.total_width;
        assert!(grow > 0.0);
        assert!((l.item_x[0] + grow / 2.0).abs() < 1e-3);
    }

    #[test]
    fn rest_after_leave_and_non_magnifiable_stay_one() {
        let mut m = mag(10);
        m.set_pointer(Some(m.centers[6]));
        settle(&mut m);
        assert_eq!(m.scales()[6], 1.0);
        m.set_pointer(None);
        let mut frames = 0;
        while m.tick(ms(16)) {
            frames += 1;
            assert!(frames < 200);
        }
        assert!(m.scales().iter().all(|s| (s - 1.0).abs() < EPS));
        assert!(!m.tick(ms(16)));
    }

    #[test]
    fn idle_with_pointer_held_stops_requesting_frames() {
        let mut m = mag(9);
        m.set_pointer(Some(100.0));
        let mut frames = 0;
        while m.tick(ms(16)) {
            frames += 1;
            assert!(frames < 200);
        }
        assert!(!m.tick(ms(16)));
    }

    #[test]
    fn independent_of_frame_rate() {
        let run = |dt_us: u64| {
            let mut m = mag(9);
            m.set_pointer(Some(m.centers[4]));
            let steps = 300_000 / dt_us;
            for _ in 0..steps {
                m.tick(Duration::from_micros(dt_us));
            }
            m.scales().to_vec()
        };
        let a = run(1_000_000 / 60);
        let b = run(1_000_000 / 144);
        for (x, y) in a.iter().zip(&b) {
            assert!((x - y).abs() / y < 0.01, "{x} vs {y}");
        }
    }

    #[test]
    fn converges_for_any_dt() {
        for dt in 4..=33 {
            let mut m = mag(9);
            m.set_pointer(Some(m.centers[4]));
            let mut n = 0;
            while m.tick(ms(dt)) {
                n += 1;
                assert!(n < 2000, "dt={dt}");
            }
        }
    }

    #[test]
    fn reduced_motion_snaps_or_disables() {
        let mut m = mag(9);
        let c = m.centers[4];
        m.set_policy(ReducedMotion::On.resolve(false, ReducedMagnify::Snap));
        m.set_pointer(Some(c));
        m.tick(ms(16));
        assert!((m.scales()[4] - 1.6).abs() < 1e-5);
        m.set_policy(ReducedMotion::On.resolve(false, ReducedMagnify::Disabled));
        m.tick(ms(16));
        assert!(m.scales().iter().all(|&s| s == 1.0));
    }

    #[test]
    fn hit_test_is_stable_visual_follows_magnification() {
        let mut m = mag(9);
        let before = m.hit_test(m.centers[6]);
        m.set_pointer(Some(m.centers[2]));
        settle(&mut m);
        assert_eq!(m.hit_test(m.centers[6]), before);
        assert_eq!(before, Some(6));
        let l = m.layout(10_000.0);
        assert_eq!(m.hit_test_visual(l.item_x[2] + 1.0, &l), Some(2));
        assert_eq!(m.hit_test(-100.0), None);
    }

    #[test]
    fn grow_only_scales_the_hovered_item_and_keeps_the_rest_in_place() {
        let mut m = Magnifier::new(MagnifyParams {
            grow_only: true,
            ..MagnifyParams::default()
        });
        let all: Vec<_> = (0..7)
            .map(|_| ItemSpec {
                base_size: 48.0,
                magnifiable: true,
            })
            .collect();
        m.set_items(&all, 8.0);
        let rest = m.rest_layout().clone();
        // Pointer off-centre inside item 3: still only item 3 grows, to the full scale.
        m.set_pointer(Some(m.centers[3] + 20.0));
        settle(&mut m);
        let s = m.scales().to_vec();
        assert!((s[3] - 1.6).abs() < 2e-3);
        assert!(s.iter().enumerate().all(|(i, &v)| i == 3 || v == 1.0));
        let l = m.layout(10_000.0);
        assert_eq!(l.total_width, rest.total_width);
        for i in (0..7).filter(|&i| i != 3) {
            assert_eq!((l.item_x[i], l.item_size[i]), (rest.item_x[i], 48.0));
            assert_eq!(l.item_y_offset[i], 0.0);
        }
        let centre = |lay: &Layout| lay.item_x[3] + lay.item_size[3] / 2.0;
        assert!((centre(&l) - centre(&rest)).abs() < 1e-3);
        assert!((l.item_y_offset[3] + (l.item_size[3] - 48.0)).abs() < 1e-3);
        // In the gap the item whose half-gap holds the pointer grows; on leave all settle.
        m.set_pointer(Some(rest.item_x[4] - 1.0));
        settle(&mut m);
        assert!(m.scales()[4] > 1.5 && m.scales()[3] == 1.0);
        m.set_pointer(None);
        settle(&mut m);
        assert!(m.scales().iter().all(|&v| v == 1.0));
        assert!(!m.tick(ms(16)));
    }

    /// UI audit: the biggest icon must be the one under the pointer (the one hit-testing and
    /// the tooltip pick), for Lente and Crescer, across mixed item sizes and the gaps.
    #[test]
    fn largest_icon_is_the_one_under_the_pointer() {
        let specs: Vec<_> = (0..12)
            .map(|i| ItemSpec {
                base_size: if i % 5 == 4 { 32.0 } else { 44.0 },
                magnifiable: i % 5 != 4,
            })
            .collect();
        for grow_only in [false, true] {
            let mut m = Magnifier::new(MagnifyParams {
                grow_only,
                ..MagnifyParams::for_icon_size(44.0)
            });
            m.set_items(&specs, 8.0);
            let total = m.rest_layout().total_width;
            for step in 0..=400 {
                let x = total * step as f32 / 400.0;
                let Some(under) = m.hit_test(x).filter(|&i| specs[i].magnifiable) else {
                    continue;
                };
                m.set_pointer(Some(x));
                settle(&mut m);
                let s = m.scales();
                let top = (0..s.len()).max_by(|&a, &b| s[a].total_cmp(&s[b])).unwrap();
                assert!(
                    s[under] >= s[top] - 1e-4,
                    "grow_only={grow_only} x={x}: under {under} ({}) < top {top} ({})",
                    s[under],
                    s[top]
                );
            }
        }
    }

    #[test]
    fn grow_only_ignores_non_magnifiable_items() {
        let mut m = Magnifier::new(MagnifyParams {
            grow_only: true,
            ..MagnifyParams::default()
        });
        m.set_items(&items(7), 8.0);
        m.set_pointer(Some(m.centers[6]));
        settle(&mut m);
        assert!(m.scales().iter().all(|&v| v == 1.0));
    }

    #[test]
    #[ignore]
    fn bench_tick_layout_30_items() {
        let mut m = mag(30);
        let n = 10_000;
        let t0 = std::time::Instant::now();
        let mut acc = 0.0;
        for i in 0..n {
            m.set_pointer(Some((i % 1500) as f32));
            m.tick(ms(8));
            acc += m.layout(2000.0).total_width;
        }
        let per = t0.elapsed() / n;
        println!("tick+layout, 30 items: {per:?} per iteration (acc {acc})");
    }
}
