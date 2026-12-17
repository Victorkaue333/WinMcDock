//! Icon pipeline glue: jobs for the icon worker and their results.

use super::{App, post};
use crate::application::view;
use crate::core::{AppId, DockItem, LaunchTarget, RgbaImage, WindowId};
use crate::icons::{self, DEFAULT_MEMORY_LIMIT_BYTES, IconCache, IconKey, NormalizeParams};
use crate::platform::IconSource;
use crate::platform::windows::{WindowsPlatform, icons as icons_win, is_file_path, recycle_bin};
use crate::presentation::dock_painter::recycle_bin_icon_id;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Sender};
use tracing::{debug, error, warn};

impl App {
    pub(super) fn request_icons(&mut self) {
        let Some(tx) = &self.icon_jobs else { return };
        let size_px = view::icon_px(&self.config, self.scene.scale);
        let style = view::icon_style(self.config.icons.style);
        let theme = view::tile_theme(self.config.appearance.theme, self.system_light);
        for item in &self.scene.items {
            if let DockItem::RecycleBin { full } = item {
                let id = recycle_bin_icon_id(*full);
                if self.icons_requested.insert(id.clone()) {
                    let job = IconJob {
                        app_id: id,
                        target: None,
                        fallback_exe: None,
                        window: None,
                        size_px,
                        style,
                        theme,
                        scale: self.scene.scale,
                    };
                    if tx.send(job).is_err() {
                        warn!("icon worker stopped");
                        return;
                    }
                }
                continue;
            }
            let DockItem::App(app) = item else { continue };
            // Once more when the item first has a window: its own icon may differ (profiles).
            let window = app.windows.first().copied();
            let window_key = AppId::from_app_user_model_id(&format!("{}|window", app.app_id));
            let window = window.filter(|_| self.icons_requested.insert(window_key));
            if !self.icons_requested.insert(app.app_id.clone()) && window.is_none() {
                continue;
            }
            let target = self
                .state
                .pinned()
                .iter()
                .find(|p| p.app_id == app.app_id)
                .map(|p| p.target.clone());
            let fallback_exe = self
                .state
                .windows_of(&app.app_id)
                .find_map(|w| w.exe.as_ref())
                .map(|e| PathBuf::from(e.as_str()));
            let job = IconJob {
                app_id: app.app_id.clone(),
                target,
                fallback_exe,
                window,
                size_px,
                style,
                theme,
                scale: self.scene.scale,
            };
            if tx.send(job).is_err() {
                warn!("icon worker stopped");
                return;
            }
        }
    }

    pub(super) fn icon_ready(&mut self, app_id: AppId, image: Arc<RgbaImage>) {
        self.scene.icons.insert(app_id, image);
        if let Some(cc) = &self.cc {
            cc.set_pin_icons(&self.scene.icons);
            // Icons arrive after the style change already drew the preview with the old ones.
            cc.refresh_preview();
        }
        self.kick();
    }
}

pub(super) struct IconJob {
    app_id: AppId,
    target: Option<LaunchTarget>,
    /// Exe of a running window, tried when the AppId/target has no icon (e.g. an AUMID
    /// without a Start menu entry).
    fallback_exe: Option<PathBuf>,
    /// A window of the item: its own relaunch icon (Chrome profile picture) wins when set.
    /// Window jobs post nothing when the window has no such icon.
    window: Option<WindowId>,
    size_px: u32,
    style: icons::IconStyle,
    theme: icons::TileTheme,
    scale: f32,
}

/// File mtime (s) and size of the icon's source, when it is a file.
pub(super) fn file_stamp(job: &IconJob) -> Option<(u64, u64)> {
    let path = match &job.target {
        Some(LaunchTarget::Executable { path, .. } | LaunchTarget::Shortcut { path }) => {
            path.clone()
        }
        _ if is_file_path(job.app_id.as_str()) => PathBuf::from(job.app_id.as_str()),
        _ => return None,
    };
    let meta = std::fs::metadata(path).ok()?;
    let mtime = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    Some((mtime, meta.len()))
}

/// Icon pipeline: `IconSource` → `icons::normalize` → `IconCache` (memory + disk), one job at a
/// time on its own thread; results go back to the UI thread.
pub(super) fn spawn_icon_worker(cache_dir: Option<PathBuf>) -> Option<Sender<IconJob>> {
    let (tx, rx) = mpsc::channel::<IconJob>();
    let spawned = std::thread::Builder::new()
        .name("icons".into())
        .spawn(move || {
            let mut cache = IconCache::new(cache_dir, DEFAULT_MEMORY_LIMIT_BYTES);
            for job in rx {
                // The window's own icon, keyed by its source so two profiles never share it.
                let resource = job.window.and_then(icons_win::window_icon_resource);
                if job.window.is_some() && resource.is_none() {
                    continue;
                }
                let source = match &resource {
                    Some(r) => format!("{}|icon:{r}", job.app_id),
                    None => job.app_id.as_str().to_owned(),
                };
                let key = IconKey::new(&source, job.style, job.size_px, job.scale);
                let stamp = view::icon_stamp(file_stamp(&job), job.theme);
                let params = NormalizeParams {
                    theme: job.theme,
                    ..NormalizeParams::default()
                };
                let made = cache.get_or_insert_with(&key, stamp, || {
                    if let Some(full) = [false, true]
                        .into_iter()
                        .find(|f| recycle_bin_icon_id(*f) == job.app_id)
                    {
                        let raw = recycle_bin::icon(full)?;
                        return Ok(icons::normalize(&raw, job.style, job.size_px, &params));
                    }
                    // The window's own icon when it loads and shows something; else the exe's.
                    if let Some(res) = &resource {
                        match icons_win::icon_from_resource(res, job.size_px) {
                            Ok(raw) if !view::fully_transparent(raw.pixels()) => {
                                return Ok(icons::normalize(&raw, job.style, job.size_px, &params));
                            }
                            Ok(_) => debug!(app = %job.app_id, "window icon blank; exe icon used"),
                            Err(e) => {
                                debug!(error = %e, app = %job.app_id, "window icon failed; exe icon used")
                            }
                        }
                    }
                    let primary = match &job.target {
                        Some(t) => WindowsPlatform.icon_for_target(t, job.size_px),
                        None => WindowsPlatform.icon_for_app(&job.app_id, job.size_px),
                    };
                    let raw = match (primary, &job.fallback_exe) {
                        (Err(_), Some(exe)) => {
                            let target = LaunchTarget::Executable {
                                path: exe.clone(),
                                args: Vec::new(),
                            };
                            WindowsPlatform.icon_for_target(&target, job.size_px)
                        }
                        (r, _) => r,
                    }?;
                    Ok::<_, crate::platform::PlatformError>(icons::normalize(
                        &raw,
                        job.style,
                        job.size_px,
                        &params,
                    ))
                });
                match made {
                    // Never replace an icon with an empty square.
                    Ok(img) if view::fully_transparent(img.pixels()) => {
                        debug!(app = %job.app_id, "blank icon dropped; placeholder kept")
                    }
                    Ok(img) => {
                        let id = job.app_id;
                        post(move |a| a.icon_ready(id, img));
                    }
                    Err(e) => {
                        debug!(error = %e, app = %job.app_id, "icon unavailable; placeholder kept")
                    }
                }
            }
        });
    match spawned {
        Ok(_) => Some(tx),
        Err(e) => {
            error!(error = %e, "icon worker not started; placeholders only");
            None
        }
    }
}
