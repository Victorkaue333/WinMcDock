//! What the painter draws (`DockScene`) and the frame geometry derived from it.
//!
//! Units: scene inputs are DIP (layouts, tokens) except pointer coordinates, which are physical
//! pixels of the frame. Frame geometry is physical pixels.

use std::collections::HashMap;
use std::sync::Arc;

use crate::animation::magnify::{ItemSpec, Layout};
use crate::core::{AppId, AudioState, DockItem, RgbaImage};
use crate::presentation::tokens::DockTokens;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitTarget {
    Item(usize),
    /// Inside the capsule but not on an item.
    Capsule,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ClockText {
    pub time: String,
    pub date: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tooltip {
    pub text: String,
    /// Index of the anchor item.
    pub anchor: usize,
}

/// Volume HUD (RF-011): pill above the volume item with symbol, level bar and percentage.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeHud {
    /// Index of the volume item.
    pub anchor: usize,
    /// 0.0..=1.0
    pub level: f32,
    pub muted: bool,
    /// 0.0..=1.0 (fade); 1.0 when motion is reduced.
    pub opacity: f32,
}

/// An item being dragged on the bar: drawn offset from its slot (DIP), faded when it is about
/// to leave the Dock.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragVisual {
    pub index: usize,
    pub dx: f32,
    pub dy: f32,
    pub opacity: f32,
}

/// Icon key of the Lixeira in `DockScene::icons` (not an application identity).
pub fn recycle_bin_icon_id(full: bool) -> AppId {
    AppId::from_app_user_model_id(if full {
        "winmcdock:recycle-bin:full"
    } else {
        "winmcdock:recycle-bin:empty"
    })
}

/// Everything one frame needs. Built by `application` from `core` state, the `Magnifier` and the
/// icon cache; the painter never runs the animation.
pub struct DockScene {
    pub items: Vec<DockItem>,
    /// Normalized icons (straight alpha), already in the configured style.
    pub icons: HashMap<AppId, Arc<RgbaImage>>,
    /// Magnified layout, DIP: `Magnifier::layout`. Empty = same as `rest`.
    pub layout: Layout,
    /// Rest layout, DIP: `Magnifier::rest_layout().clone()`. Used for hit-testing and to place
    /// the capsule; if its length differs from `items`, positions are recomputed from tokens.
    pub rest: Layout,
    pub hover: Option<usize>,
    pub pressed: Option<usize>,
    /// Keyboard focus ring.
    pub keyboard_focus: Option<usize>,
    /// App whose window is in the foreground (gets the accent pill).
    pub foreground: Option<AppId>,
    pub show_running_indicator: bool,
    /// Running mark drawn as a short line instead of a dot (Janelas page).
    pub running_indicator_line: bool,
    pub clock: ClockText,
    pub tooltip: Option<Tooltip>,
    pub audio: Option<AudioState>,
    pub hud: Option<VolumeHud>,
    pub drag: Option<DragVisual>,
    /// Insertion point of an Explorer drop, DIP from the rest layout's left edge.
    pub drop_marker: Option<f32>,
    /// Tokens in DIP; the painter scales them with `scale`.
    pub tokens: DockTokens,
    pub scale: f32,
    /// Frame width cap in physical px (work area of the monitor); 0 = no cap.
    pub max_width_px: f32,
}

impl DockScene {
    pub fn new(items: Vec<DockItem>, tokens: DockTokens, scale: f32) -> Self {
        Self {
            items,
            icons: HashMap::new(),
            layout: Layout::default(),
            rest: Layout::default(),
            hover: None,
            pressed: None,
            keyboard_focus: None,
            foreground: None,
            show_running_indicator: true,
            running_indicator_line: false,
            clock: ClockText::default(),
            tooltip: None,
            audio: None,
            hud: None,
            drag: None,
            drop_marker: None,
            tokens,
            scale,
            max_width_px: 0.0,
        }
    }
}

/// Rest size of an item in DIP (the slot width; also its height for tile items).
pub fn item_base_size(item: &DockItem, t: &DockTokens) -> f32 {
    let m = &t.metrics;
    match item {
        DockItem::Start
        | DockItem::Search
        | DockItem::TaskView
        | DockItem::Settings
        | DockItem::App(_)
        | DockItem::RecycleBin { .. }
        | DockItem::Minimized { .. } => m.icon_size,
        DockItem::Divider => m.divider_width,
        DockItem::SystemControl(_) => m.system_slot,
        DockItem::Clock => m.clock_width,
        DockItem::ShowDesktop => m.show_desktop_width,
    }
}

/// Only icon-like items grow; dividers, controls, clock and Show Desktop keep their size.
pub fn is_magnifiable(item: &DockItem) -> bool {
    matches!(
        item,
        DockItem::Start
            | DockItem::Search
            | DockItem::TaskView
            | DockItem::Settings
            | DockItem::App(_)
            | DockItem::RecycleBin { .. }
            | DockItem::Minimized { .. }
    )
}

/// Input for `Magnifier::set_items` (DIP). Gap is `tokens.metrics.icon_spacing`.
pub fn item_specs(items: &[DockItem], t: &DockTokens) -> Vec<ItemSpec> {
    items
        .iter()
        .map(|i| ItemSpec {
            base_size: item_base_size(i, t),
            magnifiable: is_magnifiable(i),
        })
        .collect()
}

/// Per-item box in frame pixels. `y_top` already includes the magnification lift.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Slot {
    pub x: f32,
    pub size: f32,
    pub y_top: f32,
    pub rest_x: f32,
    pub rest_size: f32,
    pub base: f32,
}

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Rect {
    pub l: f32,
    pub t: f32,
    pub r: f32,
    pub b: f32,
}

impl Rect {
    pub fn w(&self) -> f32 {
        self.r - self.l
    }
    pub fn h(&self) -> f32 {
        self.b - self.t
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.l && x < self.r && y >= self.t && y < self.b
    }
}

/// Frame geometry in physical px. Vectors are reused between frames.
#[derive(Default)]
pub(super) struct FrameLayout {
    pub tokens: Option<DockTokens>,
    pub w: u32,
    pub h: u32,
    pub capsule: Rect,
    pub row_center_y: f32,
    /// Left edge of the rest layout in frame px.
    pub origin_x: f32,
    pub slots: Vec<Slot>,
    pub gap: f32,
}

impl FrameLayout {
    pub fn tokens(&self) -> &DockTokens {
        // Always set by `compute`.
        self.tokens.as_ref().unwrap_or_else(|| unreachable!())
    }

    pub fn compute(&mut self, scene: &DockScene) {
        let s = if scene.scale > 0.0 { scene.scale } else { 1.0 };
        let t = scene.tokens.scaled(s);
        let m = t.metrics;
        let n = scene.items.len();
        let gap = m.icon_spacing;

        let bases: Vec<f32> = scene.items.iter().map(|i| item_base_size(i, &t)).collect();
        let rest_total = bases.iter().sum::<f32>() + gap * n.saturating_sub(1) as f32;

        let side = m.shadow_extent;
        let bottom_margin = m.shadow_extent + m.shadow_offset_y;
        let mut w = rest_total + 2.0 * m.padding + 2.0 * side + t.magnify_room();
        if scene.max_width_px > 0.0 {
            w = w.min(scene.max_width_px);
        }
        let w = w.ceil();
        let h = (t.headroom() + m.dock_height + bottom_margin).ceil();

        let origin_x = w / 2.0 - rest_total / 2.0;
        let cap_t = h - bottom_margin - m.dock_height;
        let cap_b = h - bottom_margin;
        let row_cy = cap_t + (m.dock_height - m.icon_size) / 2.0 - m.icon_lift + m.icon_size / 2.0;

        let rest_ok = scene.rest.item_x.len() == n && scene.rest.item_size.len() == n;
        let vis_ok = scene.layout.item_x.len() == n
            && scene.layout.item_size.len() == n
            && scene.layout.item_y_offset.len() == n;

        self.slots.clear();
        let mut acc = 0.0;
        let (mut min_x, mut max_x) = (f32::MAX, f32::MIN);
        for i in 0..n {
            let base = bases[i];
            let (rx, rs) = if rest_ok {
                (scene.rest.item_x[i] * s, scene.rest.item_size[i] * s)
            } else {
                (acc, base)
            };
            acc += base + gap;
            let (vx, vs, vy) = if vis_ok {
                (
                    scene.layout.item_x[i] * s,
                    scene.layout.item_size[i] * s,
                    scene.layout.item_y_offset[i] * s,
                )
            } else {
                (rx, rs, 0.0)
            };
            min_x = min_x.min(origin_x + vx);
            max_x = max_x.max(origin_x + vx + vs);
            self.slots.push(Slot {
                x: origin_x + vx,
                size: vs,
                // Only icon-like items rise with magnification; the rest hang from the capsule top.
                y_top: if is_magnifiable(&scene.items[i]) {
                    row_cy - base / 2.0 + vy
                } else {
                    cap_t
                },
                rest_x: origin_x + rx,
                rest_size: rs,
                base,
            });
        }
        let (l, r) = if n == 0 {
            (w / 2.0 - m.padding, w / 2.0 + m.padding)
        } else {
            (min_x - m.padding, max_x + m.padding)
        };
        self.capsule = Rect {
            l: l.max(side),
            t: cap_t,
            r: r.min(w - side).max(l.max(side)),
            b: cap_b,
        };
        self.row_center_y = row_cy;
        self.origin_x = origin_x;
        self.gap = gap;
        self.w = w as u32;
        self.h = h as u32;
        self.tokens = Some(t);
    }

    pub fn hit_test(&self, scene: &DockScene, x: f32, y: f32) -> Option<HitTarget> {
        let half = self.gap / 2.0;
        for (i, sl) in self.slots.iter().enumerate() {
            if matches!(scene.items[i], DockItem::Divider) {
                continue;
            }
            let top = self.capsule.t.min(sl.y_top);
            if x >= sl.rest_x - half
                && x < sl.rest_x + sl.rest_size + half
                && y >= top
                && y < self.capsule.b
                && (self.capsule.contains(x, y) || y < self.capsule.t)
            {
                return Some(HitTarget::Item(i));
            }
        }
        self.in_capsule(x, y).then_some(HitTarget::Capsule)
    }

    fn in_capsule(&self, x: f32, y: f32) -> bool {
        let c = &self.capsule;
        if !c.contains(x, y) {
            return false;
        }
        let r = self
            .tokens()
            .capsule_radius()
            .min(c.h() / 2.0)
            .min(c.w() / 2.0);
        // Distance to the nearest corner circle center when inside a corner square.
        let cx = x.clamp(c.l + r, c.r - r);
        let cy = y.clamp(c.t + r, c.b - r);
        (x - cx).powi(2) + (y - cy).powi(2) <= r * r
    }
}

/// Frame size in physical px, from tokens and items (honors `scene.max_width_px`).
pub fn preferred_size(scene: &DockScene) -> (u32, u32) {
    let mut f = FrameLayout::default();
    f.compute(scene);
    (f.w, f.h)
}

/// What is under (`x`, `y`) (physical px of the frame). Uses the rest layout so the target does
/// not run away from the cursor while icons grow; items grown above the capsule also hit.
pub fn hit_test(scene: &DockScene, x: f32, y: f32) -> Option<HitTarget> {
    let mut f = FrameLayout::default();
    f.compute(scene);
    f.hit_test(scene, x, y)
}
