//! Layout: icon size, spacing, bottom margin and "Folga da barra".

use super::super::ui::Settings;
use crate::config::Config;

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutPage {
    pub icon_size: f32,
    pub icon_spacing: f32,
    pub bottom_margin: f32,
    /// "Folga da barra", DIP above and below the icons: `(dock_height - icon_size) / 2`.
    pub bar_padding: f32,
}

impl LayoutPage {
    pub fn from_config(c: &Config) -> Self {
        Self {
            icon_size: c.layout.icon_size,
            icon_spacing: c.layout.icon_spacing,
            bottom_margin: c.layout.bottom_margin,
            bar_padding: (c.layout.dock_height - c.layout.icon_size) / 2.0,
        }
    }

    pub fn apply(&self, c: &mut Config) {
        c.layout.icon_size = self.icon_size;
        c.layout.icon_spacing = self.icon_spacing;
        c.layout.bottom_margin = self.bottom_margin;
        // `sanitize` keeps the padding inside `Layout::BAR_PADDING` for the clamped icon size.
        c.layout.dock_height = self.icon_size + 2.0 * self.bar_padding;
    }

    pub(crate) fn read(s: &Settings) -> Self {
        Self {
            icon_size: s.get_icon_size(),
            icon_spacing: s.get_icon_spacing(),
            bottom_margin: s.get_bottom_margin(),
            bar_padding: s.get_bar_padding(),
        }
    }

    pub(crate) fn write(&self, s: &Settings) {
        s.set_icon_size(self.icon_size);
        s.set_icon_spacing(self.icon_spacing);
        s.set_bottom_margin(self.bottom_margin);
        s.set_bar_padding(self.bar_padding);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::UiState;
    use crate::config::Config;

    #[test]
    fn bar_padding_sets_the_dock_height_and_is_clamped() {
        let base = Config::default();
        let mut s = UiState::from_config(&base);
        s.layout.bar_padding = 4.0;
        assert_eq!(s.apply(&base).layout.dock_height, 52.0);
        s.layout.icon_size = 40.0;
        s.layout.bar_padding = 16.0;
        assert_eq!(s.apply(&base).layout.dock_height, 72.0);
        s.layout.bar_padding = 1.0;
        assert_eq!(s.apply(&base).layout.dock_height, 44.0);
        s.layout.bar_padding = f32::NAN;
        assert_eq!(s.apply(&base).layout.dock_height, base.layout.dock_height);
    }

    /// The Dock at the Layout extremes, with Lente and Crescer over one app:
    /// `WINMCDOCK_RENDER_DIR=<dir> cargo test --lib pages::layout -- --ignored --nocapture`
    /// writes `dock-<icon>-<padding>-<lens|grow>.png`.
    #[test]
    #[ignore = "visual check of the Layout ranges; writes PNGs"]
    fn render_dock_sizes() {
        use crate::animation::magnify::{Magnifier, MagnifyParams};
        use crate::config::{Appearance, Layout, Preset, Theme};
        use crate::core::{
            AppId, Capabilities, CapabilityLevel, DockItem, DockState, LaunchTarget, PinnedApp,
            PlatformEvent, RgbaImage,
        };
        use crate::presentation::dock_painter::{DockFonts, DockPainter, DockScene, item_specs};
        use crate::presentation::tokens::DockTokens;
        use std::sync::Arc;
        use std::time::Duration;

        let Some(dir) = std::env::var_os("WINMCDOCK_RENDER_DIR") else {
            return;
        };
        let dir = std::path::PathBuf::from(dir);
        let Ok(text) = std::fs::read("C:/Windows/Fonts/segoeui.ttf") else {
            return;
        };
        let symbols = std::fs::read("C:/Windows/Fonts/SegoeIcons.ttf").ok();
        let mut painter = DockPainter::new(DockFonts { text, symbols }).unwrap();
        let mut caps = Capabilities::none("test");
        caps.volume = CapabilityLevel::Supported;
        caps.show_desktop = CapabilityLevel::Supported;
        let pins = (0..6)
            .map(|i| PinnedApp {
                app_id: AppId::from_executable_path(&format!("c:\\apps\\app{i}.exe")),
                display_name: format!("App {i}"),
                target: LaunchTarget::Executable {
                    path: format!("c:\\apps\\app{i}.exe").into(),
                    args: vec![],
                },
            })
            .collect();
        let mut state = DockState::new(pins, &caps);
        state.apply(&PlatformEvent::RecycleBinChanged { full: false });
        let items = state.items();
        for (icon, pad) in [
            (24.0, 2.0),
            (24.0, 12.0),
            (44.0, 12.0),
            (64.0, 12.0),
            (64.0, 16.0),
        ] {
            let layout = Layout {
                icon_size: icon,
                dock_height: icon + 2.0 * pad,
                ..Layout::default()
            };
            let tokens =
                DockTokens::for_theme(Theme::Dark, Preset::ModernGlass, &Appearance::default())
                    .with_layout(&layout)
                    .with_magnification(true, 1.6);
            for grow_only in [false, true] {
                let mut mag = Magnifier::new(MagnifyParams {
                    grow_only,
                    ..MagnifyParams::for_icon_size(icon)
                });
                mag.set_items(&item_specs(&items, &tokens), tokens.metrics.icon_spacing);
                let rest = mag.rest_layout().clone();
                // Pointer over the 4th pin.
                mag.set_pointer(Some(rest.item_x[3] + icon / 2.0));
                for _ in 0..80 {
                    mag.tick(Duration::from_millis(16));
                }
                let mut scene = DockScene::new(items.clone(), tokens.clone(), 1.0);
                scene.layout = mag.layout(rest.total_width + tokens.magnify_room());
                scene.rest = rest;
                scene.hover = Some(3);
                for (i, it) in items.iter().enumerate() {
                    if let DockItem::App(a) = it {
                        let c = (40 + 30 * i % 200) as u8;
                        let px: Vec<u8> =
                            (0..64 * 64).flat_map(|_| [c, 120, 255 - c, 255]).collect();
                        scene.icons.insert(
                            a.app_id.clone(),
                            Arc::new(RgbaImage::new(64, 64, px).unwrap()),
                        );
                    }
                }
                let f = painter.paint(&scene);
                // Premultiplied BGRA over a mid-grey wallpaper.
                let rgba: Vec<u8> = f
                    .pixels()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .flat_map(|p| {
                        let k = 255 - u32::from(p[3]);
                        let o = |c: u8| (u32::from(c) + 96 * k / 255).min(255) as u8;
                        [o(p[2]), o(p[1]), o(p[0]), 255]
                    })
                    .collect();
                let mode = if grow_only { "grow" } else { "lens" };
                let name = format!("dock-{icon}-{pad}-{mode}.png");
                super::super::super::ui_test::write_png(
                    &dir.join(&name),
                    f.width(),
                    f.height(),
                    &rgba,
                );
                println!("{name}: {}x{}", f.width(), f.height());
            }
        }
    }
}
