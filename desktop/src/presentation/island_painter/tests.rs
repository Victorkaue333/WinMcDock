use std::time::Duration;

use super::*;

fn painter() -> Option<IslandPainter> {
    let text = std::fs::read("C:/Windows/Fonts/segoeui.ttf").ok()?;
    IslandPainter::new(IslandFonts {
        text,
        bold: std::fs::read("C:/Windows/Fonts/segoeuib.ttf").ok(),
    })
    .ok()
}

fn media(playing: bool) -> MediaSnapshot {
    MediaSnapshot {
        app_id: "Spotify.exe".into(),
        title: "A fairly long song title that will not fit in the pill".into(),
        artist: "Some Artist".into(),
        playing,
        position: Duration::from_secs(75),
        duration: Duration::from_secs(215),
        position_at: None,
        has_thumbnail: true,
    }
}

fn alpha_at(px: &[u8], w: u32, x: u32, y: u32) -> u8 {
    px[((y * w + x) * 4 + 3) as usize]
}

#[test]
fn frame_scales_with_dpi() {
    assert_eq!(frame_size(1.0), (352, 280));
    assert_eq!(frame_size(1.5), (528, 420));
}

#[test]
fn buttons_hit_only_when_expanded() {
    let content = Content::new(true, None, false);
    let lay = Layout::new(1.25, content, 0.0);
    for b in BUTTONS {
        let r = lay.button_rect(b);
        let (x, y) = ((r.x + r.w / 2.0) as i32, (r.y + r.h / 2.0) as i32);
        assert_eq!(hit_test(1.25, true, content, x, y), Some(b));
        assert_eq!(hit_test(1.25, false, content, x, y), None);
    }
    assert_eq!(hit_test(1.0, true, content, 2, 2), None);
    // The three buttons sit inside the card, left to right.
    let xs: Vec<f32> = BUTTONS.iter().map(|b| lay.button_rect(*b).x).collect();
    assert!(xs.windows(2).all(|w| w[0] < w[1]));
    let last = lay.button_rect(IslandButton::Next);
    assert!(last.x + last.w <= lay.card.x + lay.card.w);
    assert!(last.y + last.h <= lay.card.y + lay.card.h);
}

#[test]
fn app_label_from_source_ids() {
    assert_eq!(app_label("Spotify.exe"), "Spotify");
    assert_eq!(
        app_label("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"),
        "Spotify"
    );
    assert_eq!(
        app_label("Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic"),
        "ZuneMusic"
    );
    assert_eq!(app_label("C:\\Apps\\vlc.exe"), "Vlc");
    assert_eq!(app_label("msedge"), "Msedge");
    assert_eq!(app_label(""), "");
}

#[test]
fn level_bars_follow_peak_with_attack_and_decay() {
    let mut b = LevelBars::default();
    // Loud: rises fast (attack) to near its target within a few frames at 15 fps.
    for f in 0..6 {
        b.update(Some(1.0), f as f32 / 15.0, 1.0 / 15.0);
    }
    assert!(
        b.heights().iter().all(|h| *h > 0.3 && *h <= 1.0),
        "{:?}",
        b.heights()
    );
    // Bars differ (phase offsets), so they do not move in lockstep.
    let h = b.heights();
    assert!(h.iter().any(|x| (x - h[0]).abs() > 0.02));
    // Silence: decays towards flat, slower than it rose.
    let loud = b.heights();
    b.update(Some(0.0), 1.0, 1.0 / 15.0);
    let one = b.heights();
    assert!(one.iter().zip(loud).all(|(a, l)| *a < l && *a > 0.0));
    for f in 0..60 {
        b.update(Some(0.0), 1.0 + f as f32 / 15.0, 1.0 / 15.0);
    }
    assert!(b.heights().iter().all(|h| *h < 0.01));
    // Fallback motion stays inside 0..=1 and never flat-lines.
    for f in 0..100 {
        let t = f as f32 * 0.07;
        for i in 0..LEVEL_BARS {
            let v = LevelBars::target(i, None, t);
            assert!((0.25..=0.7).contains(&v));
        }
    }
    // Out-of-range input and a negative dt are harmless.
    b.update(Some(7.0), 0.0, -1.0);
    b.update(Some(f32::NAN.max(0.0)), 0.0, 10.0);
    assert!(b.heights().iter().all(|h| (0.0..=1.0).contains(h)));
}

#[test]
fn notices_part_sizes_the_card_and_adds_buttons() {
    let n = NoticesView {
        count: 3,
        latest: Some("App · title".into()),
        can_open: true,
    };
    let media_only = Layout::new(1.0, Content::new(true, None, false), 0.0);
    let both = Layout::new(1.0, Content::new(true, Some(&n), false), 0.0);
    let only = Layout::new(1.0, Content::new(false, Some(&n), false), 0.0);
    let idle = Layout::new(1.0, Content::new(false, None, false), 0.0);
    assert!(both.card.h > media_only.card.h);
    assert!(only.card.h < both.card.h);
    assert_eq!(idle.card, idle.pill, "nothing to show: no card");
    assert!(!Content::new(false, None, false).expandable());
    assert_eq!(both.buttons().len(), 5);
    assert_eq!(
        only.buttons(),
        [IslandButton::OpenNotice, IslandButton::ViewAll]
    );
    // Every button sits inside its card, and the card fits the frame.
    let (_, fh) = frame_size(1.0);
    for lay in [&both, &only] {
        assert!(lay.card.y + lay.card.h <= fh as f32);
        for b in lay.buttons() {
            let r = lay.button_rect(b);
            assert!(r.y + r.h <= lay.card.y + lay.card.h + 0.5, "{b:?}");
            assert!(r.x + r.w <= lay.card.x + lay.card.w + 0.5, "{b:?}");
        }
    }
    // Without an app id there is no open button.
    let no_open = NoticesView {
        can_open: false,
        ..n.clone()
    };
    let lay = Layout::new(1.0, Content::new(false, Some(&no_open), false), 0.0);
    assert_eq!(lay.buttons(), [IslandButton::ViewAll]);
    // A transient notice grows the media pill downward from the same top.
    let grown = Layout::new(1.0, Content::new(true, None, false), 1.0);
    assert_eq!(grown.pill.y, media_only.pill.y);
    assert_eq!(grown.pill.h, (M.pill_h + M.toast_h));
    // The microphone row adds one line at the bottom and still fits the frame.
    let mic = Layout::new(1.0, Content::new(true, Some(&n), true), 0.0);
    assert_eq!(mic.card.h, both.card.h + M.toast_h);
    assert!(mic.card.y + mic.card.h <= fh as f32);
    assert!(mic.mic_y > both.card.y + both.card.h - M.inset && mic.mic_y < mic.card.y + mic.card.h);
    let pill_only = Layout::new(1.0, Content::new(false, None, true), 0.0);
    assert_eq!(
        pill_only.card, pill_only.pill,
        "the mic alone does not open a card"
    );
}

#[test]
fn time_format() {
    assert_eq!(format_time(Duration::from_secs(0)), "0:00");
    assert_eq!(format_time(Duration::from_secs(75)), "1:15");
    assert_eq!(format_time(Duration::from_secs(3_725)), "1:02:05");
}

#[test]
fn ellipsis_fits() {
    let Some(mut p) = painter() else { return };
    let long = "A fairly long song title that will not fit";
    let cut = ellipsize(&mut p.fonts, FontKind::Text, long, 12.0, 100.0);
    assert!(cut.ends_with('…'));
    assert!(p.fonts.measure(FontKind::Text, &cut, 12.0) <= 100.0);
    assert_eq!(
        ellipsize(&mut p.fonts, FontKind::Text, "Short", 12.0, 100.0),
        "Short"
    );
}

/// Collapsed: pixels only on the pill, alpha 0 (click-through) around it. Expanded: the card.
#[test]
fn paints_pill_and_card_with_transparent_surroundings() {
    let Some(mut p) = painter() else { return };
    let m = media(true);
    let cover = RgbaImage::new(2, 2, [200u8, 40, 90, 255].repeat(4));
    p.set_cover(cover.as_ref());
    let mut out = Vec::new();
    let mut shot = |morph: f32| {
        let scene = IslandScene {
            media: Some(&m),
            notices: None,
            toast: None,
            toast_mic: false,
            mic: None,
            position: Duration::from_secs(75),
            morph,
            hover: Some(IslandButton::PlayPause),
            pressed: None,
            levels: None,
            scale: 1.0,
        };
        let (w, h) = p.paint_into(&scene, &mut out);
        assert_eq!((w, h), frame_size(1.0));
        assert_eq!(out.len(), (w * h * 4) as usize);
        (w, out.clone())
    };
    let (w, pill) = shot(0.0);
    assert!(
        alpha_at(&pill, w, w / 2, 6 + 15) > 200,
        "pill centre is opaque"
    );
    assert_eq!(
        alpha_at(&pill, w, 10, 60),
        0,
        "outside the pill clicks through"
    );
    let (w, card) = shot(1.0);
    assert!(alpha_at(&card, w, 10, 60) > 200, "card covers the frame");
    assert_eq!(alpha_at(&card, w, 0, 0), 0, "corner clicks through");
}
