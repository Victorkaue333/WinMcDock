//! Config <-> Control Center properties, assembled from the pages (`pages/<page>.rs`). The
//! config side is pure data, testable without a window; `read`/`write` touch the `Settings`
//! global. Enums travel as `i32` indices (the order the UI lists them); floats as the slider
//! shows them.

use super::pages::about::AboutPage;
use super::pages::animations::AnimationsPage;
use super::pages::appearance::AppearancePage;
use super::pages::general::GeneralPage;
use super::pages::icons::IconsPage;
use super::pages::items::ItemsPage;
use super::pages::layout::LayoutPage;
use super::pages::media::MediaPage;
use super::pages::system::SystemPage;
use super::pages::windows::WindowsPage;
use super::ui::Settings;
use crate::config::Config;

/// Page ids; the index is `Settings.page` and `ControlCenter.last_page` stores the id. New pages
/// are appended so saved indices keep their meaning; the sidebar order lives in `app.slint`.
pub const PAGE_IDS: [&str; 12] = [
    "general",
    "appearance",
    "layout",
    "icons",
    "animations",
    "windows",
    "media",
    "system",
    "monitors",
    "performance",
    "about",
    "items",
];

/// Every value the Control Center edits, one part per page ("Monitores" and "Desempenho" edit
/// through their own callbacks).
#[derive(Debug, Clone, PartialEq)]
pub struct UiState {
    pub page: i32,
    pub general: GeneralPage,
    pub appearance: AppearancePage,
    pub layout: LayoutPage,
    pub icons: IconsPage,
    pub animations: AnimationsPage,
    pub windows: WindowsPage,
    pub media: MediaPage,
    pub system: SystemPage,
    pub items: ItemsPage,
    pub about: AboutPage,
}

pub(super) fn idx<T: Copy + PartialEq>(all: &[T], v: T) -> i32 {
    all.iter().position(|x| *x == v).unwrap_or(0) as i32
}

/// Out-of-range index (never produced by the UI) keeps the current value.
pub(super) fn pick<T: Copy>(all: &[T], i: i32, keep: T) -> T {
    usize::try_from(i)
        .ok()
        .and_then(|i| all.get(i))
        .copied()
        .unwrap_or(keep)
}

impl UiState {
    pub fn from_config(c: &Config) -> Self {
        Self {
            page: c
                .control_center
                .last_page
                .as_deref()
                .and_then(|id| PAGE_IDS.iter().position(|p| *p == id))
                .unwrap_or(0) as i32,
            general: GeneralPage::from_config(c),
            appearance: AppearancePage::from_config(c),
            layout: LayoutPage::from_config(c),
            icons: IconsPage::from_config(c),
            animations: AnimationsPage::from_config(c),
            windows: WindowsPage::from_config(c),
            media: MediaPage::from_config(c),
            system: SystemPage::from_config(c),
            items: ItemsPage::from_config(c),
            about: AboutPage::from_config(c),
        }
    }

    /// Writes the UI values over `base` (fields the UI does not edit are kept) and clamps
    /// every range through `Config::sanitize`.
    pub fn apply(&self, base: &Config) -> Config {
        let mut c = base.clone();
        self.general.apply(&mut c);
        self.appearance.apply(&mut c);
        self.layout.apply(&mut c);
        self.icons.apply(&mut c);
        self.animations.apply(&mut c);
        self.windows.apply(&mut c);
        self.media.apply(&mut c);
        self.system.apply(&mut c);
        self.items.apply(&mut c);
        self.about.apply(&mut c);
        if let Some(id) = usize::try_from(self.page)
            .ok()
            .and_then(|i| PAGE_IDS.get(i))
        {
            c.control_center.last_page = Some((*id).to_owned());
        }
        c.sanitize();
        c
    }

    pub(super) fn read(s: &Settings) -> Self {
        Self {
            page: s.get_page(),
            general: GeneralPage::read(s),
            appearance: AppearancePage::read(s),
            layout: LayoutPage::read(s),
            icons: IconsPage::read(s),
            animations: AnimationsPage::read(s),
            windows: WindowsPage::read(s),
            media: MediaPage::read(s),
            system: SystemPage::read(s),
            items: ItemsPage::read(s),
            about: AboutPage::read(s),
        }
    }

    pub(super) fn write(&self, s: &Settings) {
        s.set_page(self.page);
        self.general.write(s);
        self.appearance.write(s);
        self.layout.write(s);
        self.icons.write(s);
        self.animations.write(s);
        self.windows.write(s);
        self.media.write(s);
        self.system.write(s);
        self.items.write(s);
        self.about.write(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presentation::control_center::pages::animations::REDUCE_MOTION;
    use crate::presentation::control_center::pages::appearance::{
        BRAND_BLUE, GRAPHITE, PRESETS, RADIUS_MODES, SILVER, THEMES,
    };
    use crate::presentation::control_center::pages::general::LANGUAGES;
    use crate::presentation::control_center::pages::icons::ICON_STYLES;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn default_roundtrip_is_identity() {
        let base = Config::default();
        let out = UiState::from_config(&base).apply(&base);
        // `last_page` is the only field the UI always writes.
        let mut expected = base.clone();
        expected.control_center.last_page = Some("general".into());
        assert_eq!(out, expected);
    }

    #[test]
    fn every_enum_value_roundtrips() {
        let base = Config::default();
        for (i, l) in LANGUAGES.iter().enumerate() {
            let mut c = base.clone();
            c.language = *l;
            assert_eq!(UiState::from_config(&c).general.language, i as i32);
            assert_eq!(UiState::from_config(&c).apply(&base).language, *l);
        }
        for t in THEMES {
            let mut c = base.clone();
            c.appearance.theme = t;
            assert_eq!(UiState::from_config(&c).apply(&base).appearance.theme, t);
        }
        for p in PRESETS {
            let mut c = base.clone();
            c.appearance.preset = p;
            assert_eq!(UiState::from_config(&c).apply(&base).appearance.preset, p);
        }
        for m in RADIUS_MODES {
            let mut c = base.clone();
            c.appearance.corner_radius_mode = m;
            let out = UiState::from_config(&c).apply(&base);
            assert_eq!(out.appearance.corner_radius_mode, m);
        }
        for s in ICON_STYLES {
            let mut c = base.clone();
            c.icons.style = s;
            assert_eq!(UiState::from_config(&c).apply(&base).icons.style, s);
        }
        for r in REDUCE_MOTION {
            let mut c = base.clone();
            c.animations.reduce_motion = r;
            let out = UiState::from_config(&c).apply(&base);
            assert_eq!(out.animations.reduce_motion, r);
        }
    }

    #[test]
    fn numbers_bools_and_background_roundtrip() {
        let mut c = Config::default();
        c.appearance.opacity = 0.65;
        c.appearance.corner_radius = 23.0;
        c.layout.icon_size = 46.0;
        c.layout.icon_spacing = 7.0;
        c.layout.bottom_margin = 11.0;
        c.magnification.max_scale = 1.5;
        c.behavior.autostart = true;
        c.behavior.show_dock = false;
        c.behavior.show_desktop_button = false;
        c.indicators.show_running = false;
        c.island.enabled = false;
        c.island.show_media = false;
        c.island.always_show = true;
        c.island.show_notifications = false;
        c.system_items.search = false;
        c.system_items.trash = false;
        c.updates.check_on_start = true;
        c.animations.launch_bounce = false;
        c.magnification.enabled = false;
        for (bg, i) in [
            (None, 0),
            (Some(GRAPHITE), 1),
            (Some(SILVER), 2),
            (Some(BRAND_BLUE), 3),
        ] {
            c.appearance.background = bg;
            let s = UiState::from_config(&c);
            assert_eq!(s.appearance.background, i);
            let out = s.apply(&Config::default());
            assert_eq!(out.appearance.background, bg);
        }
        let out = UiState::from_config(&c).apply(&c);
        assert!(close(out.appearance.opacity, 0.65));
        assert!(close(out.magnification.max_scale, 1.5));
        assert_eq!(out.layout, c.layout);
        assert_eq!(out.appearance.corner_radius, 23.0);
        assert_eq!(out.behavior, c.behavior);
        assert_eq!(out.indicators, c.indicators);
        assert!(!out.animations.launch_bounce);
        assert!(!out.magnification.enabled);
        assert_eq!(out.island, c.island);
        let fresh = UiState::from_config(&c).apply(&Config::default());
        assert!(fresh.updates.check_on_start);
        assert_eq!(out.system_items, c.system_items);
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        let base = Config::default();
        let mut s = UiState::from_config(&base);
        s.layout.icon_size = 500.0;
        s.layout.icon_spacing = 0.0;
        s.layout.bottom_margin = f32::NAN;
        s.appearance.corner_radius = 99.0;
        s.appearance.opacity = 250.0;
        s.animations.max_scale = 900.0;
        s.general.language = 99;
        let out = s.apply(&base);
        assert_eq!(out.layout.icon_size, 64.0);
        assert_eq!(out.layout.icon_spacing, 2.0);
        assert_eq!(out.layout.bottom_margin, 10.0);
        assert_eq!(out.appearance.corner_radius, 24.0);
        assert_eq!(out.appearance.opacity, 1.0);
        assert_eq!(out.magnification.max_scale, 2.0);
        assert_eq!(out.language, base.language);
    }

    #[test]
    fn last_page_roundtrips_and_unknown_falls_back() {
        let base = Config::default();
        for (i, id) in PAGE_IDS.iter().enumerate() {
            let mut c = base.clone();
            c.control_center.last_page = Some((*id).into());
            let s = UiState::from_config(&c);
            assert_eq!(s.page, i as i32);
            assert_eq!(
                s.apply(&base).control_center.last_page.as_deref(),
                Some(*id)
            );
        }
        let mut c = base.clone();
        c.control_center.last_page = Some("nope".into());
        assert_eq!(UiState::from_config(&c).page, 0);
    }

    #[test]
    fn untouched_fields_are_kept() {
        let mut base = Config::default();
        base.layout.dock_height = 70.0;
        base.layout.padding = 13.0;
        base.appearance.border_glow = true;
        let out = UiState::from_config(&base).apply(&base);
        assert_eq!(out.layout.dock_height, 70.0);
        assert_eq!(out.layout.padding, 13.0);
        assert!(out.appearance.border_glow);
    }
}
