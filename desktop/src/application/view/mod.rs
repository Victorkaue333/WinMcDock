//! Pure helpers of the Dock composition: tokens from config, frame geometry, labels and the
//! first-run pins. No OS calls, so they are tested on any platform.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::animation::magnify::MagnifyParams;
use crate::animation::motion::{MagnifyMode, MotionPolicy, ReducedMagnify, ReducedMotion};
use crate::config::{self, Config, Theme};
use crate::core::{
    AppId, AudioState, DockItem, LaunchTarget, PinnedApp, RgbaImage, SystemControlKind,
    SystemSurface, WindowId,
};
use crate::icons;
use crate::platform::{CatalogEntry, PhysicalRect};
use crate::presentation::tokens::DockTokens;

/// `Theme::System` follows the Windows app mode (`system_light`).
pub fn resolve_theme(theme: Theme, system_light: bool) -> Theme {
    match theme {
        Theme::System if system_light => Theme::Light,
        Theme::System => Theme::Dark,
        t => t,
    }
}

/// Dock tokens (DIP) for the user's config.
pub fn tokens_for(cfg: &Config, system_light: bool) -> DockTokens {
    let theme = resolve_theme(cfg.appearance.theme, system_light);
    DockTokens::for_theme(theme, cfg.appearance.preset, &cfg.appearance)
        .with_layout(&cfg.layout)
        .with_magnification(cfg.magnification.enabled, cfg.magnification.max_scale)
}

/// Magnifier parameters for the "Movimento" choice; `icon_size` in DIP.
pub fn magnify_params(cfg: &Config, icon_size: f32) -> MagnifyParams {
    let m = &cfg.magnification;
    MagnifyParams {
        max_scale: m.max_scale,
        influence_radius_px: m.influence_radius * icon_size,
        grow_only: m.style == config::MagnifyStyle::Grow,
        ..MagnifyParams::for_icon_size(icon_size)
    }
}

/// `system_reduced`: the OS "Animation effects" setting is off (used by `FollowSystem`).
pub fn motion_policy(cfg: &Config, system_reduced: bool) -> MotionPolicy {
    let mut p = ReducedMotion::from(cfg.animations.reduce_motion)
        .resolve(system_reduced, ReducedMagnify::Snap);
    if !cfg.magnification.enabled {
        p.magnify = MagnifyMode::Disabled;
    }
    p.bounce &= cfg.animations.launch_bounce;
    p
}

/// Whether animations are reduced: the user's choice, or the OS setting by default.
pub fn reduced_motion(cfg: &Config, system_reduced: bool) -> bool {
    match cfg.animations.reduce_motion {
        config::ReduceMotion::On => true,
        config::ReduceMotion::Off => false,
        config::ReduceMotion::FollowSystem => system_reduced,
    }
}

pub fn icon_style(style: config::IconStyle) -> icons::IconStyle {
    match style {
        config::IconStyle::Native => icons::IconStyle::Native,
        config::IconStyle::Rounded => icons::IconStyle::Rounded,
    }
}

pub fn tile_theme(theme: Theme, system_light: bool) -> icons::TileTheme {
    match resolve_theme(theme, system_light) {
        Theme::Light => icons::TileTheme::Light,
        Theme::Dark | Theme::System => icons::TileTheme::Dark,
    }
}

/// Physical size icons are normalized to: large enough for the fully magnified icon.
pub fn icon_px(cfg: &Config, scale: f32) -> u32 {
    let grow = if cfg.magnification.enabled {
        cfg.magnification.max_scale.max(1.0)
    } else {
        1.0
    };
    (cfg.layout.icon_size * grow * scale)
        .round()
        .clamp(16.0, 512.0) as u32
}

/// Cache validity stamp: source file mtime/size when known, plus the tile theme (Rounded
/// tiles differ per theme and `IconKey` has no theme field).
pub fn icon_stamp(file: Option<(u64, u64)>, theme: icons::TileTheme) -> u64 {
    let (mtime, len) = file.unwrap_or((0, 0));
    let theme_bit = u64::from(theme == icons::TileTheme::Light) << 63;
    (mtime.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ len) ^ theme_bit ^ ICON_CACHE_GENERATION
}

/// Bumped when cached icons may be wrong: 1 drops tiles cached around blank icons.
const ICON_CACHE_GENERATION: u64 = 1;

/// Pointer x in frame pixels → magnifier x in DIP, relative to the rest layout's left edge.
/// Mirrors the painter, which centers the rest layout horizontally in the frame.
pub fn pointer_to_dip(x_px: f32, frame_w: u32, rest_total_dip: f32, scale: f32) -> f32 {
    let s = if scale > 0.0 { scale } else { 1.0 };
    let origin = frame_w as f32 / 2.0 - rest_total_dip * s / 2.0;
    (x_px - origin) / s
}

/// Screen rectangle of a `w`x`h` frame, bottom-centred on `work`. The frame extends
/// `shadow_bottom_dip` below the capsule, which sits `bottom_margin_dip` above the work area.
pub fn frame_bounds(
    work: PhysicalRect,
    w: u32,
    h: u32,
    bottom_margin_dip: f32,
    shadow_bottom_dip: f32,
    scale: f32,
) -> PhysicalRect {
    let x = work.x + (work.width as i32 - w as i32) / 2;
    let lift = ((bottom_margin_dip - shadow_bottom_dip) * scale).round() as i32;
    let y = work.y + work.height as i32 - h as i32 - lift;
    PhysicalRect {
        x,
        y,
        width: w,
        height: h,
    }
}

/// Tooltip text of an item; `None` for items that show no tooltip. Source language pt-BR.
pub fn tooltip_text(item: &DockItem, audio: Option<AudioState>) -> Option<String> {
    Some(match item {
        DockItem::Start => "Iniciar".into(),
        DockItem::Search => "Pesquisar".into(),
        DockItem::TaskView => "Visão de Tarefas".into(),
        DockItem::Settings => "Configurações da Dock".into(),
        DockItem::RecycleBin { full: true } => "Lixeira".into(),
        DockItem::RecycleBin { full: false } => "Lixeira (vazia)".into(),
        DockItem::App(a) => a.display_name.clone(),
        DockItem::SystemControl(kind) => match kind {
            SystemControlKind::Volume => match audio {
                Some(a) if a.muted => "Volume: sem som".into(),
                Some(a) => format!("Volume: {}%", (a.level * 100.0).round() as u32),
                None => "Volume".into(),
            },
            SystemControlKind::Microphone => "Microfone".into(),
            SystemControlKind::Network => "Rede".into(),
            SystemControlKind::Language => "Idioma do teclado".into(),
            SystemControlKind::Battery => "Bateria".into(),
            SystemControlKind::TrayOverflow => "Mostrar ícones ocultos".into(),
        },
        DockItem::ShowDesktop => "Mostrar área de trabalho".into(),
        DockItem::Minimized { name, .. } => format!("{name} (minimizada)"),
        DockItem::Divider | DockItem::Clock => return None,
    })
}

/// What a left click on an app item does (taskbar semantics).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClickAction {
    Launch,
    Minimize(WindowId),
    Restore(WindowId),
    Focus(WindowId),
}

/// `windows`: the item's windows in first-seen order with their minimized flag;
/// `foreground`: the one in front right now, read at click time.
/// Not running → launch; the only window in front → minimize; one of several in front → next
/// (cycle); in the background → the most recent visible one; all minimized → restore.
pub fn click_action(windows: &[(WindowId, bool)], foreground: Option<WindowId>) -> ClickAction {
    let Some(last) = windows.last() else {
        return ClickAction::Launch;
    };
    if let Some(pos) = foreground.and_then(|f| windows.iter().position(|w| w.0 == f)) {
        return if windows.len() == 1 {
            ClickAction::Minimize(windows[0].0)
        } else {
            ClickAction::Focus(windows[(pos + 1) % windows.len()].0)
        };
    }
    match windows.iter().rev().find(|w| !w.1) {
        Some(w) => ClickAction::Focus(w.0),
        None => ClickAction::Restore(last.0),
    }
}

/// What a Dock context menu entry does.
#[derive(Debug, Clone, PartialEq)]
pub enum MenuAction {
    Pin(PinnedApp),
    Unpin(AppId),
    /// Starts the app (also a new instance when it is running).
    Launch(AppId),
    Show(AppId),
    /// One window of the window list (also "Restaurar" on a minimized window).
    FocusWindow(WindowId),
    /// Graceful close request to one window.
    CloseWindow(WindowId),
    Minimize(AppId),
    /// "Sair": a graceful close request to every window of the app (RF-008).
    Close(AppId),
    /// Per-user sign-in entry for this exe ("Abrir ao iniciar"), set to `enabled`.
    SetOpenAtLogin {
        exe: PathBuf,
        enabled: bool,
    },
    ShowInExplorer(PathBuf),
    /// Shift held: asks before `ForceQuit`.
    ConfirmForceQuit(AppId),
    ForceQuit(AppId),
    Cancel,
    MoveLeft(AppId),
    MoveRight(AppId),
    OpenRecycleBin,
    EmptyRecycleBin,
    /// Windows' own sound, Bluetooth and network UI (control chip menu).
    System(SystemSurface),
    DockOptions,
}

/// One menu line: label, enabled, checked, action. `None` = separator.
pub type MenuLine = Option<(String, bool, bool, MenuAction)>;

/// Facts about the clicked app the menu depends on.
#[derive(Debug, Clone, Default)]
pub struct AppMenuFacts {
    /// Index in the pinned list and its length, when pinned.
    pub pinned: Option<(usize, usize)>,
    /// Open windows in first-seen order, with their titles (personal data: never logged).
    pub windows: Vec<(WindowId, String)>,
    /// Pin built from the running app, offered when it is not pinned.
    pub pin: Option<PinnedApp>,
    /// File behind the app ("Mostrar no Explorer"); `None` for packaged apps.
    pub file: Option<PathBuf>,
    /// Whether the exe starts at sign-in; `None` hides the entry (not an exe, or unreadable).
    pub open_at_login: Option<bool>,
    /// Shift was held when the menu opened: offer "Forçar saída…".
    pub force: bool,
}

fn line(label: impl Into<String>, enabled: bool, action: MenuAction) -> MenuLine {
    Some((label.into(), enabled, false, action))
}

/// Window title as a menu label: `&` would be a mnemonic, long titles are cut.
fn window_label(title: &str, fallback: &str) -> String {
    const MAX: usize = 48;
    let t = title.trim();
    let t = if t.is_empty() { fallback } else { t };
    let mut out: String = t.chars().take(MAX).collect();
    if t.chars().count() > MAX {
        out.push('…');
    }
    out.replace('&', "&&")
}

/// Context menu of an item (right click). Source language pt-BR.
pub fn context_menu(item: &DockItem, facts: &AppMenuFacts) -> Vec<MenuLine> {
    let mut out = Vec::new();
    match item {
        DockItem::App(app) => {
            let id = &app.app_id;
            let running = !facts.windows.is_empty();
            let windows: Vec<MenuLine> = facts
                .windows
                .iter()
                .map(|(w, title)| {
                    line(
                        window_label(title, &app.display_name),
                        true,
                        MenuAction::FocusWindow(*w),
                    )
                })
                .collect();
            let mut open = vec![line(
                if running { "Nova janela" } else { "Abrir" },
                true,
                MenuAction::Launch(id.clone()),
            )];
            if running {
                open.push(line("Mostrar janela", true, MenuAction::Show(id.clone())));
                open.push(line("Minimizar", true, MenuAction::Minimize(id.clone())));
            }
            let mut options = match (facts.pinned, &facts.pin) {
                (Some((i, len)), _) => vec![
                    line("Remover da Dock", true, MenuAction::Unpin(id.clone())),
                    line(
                        "Mover para a esquerda",
                        i > 0,
                        MenuAction::MoveLeft(id.clone()),
                    ),
                    line(
                        "Mover para a direita",
                        i + 1 < len,
                        MenuAction::MoveRight(id.clone()),
                    ),
                ],
                (None, Some(pin)) => {
                    vec![line("Manter na Dock", true, MenuAction::Pin(pin.clone()))]
                }
                (None, None) => Vec::new(),
            };
            if let (Some(on), Some(exe)) = (facts.open_at_login, &facts.file) {
                options.push(Some((
                    "Abrir ao iniciar".into(),
                    true,
                    on,
                    MenuAction::SetOpenAtLogin {
                        exe: exe.clone(),
                        enabled: !on,
                    },
                )));
            }
            if let Some(file) = &facts.file {
                options.push(line(
                    "Mostrar no Explorer",
                    true,
                    MenuAction::ShowInExplorer(file.clone()),
                ));
            }
            let mut quit = Vec::new();
            if running {
                quit.push(line("Sair", true, MenuAction::Close(id.clone())));
                if facts.force {
                    quit.push(line(
                        "Forçar saída…",
                        true,
                        MenuAction::ConfirmForceQuit(id.clone()),
                    ));
                }
            }
            for section in [windows, open, options, quit] {
                if !section.is_empty() {
                    out.extend(section);
                    out.push(None);
                }
            }
        }
        DockItem::Minimized { window, .. } => {
            out.push(line("Restaurar", true, MenuAction::FocusWindow(*window)));
            out.push(line("Fechar", true, MenuAction::CloseWindow(*window)));
            out.push(None);
        }
        DockItem::RecycleBin { full } => {
            out.push(line("Abrir", true, MenuAction::OpenRecycleBin));
            out.push(line("Esvaziar Lixeira", *full, MenuAction::EmptyRecycleBin));
            out.push(None);
        }
        DockItem::SystemControl(_) => {
            for (label, surface) in [
                ("Dispositivos de saída", SystemSurface::SoundOutput),
                ("Mixer de volume", SystemSurface::VolumeMixer),
                ("Bluetooth", SystemSurface::Bluetooth),
                ("Configurações de som", SystemSurface::SoundSettings),
                ("Rede e Internet", SystemSurface::NetworkSettings),
            ] {
                out.push(line(label, true, MenuAction::System(surface)));
            }
            out.push(None);
        }
        _ => {}
    }
    out.push(line("Opções da Dock…", true, MenuAction::DockOptions));
    out
}

/// Second step of "Forçar saída…": the kill only runs from this menu.
pub fn force_quit_confirm(app_id: &AppId, name: &str) -> Vec<MenuLine> {
    vec![
        line(
            format!("Forçar saída de {}?", window_label(name, "")),
            false,
            MenuAction::Cancel,
        ),
        None,
        line("Forçar saída", true, MenuAction::ForceQuit(app_id.clone())),
        line("Cancelar", true, MenuAction::Cancel),
    ]
}

/// File behind an app for Explorer and sign-in: its exe-path identity, else the pin's target,
/// else its window's exe. `None` for packaged apps (AppUserModelID), which have no such file.
pub fn app_file(
    app_id: &AppId,
    target: Option<&LaunchTarget>,
    exe: Option<&AppId>,
) -> Option<PathBuf> {
    let s = app_id.as_str();
    if is_path(s) {
        return Some(s.into());
    }
    if s.contains('!') {
        return None;
    }
    match target {
        Some(LaunchTarget::Executable { path, .. }) | Some(LaunchTarget::Shortcut { path }) => {
            Some(path.clone())
        }
        _ => exe.map(|e| e.as_str().into()),
    }
}

pub fn is_exe(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
}

fn is_path(s: &str) -> bool {
    s.as_bytes().get(1) == Some(&b':') || s.starts_with("\\\\")
}

/// Target that opens dropped files with an app: a shortcut whose identity is its exe is opened
/// through the exe, because the shell ignores parameters on a document such as a `.lnk`.
pub fn open_with_target(app_id: &AppId, target: LaunchTarget) -> LaunchTarget {
    match target {
        LaunchTarget::Shortcut { .. }
            if is_exe(Path::new(app_id.as_str())) && is_path(app_id.as_str()) =>
        {
            LaunchTarget::Executable {
                path: app_id.as_str().into(),
                args: Vec::new(),
            }
        }
        t => t,
    }
}

/// Pin for a running, unpinned app: keeps its identity (so its windows stay grouped) and
/// launches through the exe unless the id is a packaged AppUserModelID.
pub fn pin_for_running(app_id: &AppId, name: &str, exe: Option<&AppId>) -> PinnedApp {
    let s = app_id.as_str();
    let target = match (is_path(s), exe) {
        (true, _) => LaunchTarget::Executable {
            path: s.into(),
            args: Vec::new(),
        },
        (false, Some(exe)) if !s.contains('!') => LaunchTarget::Executable {
            path: exe.as_str().into(),
            args: Vec::new(),
        },
        _ => LaunchTarget::AppUserModelId { id: s.to_owned() },
    };
    PinnedApp {
        app_id: app_id.clone(),
        display_name: name.to_owned(),
        target,
    }
}

/// How long the volume HUD stays after the last change, and its fade.
pub const HUD_VISIBLE: Duration = Duration::from_millis(1400);
pub const HUD_FADE: Duration = Duration::from_millis(150);

/// HUD opacity `since_show` after it appeared and `since_hide` after the hide timer fired;
/// `None` once it is gone. Reduced motion: no fade, it appears and disappears at once.
pub fn hud_opacity(
    since_show: Duration,
    since_hide: Option<Duration>,
    reduced_motion: bool,
) -> Option<f32> {
    if reduced_motion {
        return since_hide.is_none().then_some(1.0);
    }
    let f = HUD_FADE.as_secs_f32();
    let fade_in = (since_show.as_secs_f32() / f).min(1.0);
    match since_hide {
        None => Some(fade_in),
        Some(h) if h >= HUD_FADE => None,
        Some(h) => Some(fade_in.min(1.0 - h.as_secs_f32() / f)),
    }
}

/// RGBA buffer with nothing visible (every alpha 0): a failed icon conversion.
pub fn fully_transparent(rgba: &[u8]) -> bool {
    rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 0)
}

/// First icon source that loads and shows something. An all-transparent icon counts as
/// missing, so the next source (the exe's icon) is tried instead of drawing an empty tile.
pub fn visible_icon<E>(
    sources: impl IntoIterator<Item = Result<RgbaImage, E>>,
) -> Option<RgbaImage> {
    sources
        .into_iter()
        .filter_map(Result::ok)
        .find(|i| !fully_transparent(i.pixels()))
}

/// New master volume after `delta` wheel units (120 per notch), 2% per notch.
pub fn wheel_volume(level: f32, delta: i32) -> f32 {
    (level + delta as f32 / 120.0 * 0.02).clamp(0.0, 1.0)
}

/// Whole wheel notches in `acc + delta` (120 units each); the remainder stays in `acc`, so a
/// precision touchpad's small deltas add up instead of each one switching windows.
pub fn wheel_notches(acc: &mut i32, delta: i32) -> i32 {
    *acc = acc.saturating_add(delta);
    let n = *acc / 120;
    *acc %= 120;
    n
}

/// "Roda sobre um app": the window to bring forward after `notches` (negative = wheel down =
/// next). Counts from the app's window in front, or from before the first one. `None` with
/// fewer than two windows.
pub fn wheel_window(
    windows: &[WindowId],
    foreground: Option<WindowId>,
    notches: i32,
) -> Option<WindowId> {
    let n = i64::try_from(windows.len()).ok().filter(|&n| n >= 2)?;
    let from = foreground
        .and_then(|f| windows.iter().position(|w| *w == f))
        .map_or(-1, |i| i as i64);
    let steps = -i64::from(notches);
    let from = if from < 0 && steps < 0 { 0 } else { from };
    windows.get((from + steps).rem_euclid(n) as usize).copied()
}

/// Premultiplied BGRA → straight RGBA (Control Center preview).
pub fn bgra_premul_to_rgba(bgra: &[u8]) -> Vec<u8> {
    let unmul = |c: u8, a: u8| {
        if a == 0 {
            0
        } else {
            ((u32::from(c) * 255 + u32::from(a) / 2) / u32::from(a)).min(255) as u8
        }
    };
    bgra.as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| {
            [
                unmul(p[2], p[3]),
                unmul(p[1], p[3]),
                unmul(p[0], p[3]),
                p[3],
            ]
        })
        .collect()
}

const EXPLORER_AUMID: &str = "Microsoft.Windows.Explorer";

/// PRELIMINARY first-run pins (list to be confirmed by the maintainer): File Explorer, then
/// Microsoft Edge, Settings and Notepad when the catalog has them. Matched by identity, not
/// by the localized display name.
pub fn default_pins(catalog: &[CatalogEntry], windir: &Path) -> Vec<PinnedApp> {
    let explorer_name = catalog
        .iter()
        .find(|e| e.app_id.as_str() == EXPLORER_AUMID)
        .map_or("Explorador de Arquivos", |e| e.name.as_str());
    // AUMID identity plus the exe target: matches Explorer windows reported either way.
    let mut pins = vec![PinnedApp {
        app_id: AppId::from_app_user_model_id(EXPLORER_AUMID),
        display_name: explorer_name.to_owned(),
        target: LaunchTarget::Executable {
            path: windir.join("explorer.exe"),
            args: Vec::new(),
        },
    }];
    let wanted: [fn(&str) -> bool; 3] = [
        |id| id.eq_ignore_ascii_case("MSEdge") || id.ends_with("\\msedge.exe"),
        |id| id.starts_with("windows.immersivecontrolpanel_"),
        |id| id.starts_with("microsoft.windowsnotepad_") || id.ends_with("\\notepad.exe"),
    ];
    for is_wanted in wanted {
        if let Some(e) = catalog
            .iter()
            .find(|e| is_wanted(&e.app_id.as_str().to_lowercase()))
        {
            pins.push(PinnedApp {
                app_id: e.app_id.clone(),
                display_name: e.name.clone(),
                target: e.target.clone(),
            });
        }
    }
    pins
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::magnify::{Layout, Magnifier, MagnifyParams};
    use crate::core::drag::{DragTarget, DragZones, drag_target};
    use crate::core::{Capabilities, DockState};
    use crate::presentation::dock_painter::{
        DockScene, HitTarget, hit_test, item_specs, preferred_size,
    };

    fn entry(name: &str, id: &str, target: LaunchTarget) -> CatalogEntry {
        CatalogEntry {
            name: name.into(),
            target,
            app_id: AppId::from_app_user_model_id(id),
        }
    }

    #[test]
    fn default_pins_pick_by_identity_in_order() {
        let aumid = |id: &str| LaunchTarget::AppUserModelId { id: id.into() };
        let catalog = vec![
            entry(
                "Bloco de notas",
                "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App",
                aumid("n"),
            ),
            entry(
                "Configuração do Sistema",
                r"c:\windows\system32\msconfig.exe",
                aumid("m"),
            ),
            entry(
                "Configurações",
                "windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel",
                aumid("s"),
            ),
            entry(
                "Explorador de Arquivos",
                "Microsoft.Windows.Explorer",
                aumid("e"),
            ),
            entry("Microsoft Edge", "MSEdge", aumid("MSEdge")),
        ];
        let pins = default_pins(&catalog, Path::new(r"C:\Windows"));
        let names: Vec<&str> = pins.iter().map(|p| p.display_name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Explorador de Arquivos",
                "Microsoft Edge",
                "Configurações",
                "Bloco de notas"
            ]
        );
        assert!(
            matches!(&pins[0].target, LaunchTarget::Executable { path, .. }
            if *path == Path::new(r"C:\Windows").join("explorer.exe"))
        );
        // Explorer window reported by exe path still belongs to the pin.
        let explorer_window = crate::core::WindowInfo {
            id: crate::core::WindowId(1),
            app_id: AppId::from_executable_path(r"C:\Windows\explorer.exe"),
            title: String::new(),
            is_minimized: false,
            is_foreground: false,
            exe: None,
        };
        assert!(pins[0].owns(&explorer_window));

        let only_explorer = default_pins(&[], Path::new(r"C:\Windows"));
        assert_eq!(only_explorer.len(), 1);
        assert_eq!(only_explorer[0].display_name, "Explorador de Arquivos");
    }

    #[test]
    fn pointer_maps_to_the_item_the_painter_hits() {
        let cfg = Config::default();
        let tokens = tokens_for(&cfg, false);
        let items = DockState::new(Vec::new(), &Capabilities::none("t")).items();
        for scale in [1.0f32, 1.5, 2.0] {
            let mut mag = Magnifier::new(MagnifyParams::for_icon_size(tokens.metrics.icon_size));
            mag.set_items(&item_specs(&items, &tokens), tokens.metrics.icon_spacing);
            let mut scene = DockScene::new(items.clone(), tokens.clone(), scale);
            scene.rest = mag.rest_layout().clone();
            let (w, _) = preferred_size(&scene);
            // Center of item 1 (Search) in DIP, mapped to frame px and back.
            let rest = mag.rest_layout();
            let center_dip = rest.item_x[1] + rest.item_size[1] / 2.0;
            let origin = w as f32 / 2.0 - rest.total_width * scale / 2.0;
            let x_px = origin + center_dip * scale;
            let back = pointer_to_dip(x_px, w, rest.total_width, scale);
            assert!((back - center_dip).abs() < 0.01, "scale {scale}");
            assert_eq!(mag.hit_test(back), Some(1));
            let row_y = (tokens.headroom() + tokens.metrics.dock_height / 2.0) * scale;
            assert_eq!(hit_test(&scene, x_px, row_y), Some(HitTarget::Item(1)));
        }
    }

    #[test]
    fn frame_sits_on_the_work_area_bottom() {
        let work = PhysicalRect {
            x: -1920,
            y: 0,
            width: 1920,
            height: 1040,
        };
        let b = frame_bounds(work, 800, 150, 10.0, 6.0, 1.5);
        assert_eq!(b.x, -1920 + 560);
        assert_eq!(b.y + 150, 1040 - 6);
        assert_eq!((b.width, b.height), (800, 150));
    }

    #[test]
    fn stamp_depends_on_theme_and_file() {
        let dark = icon_stamp(Some((10, 20)), icons::TileTheme::Dark);
        assert_ne!(dark, icon_stamp(Some((10, 20)), icons::TileTheme::Light));
        assert_ne!(dark, icon_stamp(Some((11, 20)), icons::TileTheme::Dark));
        assert_eq!(dark, icon_stamp(Some((10, 20)), icons::TileTheme::Dark));
    }

    #[test]
    fn click_decision_follows_the_taskbar() {
        let (a, b, c) = (WindowId(1), WindowId(2), WindowId(3));
        assert_eq!(click_action(&[], None), ClickAction::Launch);
        assert_eq!(
            click_action(&[(a, false)], Some(a)),
            ClickAction::Minimize(a)
        );
        assert_eq!(click_action(&[(a, true)], None), ClickAction::Restore(a));
        assert_eq!(
            click_action(&[(a, false)], Some(WindowId(9))),
            ClickAction::Focus(a)
        );
        assert_eq!(
            click_action(&[(a, false), (b, false), (c, true)], Some(b)),
            ClickAction::Focus(c),
            "several windows in front: cycle to the next"
        );
        assert_eq!(
            click_action(&[(a, false), (b, false)], Some(b)),
            ClickAction::Focus(a),
            "cycle wraps"
        );
        assert_eq!(
            click_action(&[(a, false), (b, true)], None),
            ClickAction::Focus(a),
            "background: most recent visible"
        );
        assert_eq!(
            click_action(&[(a, true), (b, true)], None),
            ClickAction::Restore(b)
        );
    }

    fn app_item(name: &str, windows: usize) -> DockItem {
        DockItem::App(crate::core::AppItem {
            app_id: AppId::from_executable_path(&format!("c:\\a\\{name}.exe")),
            display_name: name.into(),
            pinned: false,
            running: windows > 0,
            windows: (0..windows as u64).map(WindowId).collect(),
            attention: false,
        })
    }

    fn labels(lines: &[MenuLine]) -> Vec<(String, bool)> {
        lines
            .iter()
            .map(|l| match l {
                Some((t, e, _, _)) => (t.clone(), *e),
                None => ("-".into(), true),
            })
            .collect()
    }

    #[test]
    fn context_menu_model() {
        let pinned_idle = context_menu(
            &app_item("x", 0),
            &AppMenuFacts {
                pinned: Some((0, 2)),
                ..AppMenuFacts::default()
            },
        );
        let l = |v: &[(&str, bool)]| -> Vec<(String, bool)> {
            v.iter().map(|(t, e)| ((*t).to_owned(), *e)).collect()
        };
        assert_eq!(
            labels(&pinned_idle),
            l(&[
                ("Abrir", true),
                ("-", true),
                ("Remover da Dock", true),
                ("Mover para a esquerda", false),
                ("Mover para a direita", true),
                ("-", true),
                ("Opções da Dock…", true),
            ])
        );
        let pin = pin_for_running(&AppId::from_executable_path("c:\\a\\y.exe"), "Y", None);
        let running = context_menu(
            &app_item("y", 2),
            &AppMenuFacts {
                pinned: None,
                windows: vec![
                    (WindowId(0), "Doc & notas".into()),
                    (WindowId(1), " ".into()),
                ],
                pin: Some(pin.clone()),
                file: Some("c:\\a\\y.exe".into()),
                open_at_login: Some(true),
                force: false,
            },
        );
        assert_eq!(
            labels(&running),
            l(&[
                ("Doc && notas", true),
                ("y", true),
                ("-", true),
                ("Nova janela", true),
                ("Mostrar janela", true),
                ("Minimizar", true),
                ("-", true),
                ("Manter na Dock", true),
                ("Abrir ao iniciar", true),
                ("Mostrar no Explorer", true),
                ("-", true),
                ("Sair", true),
                ("-", true),
                ("Opções da Dock…", true),
            ])
        );
        assert!(matches!(
            &running[1],
            Some((_, _, _, MenuAction::FocusWindow(WindowId(1))))
        ));
        assert!(matches!(&running[7], Some((_, _, _, MenuAction::Pin(p))) if *p == pin));
        assert!(matches!(
            &running[8],
            Some((
                _,
                _,
                true,
                MenuAction::SetOpenAtLogin { enabled: false, .. }
            ))
        ));
        assert!(matches!(
            &running[11],
            Some((_, _, _, MenuAction::Close(_)))
        ));
        // Shift held: force quit appears after "Sair" and only asks first.
        let forced = context_menu(
            &app_item("y", 1),
            &AppMenuFacts {
                windows: vec![(WindowId(0), "t".into())],
                force: true,
                ..AppMenuFacts::default()
            },
        );
        let i = forced
            .iter()
            .position(|l| matches!(l, Some((_, _, _, MenuAction::ConfirmForceQuit(_)))))
            .unwrap();
        assert!(matches!(&forced[i - 1], Some((t, _, _, MenuAction::Close(_))) if t == "Sair"));
        let confirm = force_quit_confirm(&AppId::from_executable_path("c:\\a\\y.exe"), "Y");
        assert_eq!(confirm.len(), 4);
        assert!(matches!(
            &confirm[0],
            Some((_, false, _, MenuAction::Cancel))
        ));
        assert!(matches!(
            &confirm[2],
            Some((_, true, _, MenuAction::ForceQuit(_)))
        ));
        // Not running: no quit entries, no force quit even with Shift.
        let idle = labels(&context_menu(
            &app_item("z", 0),
            &AppMenuFacts {
                force: true,
                ..AppMenuFacts::default()
            },
        ));
        assert!(
            !idle
                .iter()
                .any(|(t, _)| t == "Sair" || t.starts_with("Forçar"))
        );
        let bin = context_menu(
            &DockItem::RecycleBin { full: false },
            &AppMenuFacts::default(),
        );
        assert_eq!(
            labels(&bin),
            l(&[
                ("Abrir", true),
                ("Esvaziar Lixeira", false),
                ("-", true),
                ("Opções da Dock…", true)
            ])
        );
        let min = context_menu(
            &DockItem::Minimized {
                window: WindowId(7),
                app_id: AppId::from_executable_path("c:\\a\\m.exe"),
                name: "M".into(),
            },
            &AppMenuFacts::default(),
        );
        assert_eq!(
            labels(&min),
            l(&[
                ("Restaurar", true),
                ("Fechar", true),
                ("-", true),
                ("Opções da Dock…", true)
            ])
        );
        assert!(matches!(
            &min[1],
            Some((_, _, _, MenuAction::CloseWindow(WindowId(7))))
        ));
        assert_eq!(
            labels(&context_menu(&DockItem::Clock, &AppMenuFacts::default())),
            l(&[("Opções da Dock…", true)])
        );
        let chip = context_menu(
            &DockItem::SystemControl(SystemControlKind::Volume),
            &AppMenuFacts::default(),
        );
        assert_eq!(
            labels(&chip),
            l(&[
                ("Dispositivos de saída", true),
                ("Mixer de volume", true),
                ("Bluetooth", true),
                ("Configurações de som", true),
                ("Rede e Internet", true),
                ("-", true),
                ("Opções da Dock…", true)
            ])
        );
        assert!(matches!(
            chip[0],
            Some((_, _, _, MenuAction::System(SystemSurface::SoundOutput)))
        ));
    }

    #[test]
    fn app_file_and_open_with_targets() {
        let exe = AppId::from_executable_path("C:\\Apps\\Foo.exe");
        assert_eq!(app_file(&exe, None, None), Some("c:\\apps\\foo.exe".into()));
        let pkg = AppId::from_app_user_model_id("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App");
        assert_eq!(app_file(&pkg, None, Some(&exe)), None, "packaged: no file");
        let named = AppId::from_app_user_model_id("Some.App");
        let lnk = LaunchTarget::Shortcut {
            path: "C:\\x\\Foo.lnk".into(),
        };
        assert_eq!(
            app_file(&named, Some(&lnk), None),
            Some("C:\\x\\Foo.lnk".into())
        );
        assert!(is_exe(Path::new("c:\\a\\b.EXE")));
        assert!(!is_exe(Path::new("c:\\a\\b.lnk")));
        // A pinned shortcut whose identity is its exe opens files through the exe.
        assert_eq!(
            open_with_target(&exe, lnk.clone()),
            LaunchTarget::Executable {
                path: "c:\\apps\\foo.exe".into(),
                args: Vec::new()
            }
        );
        let unresolved = AppId::from_executable_path("C:\\x\\Foo.lnk");
        assert_eq!(open_with_target(&unresolved, lnk.clone()), lnk);
        assert_eq!(window_label("", "App"), "App");
        assert_eq!(window_label(&"x".repeat(60), "App").chars().count(), 49);
    }

    #[test]
    fn running_pins_keep_identity_and_pick_a_launchable_target() {
        let exe = AppId::from_executable_path("C:\\Apps\\Foo.exe");
        let by_path = pin_for_running(&exe, "Foo", None);
        assert!(matches!(by_path.target, LaunchTarget::Executable { .. }));
        let aumid = AppId::from_app_user_model_id("Contoso.Foo.Profile1");
        let p = pin_for_running(&aumid, "Foo", Some(&exe));
        assert_eq!(p.app_id, aumid);
        assert!(
            matches!(p.target, LaunchTarget::Executable { ref path, .. } if path.to_string_lossy() == exe.as_str())
        );
        let pkg = AppId::from_app_user_model_id("Contoso.Foo_abc!App");
        assert!(matches!(
            pin_for_running(&pkg, "Foo", Some(&exe)).target,
            LaunchTarget::AppUserModelId { .. }
        ));
    }

    #[test]
    fn hud_timing() {
        let ms = Duration::from_millis;
        assert_eq!(hud_opacity(ms(0), None, false), Some(0.0));
        assert_eq!(hud_opacity(HUD_FADE, None, false), Some(1.0));
        assert_eq!(
            hud_opacity(ms(5000), None, false),
            Some(1.0),
            "stays until hidden"
        );
        let mid = hud_opacity(ms(5000), Some(ms(75)), false).unwrap();
        assert!((mid - 0.5).abs() < 0.01);
        assert_eq!(hud_opacity(ms(5000), Some(HUD_FADE), false), None);
        assert_eq!(hud_opacity(ms(0), None, true), Some(1.0));
        assert_eq!(hud_opacity(ms(0), Some(ms(0)), true), None);
        assert!(HUD_VISIBLE > HUD_FADE * 2);
    }

    /// Dock of the bug report: Start, Search, four pins, two running apps, Lixeira.
    fn drag_dock() -> (DockState, DockTokens) {
        let pin = |n: &str| PinnedApp {
            app_id: AppId::from_executable_path(&format!(r"c:\apps\{n}.exe")),
            display_name: n.into(),
            target: LaunchTarget::Executable {
                path: format!(r"c:\apps\{n}.exe").into(),
                args: Vec::new(),
            },
        };
        let mut s = DockState::new(
            ["explorer", "edge", "settings", "notepad"]
                .iter()
                .map(|n| pin(n))
                .collect(),
            &Capabilities::none("t"),
        );
        s.set_system_items(true, true, false, true, true);
        for (id, n) in [(1, "chrome"), (2, "terminal")] {
            s.apply(&crate::core::PlatformEvent::WindowCreated(
                crate::core::WindowInfo {
                    id: WindowId(id),
                    app_id: AppId::from_executable_path(&format!(r"c:\apps\{n}.exe")),
                    title: String::new(),
                    is_minimized: false,
                    is_foreground: false,
                    exe: None,
                },
            ));
        }
        s.apply(&crate::core::PlatformEvent::RecycleBinChanged { full: false });
        (s, tokens_for(&Config::default(), false))
    }

    fn app_of(name: &str) -> AppId {
        AppId::from_executable_path(&format!(r"c:\apps\{name}.exe"))
    }

    /// Magnified layout with the pointer at `x` (DIP), settled.
    fn magnified(items: &[DockItem], t: &DockTokens, x: f32) -> Layout {
        let mut mag = Magnifier::new(MagnifyParams::for_icon_size(t.metrics.icon_size));
        mag.set_items(&item_specs(items, t), t.metrics.icon_spacing);
        mag.set_pointer(Some(x));
        for _ in 0..200 {
            mag.tick(Duration::from_millis(16));
        }
        mag.layout(mag.rest_layout().total_width + t.magnify_room())
    }

    /// Moves the pointer from `from_x` to `to_x` in 3 DIP steps the way `App::drag_to` does:
    /// a pinned app reorders live; the result is the release target.
    fn sweep(s: &mut DockState, t: &DockTokens, id: &AppId, from_x: f32, to_x: f32) -> DragTarget {
        let steps = ((to_x - from_x).abs() / 3.0).ceil().max(1.0) as usize;
        let mut target = DragTarget::Stay;
        for k in 0..=steps {
            let x = from_x + (to_x - from_x) * k as f32 / steps as f32;
            let items = s.items();
            let l = magnified(&items, t, x);
            let z = DragZones::new(
                &items,
                &l.item_x,
                &l.item_size,
                t.metrics.icon_spacing,
                Some(id),
            );
            let pinned = s.pinned_index(id);
            target = drag_target(x, false, pinned.is_some(), &z);
            if let (Some(from), DragTarget::Pin(to)) = (pinned, target)
                && from != to
            {
                assert!(s.reorder(from, to));
            }
        }
        target
    }

    fn rest_center(s: &DockState, t: &DockTokens, id: &AppId) -> f32 {
        let items = s.items();
        let i = items
            .iter()
            .position(|it| matches!(it, DockItem::App(a) if &a.app_id == id))
            .unwrap();
        let mut mag = Magnifier::new(MagnifyParams::for_icon_size(t.metrics.icon_size));
        mag.set_items(&item_specs(&items, t), t.metrics.icon_spacing);
        let r = mag.rest_layout();
        r.item_x[i] + r.item_size[i] / 2.0
    }

    #[test]
    fn blank_icons_are_detected() {
        assert!(fully_transparent(&[9, 9, 9, 0, 1, 2, 3, 0]));
        assert!(!fully_transparent(&[0, 0, 0, 0, 0, 0, 0, 1]));
    }

    #[test]
    fn blank_icon_falls_back_to_the_next_source() {
        let img = |a: u8| RgbaImage::new(1, 1, vec![1, 2, 3, a]).unwrap();
        let exe = img(255);
        let got = visible_icon([Ok::<_, ()>(img(0)), Err(()), Ok(exe.clone())]);
        assert_eq!(got, Some(exe));
        assert_eq!(visible_icon([Ok::<_, ()>(img(0)), Err(())]), None);
    }

    #[test]
    fn every_pin_drags_to_every_slot_both_ways() {
        let names = ["explorer", "edge", "settings", "notepad"];
        for from in 0..names.len() {
            for to in 0..names.len() {
                let (mut s, t) = drag_dock();
                let id = app_of(names[from]);
                let dest = rest_center(&s, &t, &app_of(names[to]));
                let start = rest_center(&s, &t, &id);
                // Overshoot a little past the destination centre, as a hand does.
                let overshoot = if to > from { 6.0 } else { -6.0 };
                let end = if to == from { start } else { dest + overshoot };
                let target = sweep(&mut s, &t, &id, start, end);
                assert_eq!(target, DragTarget::Pin(to), "{} -> slot {to}", names[from]);
                assert_eq!(
                    s.pinned_index(&id),
                    Some(to),
                    "{} -> slot {to}",
                    names[from]
                );
            }
        }
    }

    #[test]
    fn system_items_stay_first_and_far_drops_clamp() {
        let (mut s, t) = drag_dock();
        let id = app_of("notepad");
        let start = rest_center(&s, &t, &id);
        assert_eq!(sweep(&mut s, &t, &id, start, 0.0), DragTarget::Pin(0));
        let items = s.items();
        assert_eq!(
            (&items[0], &items[1]),
            (&DockItem::Start, &DockItem::Search)
        );
        assert_eq!(s.pinned_index(&id), Some(0));

        // Past the running apps (but not on the Lixeira): last pin.
        let chrome = rest_center(&s, &t, &app_of("terminal"));
        assert_eq!(sweep(&mut s, &t, &id, 0.0, chrome), DragTarget::Pin(3));
        assert_eq!(s.pinned_index(&id), Some(3));
    }

    #[test]
    fn running_app_pins_only_inside_the_pinned_zone() {
        let (s, t) = drag_dock();
        let chrome = app_of("chrome");
        let items = s.items();
        let rest = |x| {
            let l = magnified(&items, &t, x);
            DragZones::new(
                &items,
                &l.item_x,
                &l.item_size,
                t.metrics.icon_spacing,
                Some(&chrome),
            )
        };
        let start = rest_center(&s, &t, &chrome);
        let terminal = rest_center(&s, &t, &app_of("terminal"));
        // Within the running zone: snaps back (launch order).
        assert_eq!(
            drag_target(terminal, false, false, &rest(terminal)),
            DragTarget::Stay
        );
        assert_eq!(
            drag_target(start, false, false, &rest(start)),
            DragTarget::Stay
        );
        // Over Edge's right half: pinned after Edge (index 2).
        let edge = rest_center(&s, &t, &app_of("edge"));
        assert_eq!(
            drag_target(edge + 4.0, false, false, &rest(edge + 4.0)),
            DragTarget::Pin(2)
        );
        // Over Start: first pin, never before Start/Search.
        assert_eq!(
            drag_target(1.0, false, false, &rest(1.0)),
            DragTarget::Pin(0)
        );
        // Up and out or onto the Lixeira: an unpinned app has nothing to unpin.
        assert_eq!(
            drag_target(edge, true, false, &rest(edge)),
            DragTarget::Stay
        );
    }

    #[test]
    fn lixeira_and_leaving_unpin_a_pin() {
        let (s, t) = drag_dock();
        let edge = app_of("edge");
        let items = s.items();
        let lay = magnified(&items, &t, 0.0);
        let bin = items
            .iter()
            .position(|it| matches!(it, DockItem::RecycleBin { .. }))
            .unwrap();
        let over_bin = lay.item_x[bin] + lay.item_size[bin] / 2.0;
        let l = magnified(&items, &t, over_bin);
        let z = DragZones::new(
            &items,
            &l.item_x,
            &l.item_size,
            t.metrics.icon_spacing,
            Some(&edge),
        );
        assert_eq!(drag_target(over_bin, false, true, &z), DragTarget::Unpin);
        assert_eq!(drag_target(10.0, true, true, &z), DragTarget::Unpin);
        assert_eq!(z.pins.len(), 3, "the dragged pin is not its own neighbour");
        assert_eq!(z.marker(3), z.pins_end);
    }

    #[test]
    fn wheel_cycles_an_apps_windows() {
        let (a, b, c) = (WindowId(1), WindowId(2), WindowId(3));
        let w = [a, b, c];
        assert_eq!(wheel_window(&w, Some(b), -1), Some(c));
        assert_eq!(wheel_window(&w, Some(c), -1), Some(a));
        assert_eq!(wheel_window(&w, Some(a), 1), Some(c));
        assert_eq!(wheel_window(&w, Some(a), -2), Some(c));
        // None in front (or a window of another app): down starts at the first, up at the last.
        assert_eq!(wheel_window(&w, None, -1), Some(a));
        assert_eq!(wheel_window(&w, Some(WindowId(9)), 1), Some(c));
        assert_eq!(wheel_window(&[a], Some(a), -1), None);
        assert_eq!(wheel_window(&[], None, 1), None);
        let mut acc = 0;
        assert_eq!(wheel_notches(&mut acc, -120), -1);
        assert_eq!(
            (wheel_notches(&mut acc, 40), wheel_notches(&mut acc, 40)),
            (0, 0)
        );
        assert_eq!(wheel_notches(&mut acc, 40), 1);
        assert_eq!(acc, 0);
    }

    #[test]
    fn small_helpers() {
        assert_eq!(wheel_volume(0.5, 120), 0.52);
        assert_eq!(wheel_volume(0.01, -240), 0.0);
        assert_eq!(
            bgra_premul_to_rgba(&[0, 64, 128, 128, 9, 9, 9, 0]),
            [255, 128, 0, 128, 0, 0, 0, 0]
        );
        let audio = AudioState {
            level: 0.42,
            muted: false,
        };
        assert_eq!(
            tooltip_text(
                &DockItem::SystemControl(SystemControlKind::Volume),
                Some(audio)
            )
            .as_deref(),
            Some("Volume: 42%")
        );
        assert_eq!(tooltip_text(&DockItem::Clock, None), None);
        let mut cfg = Config::default();
        cfg.magnification.enabled = false;
        assert_eq!(motion_policy(&cfg, false).magnify, MagnifyMode::Disabled);
        assert_eq!(icon_px(&cfg, 1.0), 44);
        let cfg = Config::default();
        assert_eq!(motion_policy(&cfg, false).magnify, MagnifyMode::Smooth);
        let follow = motion_policy(&cfg, true);
        assert_eq!((follow.magnify, follow.bounce), (MagnifyMode::Snap, false));
        assert_eq!(icon_px(&cfg, 1.5), 106);
        assert_eq!(tile_theme(Theme::System, true), icons::TileTheme::Light);
        assert_eq!(tile_theme(Theme::Dark, true), icons::TileTheme::Dark);
        assert!(!tokens_for(&cfg, true).dark);
        assert!(tokens_for(&cfg, false).dark);
    }
}
