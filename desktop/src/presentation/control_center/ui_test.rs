//! Opens the real window once (winit + software renderer): theme switch, page captures,
//! memory before/open/after close. Run on purpose:
//! `WINMCDOCK_CAPTURE_DIR=<dir> cargo test --lib control_center::ui_test -- --ignored --nocapture`

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use slint::{ComponentHandle, Timer, TimerMode};

use super::ui::Settings;
use super::{ControlCenter, ControlCenterHooks};
use crate::config::{Config, Theme};
use crate::core::{Capabilities, CapabilityLevel};

/// (working set, private bytes) of this process via PowerShell; no unsafe in presentation.
fn memory_mb() -> (f64, f64) {
    use std::os::windows::process::CommandExt;
    let script = format!(
        "$p = Get-Process -Id {}; \"$($p.WorkingSet64) $($p.PrivateMemorySize64)\"",
        std::process::id()
    );
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .output()
        .expect("powershell runs");
    let text = String::from_utf8_lossy(&out.stdout);
    let mut it = text
        .split_whitespace()
        .map(|v| v.parse::<f64>().unwrap_or(0.0));
    let mb = |b: f64| b / 1024.0 / 1024.0;
    (mb(it.next().unwrap_or(0.0)), mb(it.next().unwrap_or(0.0)))
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// Minimal PNG writer (stored deflate blocks): avoids adding an image dependency.
pub(super) fn write_png(path: &Path, w: u32, h: u32, rgba: &[u8]) {
    let mut raw = Vec::with_capacity((w as usize * 4 + 1) * h as usize);
    for row in rgba.chunks(w as usize * 4) {
        raw.push(0);
        raw.extend_from_slice(row);
    }
    let mut z = vec![0x78, 0x01];
    let mut chunks = raw.chunks(65535).peekable();
    while let Some(c) = chunks.next() {
        z.push(u8::from(chunks.peek().is_none()));
        z.extend_from_slice(&(c.len() as u16).to_le_bytes());
        z.extend_from_slice(&(!(c.len() as u16)).to_le_bytes());
        z.extend_from_slice(c);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + u32::from(x)) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8; 4], data: &[u8]| {
        png.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(data);
        png.extend_from_slice(&body);
        png.extend_from_slice(&crc32(&body).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(b"IHDR", &ihdr);
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    std::fs::write(path, png).expect("write png");
}

fn snapshot(cc: &ControlCenter, dir: &Path, name: &str) {
    let buf = cc.window.window().take_snapshot().expect("snapshot");
    let (w, h) = (buf.width(), buf.height());
    write_png(&dir.join(name), w, h, buf.as_bytes());
    println!("capture {name}: {w}x{h}");
}

#[test]
#[ignore = "opens a real window; run on purpose"]
fn open_switch_theme_close_and_measure() {
    let dir: PathBuf = std::env::var_os("WINMCDOCK_CAPTURE_DIR")
        .map(Into::into)
        .unwrap_or_else(std::env::temp_dir);
    let changes: Rc<RefCell<Vec<Config>>> = Rc::default();
    let closed = Rc::new(RefCell::new(0u32));

    let mut cfg = Config::default();
    cfg.appearance.theme = Theme::Dark;
    cfg.control_center.last_page = Some("appearance".into());
    let mut caps = Capabilities::none("not provided by the platform");
    caps.volume = CapabilityLevel::Supported;
    caps.show_desktop = CapabilityLevel::Supported;
    caps.backdrop_blur = CapabilityLevel::Degraded("tint only, no blur radius");

    let before = memory_mb();
    let (c1, c2) = (changes.clone(), closed.clone());
    let cc = ControlCenter::open(
        &cfg,
        &caps,
        ControlCenterHooks {
            on_change: Box::new(move |c| c1.borrow_mut().push(c)),
            on_restore_defaults: Box::new(|_| {}),
            on_open: Box::new(|_| {}),
            on_check_update: Box::new(|| {}),
            on_install_update: Box::new(|| {}),
            on_closed: Box::new(move || *c2.borrow_mut() += 1),
            on_preview_request: Box::new(|_, _, _| {}),
            on_import_taskbar_pins: Box::new(|| {}),
            on_quit: Box::new(|| {}),
        },
    )
    .expect("open");
    // Keep the window off the user's visible area while it is being captured.
    cc.window
        .window()
        .set_position(slint::PhysicalPosition::new(-12000, -12000));
    let cc = Rc::new(RefCell::new(Some(cc)));

    let step = Rc::new(RefCell::new(0u32));
    let report = Rc::new(RefCell::new(Vec::<String>::new()));
    let timer = Timer::default();
    let (cc2, step2, changes2, report2, dir2) = (
        cc.clone(),
        step.clone(),
        changes.clone(),
        report.clone(),
        dir.clone(),
    );
    timer.start(TimerMode::Repeated, Duration::from_millis(600), move || {
        let n = *step2.borrow();
        *step2.borrow_mut() += 1;
        let mut slot = cc2.borrow_mut();
        match n {
            0 => {
                let open = memory_mb();
                report2.borrow_mut().push(format!(
                    "working set MB: before {:.1} | open {:.1}; private MB: before {:.1} | open {:.1}",
                    before.0, open.0, before.1, open.1
                ));
                snapshot(slot.as_ref().unwrap(), &dir2, "cc-dark.png");
            }
            1 => {
                let cc = slot.as_ref().unwrap();
                let mut light = cfg.clone();
                light.appearance.theme = Theme::Light;
                cc.update_config(&light);
            }
            2 => {
                snapshot(slot.as_ref().unwrap(), &dir2, "cc-light.png");
                let cc = slot.as_ref().unwrap();
                // Same path as a click: UI property then `changed()`.
                let s = cc.window.global::<Settings>();
                s.set_theme(0);
                s.set_page(7);
                s.invoke_changed();
            }
            3 => snapshot(slot.as_ref().unwrap(), &dir2, "cc-sistema.png"),
            4 => slot.as_ref().unwrap().window.global::<Settings>().set_page(10),
            5 => snapshot(slot.as_ref().unwrap(), &dir2, "cc-sobre.png"),
            6 => {
                let cc = slot.take().unwrap();
                cc.close();
            }
            7 => {
                let after = memory_mb();
                report2.borrow_mut().push(format!(
                    "after close: working set {:.1} MB, private {:.1} MB",
                    after.0, after.1
                ));
                slint::quit_event_loop().expect("quit");
            }
            _ => {}
        }
        let _ = &changes2;
    });
    slint::run_event_loop_until_quit().expect("event loop");

    for line in report.borrow().iter() {
        println!("{line}");
    }
    let seen = changes.borrow();
    println!("on_change calls: {}", seen.len());
    let last = seen.last().expect("UI change reached on_change");
    assert_eq!(last.appearance.theme, Theme::Dark);
    assert_eq!(last.control_center.last_page.as_deref(), Some("about"));
    assert_eq!(
        *closed.borrow(),
        0,
        "programmatic close does not fire on_closed"
    );
}
