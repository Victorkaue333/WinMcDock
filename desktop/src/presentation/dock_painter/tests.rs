use std::sync::Arc;
use std::time::{Duration, Instant};

use super::*;
use crate::animation::magnify::{Magnifier, MagnifyParams};
use crate::config::{Appearance, DockTheme, Preset, Theme};
use crate::core::{
    AudioState, Capabilities, CapabilityLevel, DockState, LaunchTarget, PinnedApp, RgbaImage,
};

/// Where the ignored render tests write PNGs: `WINMCDOCK_TEST_OUT`, else the system temp dir.
fn scratch() -> String {
    std::env::var("WINMCDOCK_TEST_OUT").unwrap_or_else(|_| {
        std::env::temp_dir()
            .join("winmcdock-tests")
            .to_string_lossy()
            .into_owned()
    })
}

fn fonts(with_symbols: bool) -> Option<DockFonts> {
    let text = std::fs::read("C:/Windows/Fonts/segoeui.ttf").ok()?;
    let symbols = if with_symbols {
        std::fs::read("C:/Windows/Fonts/SegoeIcons.ttf").ok()
    } else {
        None
    };
    Some(DockFonts { text, symbols })
}

fn painter(with_symbols: bool) -> Option<DockPainter> {
    DockPainter::new(fonts(with_symbols)?).ok()
}

fn icon(seed: u8) -> Arc<RgbaImage> {
    let n = 64u32;
    let mut px = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let inside = (x as i32 - 32).pow(2) + (y as i32 - 32).pow(2) < 26 * 26;
            let a = if inside { 255 } else { 0 };
            let h = seed.wrapping_mul(37);
            px.extend([
                h.wrapping_add((x * 3) as u8),
                (h / 2).wrapping_add((y * 3) as u8),
                255 - h,
                a,
            ]);
        }
    }
    Arc::new(RgbaImage::new(n, n, px).unwrap())
}

fn all_supported() -> Capabilities {
    let mut c = Capabilities::none("test");
    c.volume = CapabilityLevel::Supported;
    c.microphone = CapabilityLevel::Supported;
    c.network_status = CapabilityLevel::Supported;
    c.keyboard_language = CapabilityLevel::Supported;
    c.battery = CapabilityLevel::Supported;
    c.third_party_tray = CapabilityLevel::Supported;
    c.show_desktop = CapabilityLevel::Supported;
    c
}

fn state(apps: usize, caps: &Capabilities) -> DockState {
    let pins = (0..apps)
        .map(|i| PinnedApp {
            app_id: AppId::from_executable_path(&format!("c:\\apps\\app{i}.exe")),
            display_name: format!("App {i}"),
            target: LaunchTarget::Executable {
                path: format!("c:\\apps\\app{i}.exe").into(),
                args: vec![],
            },
        })
        .collect();
    DockState::new(pins, caps)
}

/// Scene with a magnifier pointer at `pointer_dip` (relative to the rest layout), or at rest.
fn scene(theme: Theme, scale: f32, apps: usize, pointer_dip: Option<f32>) -> DockScene {
    let tokens = DockTokens::for_theme(theme, Preset::ModernGlass, &Appearance::default());
    scene_with(tokens, scale, apps, pointer_dip)
}

fn scene_with(tokens: DockTokens, scale: f32, apps: usize, pointer_dip: Option<f32>) -> DockScene {
    let mut items = state(apps, &all_supported()).items();
    for (i, it) in items.iter_mut().enumerate() {
        if let DockItem::App(a) = it {
            a.running = i % 3 != 0;
        }
    }
    let mut mag = Magnifier::new(MagnifyParams::for_icon_size(tokens.metrics.icon_size));
    mag.set_items(&item_specs(&items, &tokens), tokens.metrics.icon_spacing);
    mag.set_pointer(pointer_dip);
    for _ in 0..60 {
        mag.tick(Duration::from_millis(16));
    }
    let rest = mag.rest_layout().clone();
    let avail = rest.total_width + tokens.magnify_room();
    let mut s = DockScene::new(items, tokens, scale);
    s.layout = mag.layout(avail);
    s.rest = rest;
    for (i, it) in s.items.iter().enumerate() {
        if let DockItem::App(a) = it {
            s.icons.insert(a.app_id.clone(), icon(i as u8));
        }
    }
    s.foreground = Some(AppId::from_executable_path("c:\\apps\\app4.exe"));
    s.clock = ClockText {
        time: "12:30".into(),
        date: "16/12/2026".into(),
    };
    s.audio = Some(AudioState {
        level: 0.7,
        muted: false,
    });
    s
}

#[test]
fn frame_has_preferred_size() {
    let Some(mut p) = painter(false) else { return };
    for scale in [1.0, 1.5] {
        let s = scene(Theme::Dark, scale, 6, None);
        let (w, h) = preferred_size(&s);
        let f = p.paint(&s);
        assert_eq!((f.width(), f.height()), (w, h));
        assert_eq!(f.pixels().len(), (w * h * 4) as usize);
    }
}

#[test]
fn transparent_outside_opaque_inside_and_premultiplied() {
    let Some(mut p) = painter(false) else { return };
    let s = scene(Theme::Dark, 1.0, 6, None);
    let f = p.paint(&s);
    let (w, h) = (f.width() as usize, f.height() as usize);
    let alpha = |x: usize, y: usize| f.pixels()[(y * w + x) * 4 + 3];
    // Whole headroom row and the far corners are alpha 0 (click-through).
    assert!((0..w).all(|x| alpha(x, 0) == 0));
    assert_eq!(alpha(w - 1, h - 1), 0);
    let mut lay = FrameLayout::default();
    lay.compute(&s);
    let c = lay.capsule;
    assert!(alpha(((c.l + c.r) / 2.0) as usize, (c.t + 3.0) as usize) > 0);
    for px in f.pixels().as_chunks::<4>().0 {
        assert!(px[0] <= px[3] && px[1] <= px[3] && px[2] <= px[3]);
    }
}

#[test]
fn light_and_dark_differ() {
    let Some(mut p) = painter(false) else { return };
    let d = p.paint(&scene(Theme::Dark, 1.0, 4, None));
    let l = p.paint(&scene(Theme::Light, 1.0, 4, None));
    assert_eq!((d.width(), d.height()), (l.width(), l.height()));
    assert_ne!(d.pixels(), l.pixels());
}

#[test]
fn hit_test_finds_item_and_capsule() {
    let s = scene(Theme::Dark, 1.0, 6, None);
    let mut lay = FrameLayout::default();
    lay.compute(&s);
    let sl = lay.slots[2];
    let y = lay.row_center_y;
    assert_eq!(
        hit_test(&s, sl.rest_x + sl.rest_size / 2.0, y),
        Some(HitTarget::Item(2))
    );
    assert_eq!(
        hit_test(&s, lay.capsule.l + 2.0, y),
        Some(HitTarget::Capsule)
    );
    assert_eq!(hit_test(&s, 1.0, 1.0), None);
    // Above the capsule where nothing is magnified: click-through.
    assert_eq!(hit_test(&s, sl.rest_x + 5.0, 2.0), None);
}

#[test]
fn show_desktop_item_is_laid_out_and_drawn() {
    let Some(mut p) = painter(false) else { return };
    let mut caps = all_supported();
    let with = scene(Theme::Dark, 1.0, 4, None);
    assert!(matches!(with.items.last(), Some(DockItem::ShowDesktop)));
    caps.show_desktop = CapabilityLevel::Unavailable("no");
    let without = state(4, &caps).items();
    assert!(!without.contains(&DockItem::ShowDesktop));
    assert!(without.len() + 2 == with.items.len());
    // Hovering it draws a highlight: the frame changes.
    let mut hovered = scene(Theme::Dark, 1.0, 4, None);
    let before = p.paint(&hovered);
    hovered.hover = Some(hovered.items.len() - 1);
    let after = p.paint(&hovered);
    assert_ne!(before.pixels(), after.pixels());
    let mut l = FrameLayout::default();
    l.compute(&with);
    let last = with.items.len() - 1;
    let sl = l.slots[last];
    assert_eq!(
        hit_test(&with, sl.rest_x + sl.rest_size / 2.0, l.row_center_y),
        Some(HitTarget::Item(last))
    );
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
    }
    !c
}

/// Uncompressed PNG, enough for a visual check without the `png` feature.
fn save_png(path: &str, w: u32, h: u32, rgba: &[u8]) {
    let mut raw = Vec::new();
    for row in rgba.chunks_exact(w as usize * 4) {
        raw.push(0);
        raw.extend_from_slice(row);
    }
    let mut z = vec![0x78, 0x01];
    let mut chunks = raw.chunks(65535).peekable();
    while let Some(c) = chunks.next() {
        z.push(u8::from(chunks.peek().is_none()));
        z.extend((c.len() as u16).to_le_bytes());
        z.extend((!(c.len() as u16)).to_le_bytes());
        z.extend_from_slice(c);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend(((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
    let mut chunk = |kind: &[u8; 4], body: &[u8]| {
        out.extend((body.len() as u32).to_be_bytes());
        let mut k = kind.to_vec();
        k.extend_from_slice(body);
        out.extend_from_slice(&k);
        out.extend(crc32(&k).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend(w.to_be_bytes());
    ihdr.extend(h.to_be_bytes());
    ihdr.extend([8, 6, 0, 0, 0]);
    chunk(b"IHDR", &ihdr);
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    std::fs::write(path, out).unwrap();
}

/// Composites the premultiplied BGRA frame over a wallpaper-like gradient into opaque RGBA.
fn over_wallpaper(f: &BgraFrame, dark: bool) -> Vec<u8> {
    let (w, h) = (f.width() as usize, f.height() as usize);
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let k = x as f32 / w as f32;
            let bg = if dark {
                [
                    (40.0 + 60.0 * k) as u32,
                    (70.0 + 50.0 * (1.0 - k)) as u32,
                    (130.0 + 60.0 * k) as u32,
                ]
            } else {
                [
                    (200.0 + 40.0 * k) as u32,
                    (215.0 + 20.0 * (1.0 - k)) as u32,
                    (235.0 - 30.0 * k) as u32,
                ]
            };
            let p = &f.pixels()[(y * w + x) * 4..][..4];
            let inv = 255 - p[3] as u32;
            out.extend([
                (p[2] as u32 + bg[0] * inv / 255).min(255) as u8,
                (p[1] as u32 + bg[1] * inv / 255).min(255) as u8,
                (p[0] as u32 + bg[2] * inv / 255).min(255) as u8,
                255,
            ]);
        }
    }
    out
}

#[test]
#[ignore = "visual check and timing; run with --release -- --ignored --nocapture"]
fn render_pngs_and_measure() {
    let Some(mut dark) = painter(true) else {
        return;
    };
    let Some(mut light) = painter(false) else {
        return;
    };
    // Pointer over item 6 at 1.5x: magnified icons, tooltip, pressed/hover states.
    for (name, theme, p) in [
        ("dark", Theme::Dark, &mut dark),
        ("light", Theme::Light, &mut light),
    ] {
        let mut s = scene(theme, 1.5, 14, Some(330.0));
        let mut lay = FrameLayout::default();
        lay.compute(&s);
        s.hover = Some(6);
        s.tooltip = Some(Tooltip {
            text: "App 3".into(),
            anchor: 6,
        });
        s.keyboard_focus = Some(s.items.len() - 1);
        let f = p.paint(&s);
        let rgba = over_wallpaper(&f, theme == Theme::Dark);
        save_png(
            &format!("{}/painter-{name}.png", scratch()),
            f.width(),
            f.height(),
            &rgba,
        );
        println!("{name}: frame {}x{}", f.width(), f.height());
    }

    // Glyph sheet of candidate Segoe Fluent codepoints, to verify the map by eye.
    if let Some(fnt) = fonts(true) {
        let mut ps = DockPainter::new(fnt).unwrap();
        let mut pix = Pixmap::new(900, 60).unwrap();
        pix.fill(Color::WHITE);
        let list = [
            '\u{E782}', '\u{E721}', '\u{E767}', '\u{E992}', '\u{E993}', '\u{E994}', '\u{E995}',
            '\u{E74F}', '\u{E720}', '\u{E701}', '\u{E774}', '\u{E83F}', '\u{E70E}', '\u{E700}',
        ];
        for (i, ch) in list.iter().enumerate() {
            let col = crate::config::Rgba {
                r: 0,
                g: 0,
                b: 0,
                a: 255,
            };
            ps.fonts.draw(
                &mut pix,
                FontKind::Symbols,
                &ch.to_string(),
                (10.0 + i as f32 * 60.0, 40.0, 32.0),
                col,
            );
            println!(
                "U+{:04X} present={}",
                *ch as u32,
                ps.fonts.symbol_available(*ch)
            );
        }
        let rgba: Vec<u8> = pix.data().to_vec();
        save_png(&format!("{}/glyph-sheet.png", scratch()), 900, 60, &rgba);
    }

    for scale in [1.0f32, 1.5] {
        let mut ps = painter(true).unwrap();
        let mut scenes: Vec<DockScene> = (0..20)
            .map(|i| scene(Theme::Dark, scale, 14, Some(100.0 + i as f32 * 30.0)))
            .collect();
        scenes.push(scene(Theme::Dark, scale, 14, None));
        let mut buf = Vec::new();
        for s in &scenes {
            ps.paint_into(s, &mut buf); // warm caches
        }
        let t0 = Instant::now();
        for i in 0..200 {
            ps.paint(&scenes[i % scenes.len()]);
        }
        let paint_ms = t0.elapsed().as_secs_f64() * 1000.0 / 200.0;
        let t1 = Instant::now();
        for i in 0..200 {
            ps.paint_into(&scenes[i % scenes.len()], &mut buf);
        }
        let into_ms = t1.elapsed().as_secs_f64() * 1000.0 / 200.0;
        println!("scale {scale}: paint {paint_ms:.3} ms/frame, paint_into {into_ms:.3} ms/frame");
    }
}

/// Ghost-frame guard: a smaller frame painted into a reused painter and buffer must equal the
/// same frame painted fresh, so no pixel of the earlier, larger frame survives.
#[test]
fn reused_buffer_keeps_no_pixel_of_the_previous_frame() {
    let (Some(mut reused), Some(mut fresh)) = (painter(false), painter(false)) else {
        return;
    };
    let big = scene(Theme::Light, 1.0, 9, Some(200.0));
    let small = scene(Theme::Light, 1.0, 2, None);
    let mut buf = Vec::new();
    reused.paint_into(&big, &mut buf);
    let (w, h) = reused.paint_into(&small, &mut buf);
    let clean = fresh.paint(&small);
    assert_eq!((w, h), (clean.width(), clean.height()));
    assert_eq!(buf.len(), clean.pixels().len());
    assert!(
        buf == clean.pixels(),
        "pixels of the previous frame survived"
    );
}

/// Premultiplied BGRA frame over one flat wallpaper color, as opaque RGBA.
fn over_flat(f: &BgraFrame, bg: [u32; 3]) -> Vec<u8> {
    f.pixels()
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| {
            let inv = 255 - p[3] as u32;
            let mix = |c: u8, b: u32| (c as u32 + b * inv / 255).min(255) as u8;
            [mix(p[2], bg[0]), mix(p[1], bg[1]), mix(p[0], bg[2]), 255]
        })
        .collect()
}

const CONTRAST_WALLS: [[u32; 3]; 4] = [[255, 255, 255], [192, 196, 200], [30, 111, 217], [0, 0, 0]];

/// Contrast sheets: the Dock over white, silver, blue and black, at 100% and 40% opacity.
/// WINMCDOCK_CONTRAST_TAG names the set (before/after).
#[test]
#[ignore = "visual contrast check; run with -- --ignored --nocapture"]
fn render_contrast_sheets() {
    let tag = std::env::var("WINMCDOCK_CONTRAST_TAG").unwrap_or_else(|_| "after".into());
    let Some(mut p) = painter(true) else { return };
    for preset in [Preset::ModernGlass, Preset::Minimal] {
        for theme in [Theme::Dark, Theme::Light] {
            let (mut sheet, mut width) = (Vec::new(), 0usize);
            for opacity in [1.0, 0.4] {
                let a = Appearance {
                    preset,
                    opacity,
                    ..Appearance::default()
                };
                let mut s = scene(theme, 1.0, 6, None);
                s.tokens = DockTokens::for_theme(theme, preset, &a);
                let f = p.paint(&s);
                let mut lay = FrameLayout::default();
                lay.compute(&s);
                width = f.width() as usize;
                let top = (lay.capsule.t as usize).saturating_sub(8);
                for bg in CONTRAST_WALLS {
                    sheet.extend_from_slice(&over_flat(&f, bg)[top * width * 4..]);
                }
            }
            let path = format!("{}/contrast/{tag}-{preset:?}-{theme:?}.png", scratch());
            save_png(
                &path,
                width as u32,
                (sheet.len() / (width * 4)) as u32,
                &sheet,
            );
            println!("{path}");
        }
    }
}

/// Every Dock theme over white, blue and black wallpaper (as shipped, then glow and border
/// flipped), plus its gallery card. Output: `<WINMCDOCK_TEST_OUT>/themes/`.
#[test]
#[ignore = "visual check of the themes; run with -- --ignored --nocapture"]
fn render_themes() {
    let Some(mut p) = painter(true) else { return };
    let walls = [[255, 255, 255], [30, 111, 217], [0, 0, 0]];
    let dir = format!("{}/themes", scratch());
    for dock_theme in DockTheme::ALL {
        let plain = Appearance {
            dock_theme,
            ..Appearance::default()
        };
        let base = DockTokens::for_theme(Theme::Dark, Preset::default(), &plain);
        let flipped = Appearance {
            glow: Some(!base.glow),
            border: Some(base.palette.border_top.a == 0),
            ..plain.clone()
        };
        let (mut sheet, mut width) = (Vec::new(), 0usize);
        for a in [&plain, &flipped] {
            let mut s = scene(Theme::Dark, 1.5, 6, None);
            s.tokens = DockTokens::for_theme(Theme::Dark, Preset::default(), a);
            let f = p.paint(&s);
            let mut lay = FrameLayout::default();
            lay.compute(&s);
            width = f.width() as usize;
            let top = (lay.capsule.t as usize).saturating_sub(12);
            for bg in walls {
                sheet.extend_from_slice(&over_flat(&f, bg)[top * width * 4..]);
            }
        }
        let path = format!("{dir}/dock-{dock_theme:?}.png");
        save_png(
            &path,
            width as u32,
            (sheet.len() / (width * 4)) as u32,
            &sheet,
        );
        let spec = crate::presentation::tokens::ThemeSpec::of(dock_theme, Preset::default(), true);
        let card = paint_theme_card(&base, spec.card_wall, 3.0).unwrap();
        save_png(
            &format!("{dir}/card-{dock_theme:?}.png"),
            card.width(),
            card.height(),
            card.pixels(),
        );
        println!("{path}");
    }
}

/// The painter really draws the backings: pixels beside the clock and inside the Search tile,
/// over white and black wallpaper at 20% opacity, contrast with the text and the glyph.
#[test]
fn backings_reach_contrast_in_the_painted_frame() {
    use crate::presentation::tokens::contrast;
    let Some(mut p) = painter(false) else { return };
    let standard = [
        (Theme::Dark, Preset::ModernGlass),
        (Theme::Light, Preset::ModernGlass),
        (Theme::Dark, Preset::Minimal),
    ]
    .map(|(t, preset)| (t, preset, DockTheme::Standard, 0.2));
    // Named themes as shipped and at the lowest opacity.
    let named = DockTheme::ALL[1..]
        .iter()
        .flat_map(|&d| [1.0, 0.2].map(|o| (Theme::Dark, Preset::default(), d, o)));
    for (theme, preset, dock_theme, opacity) in standard.into_iter().chain(named) {
        let a = Appearance {
            dock_theme,
            preset,
            opacity,
            ..Appearance::default()
        };
        let mut s = scene(theme, 1.0, 4, None);
        s.tokens = DockTokens::for_theme(theme, preset, &a);
        let pal = s.tokens.palette;
        let f = p.paint(&s);
        let mut lay = FrameLayout::default();
        lay.compute(&s);
        let w = f.width() as usize;
        let find = |want: &DockItem| s.items.iter().position(|it| it == want).unwrap();
        let clock = lay.slots[find(&DockItem::Clock)];
        let search = lay.slots[find(&DockItem::Search)];
        for bg in [[255, 255, 255], [0, 0, 0]] {
            let rgba = over_flat(&f, bg);
            let at = |x: f32, y: f32| {
                let i = (y as usize * w + x as usize) * 4;
                crate::config::Rgba {
                    r: rgba[i],
                    g: rgba[i + 1],
                    b: rgba[i + 2],
                    a: 255,
                }
            };
            let tag = format!("{dock_theme:?} {theme:?} {preset:?} {opacity} {bg:?}");
            let chip = at(clock.x + 2.0, lay.row_center_y);
            assert!(contrast(pal.text_primary, chip) >= 4.5, "clock {tag}");
            assert!(contrast(pal.text_secondary, chip) >= 4.5, "date {tag}");
            let tile = at(search.x + 2.0, search.y_top + search.size / 2.0);
            assert!(contrast(pal.glyph, tile) >= 3.0, "search {tag}");
        }
    }
}

#[test]
#[ignore = "visual check of the size range; run with -- --ignored --nocapture"]
fn render_icon_sizes() {
    let Some(mut p) = painter(true) else { return };
    for (icon, height) in [(24.0, 28.0), (24.0, 40.0), (44.0, 68.0), (64.0, 96.0)] {
        let layout = crate::config::Layout {
            icon_size: icon,
            dock_height: height,
            icon_spacing: (icon / 5.5_f32).round(),
            ..crate::config::Layout::default()
        };
        let t = DockTokens::for_theme(Theme::Dark, Preset::ModernGlass, &Appearance::default())
            .with_layout(&layout);
        let s = scene_with(t, 1.0, 6, None);
        let f = p.paint(&s);
        let rgba = over_wallpaper(&f, true);
        save_png(
            &format!("{}/size-{icon}-{height}.png", scratch()),
            f.width(),
            f.height(),
            &rgba,
        );
    }
}

#[test]
#[ignore = "visual check of the volume HUD; run with -- --ignored --nocapture"]
fn render_volume_hud() {
    for (theme, dark) in [(Theme::Dark, true), (Theme::Light, false)] {
        let Some(mut p) = painter(dark) else { return };
        for (tag, level, muted) in [("0", 0.0, false), ("50", 0.5, false), ("muted", 0.5, true)] {
            let mut s = scene(theme, 1.5, 4, None);
            let anchor = s
                .items
                .iter()
                .position(|i| *i == DockItem::SystemControl(SystemControlKind::Volume))
                .unwrap();
            s.hud = Some(VolumeHud {
                anchor,
                level,
                muted,
                opacity: 1.0,
            });
            let f = p.paint(&s);
            let rgba = over_wallpaper(&f, dark);
            save_png(
                &format!("{}/hud-{theme:?}-{tag}.png", scratch()),
                f.width(),
                f.height(),
                &rgba,
            );
        }
    }
}

#[test]
fn item_boxes_grow_around_the_rest_centre_under_the_pointer() {
    let at_rest = scene(Theme::Dark, 1.0, 5, None);
    let k = at_rest
        .items
        .iter()
        .position(|it| matches!(it, DockItem::App(_)))
        .unwrap();
    let centre = at_rest.rest.item_x[k] + at_rest.rest.item_size[k] / 2.0;
    let s = scene(Theme::Dark, 1.0, 5, Some(centre));
    let rest = item_rects(&s)[k];
    let drawn = item_boxes(&s)[k];
    assert_eq!(item_boxes(&s).len(), s.items.len());
    assert!(
        drawn[2] - drawn[0] > rest[2] - rest[0] + 1.0,
        "{drawn:?} vs {rest:?}"
    );
    let (cd, cr) = ((drawn[0] + drawn[2]) / 2.0, (rest[0] + rest[2]) / 2.0);
    assert!((cd - cr).abs() < 1.5, "{cd} vs {cr}");
}
