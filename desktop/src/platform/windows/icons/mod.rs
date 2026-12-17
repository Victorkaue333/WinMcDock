//! `IconSource`: largest raw icon of an app or target, as straight-alpha RGBA.
//!
//! Blocking (Shell + GDI): call from a worker thread, never from the UI thread. COM is
//! initialized per calling thread on first use (`ensure_com`).
//! Main path: `IShellItemImageFactory::GetImage` for exe, lnk and `shell:AppsFolder\<AUMID>`.
//! Fallback, file paths only: `SHGetFileInfoW` + system image list `SHIL_JUMBO`.

use std::ffi::c_void;

use windows::Win32::Foundation::{PROPERTYKEY, SIZE};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits, GetObjectW, HBITMAP, HDC,
};
use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::UI::Controls::{IImageList, ILD_TRANSPARENT};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::Shell::{
    IShellItemImageFactory, SHCreateItemFromParsingName, SHDefExtractIconW, SHFILEINFOW,
    SHGFI_SYSICONINDEX, SHGetFileInfoW, SHGetImageList, SHIL_JUMBO, SIIGBF_BIGGERSIZEOK,
    SIIGBF_ICONONLY,
};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};
use windows::core::{GUID, HSTRING};

use super::WindowsPlatform;
// Re-exported for `probe`, which imports it from here.
use super::ensure_com;
use super::window_manager::hwnd_of;
use super::{is_file_path, os_err};
use crate::core::{AppId, LaunchTarget, RgbaImage, WindowId};
use crate::platform::{IconSource, PlatformError, PlatformResult};

/// Largest side requested from the Shell; the trait's `size_px` is clamped to this.
const MAX_ICON_PX: u32 = 1024;

impl IconSource for WindowsPlatform {
    fn icon_for_app(&self, app_id: &AppId, size_px: u32) -> PlatformResult<RgbaImage> {
        extract(&parsing_name_for_id(app_id.as_str()), size_px)
    }

    fn icon_for_target(&self, target: &LaunchTarget, size_px: u32) -> PlatformResult<RgbaImage> {
        match target {
            LaunchTarget::Executable { path, .. } | LaunchTarget::Shortcut { path } => {
                extract(&path.to_string_lossy(), size_px)
            }
            LaunchTarget::AppUserModelId { id } => extract(&apps_folder(id), size_px),
        }
    }
}

// ---- per-window icon (taskbar parity) ----

/// `PKEY_AppUserModel_RelaunchIconResource`: the icon an app asks the taskbar to show for a
/// window group (Chrome sets the profile's picture, `...\<Profile>\Google Profile.ico`).
const PKEY_RELAUNCH_ICON_RESOURCE: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
    pid: 3,
};

/// The window's relaunch icon resource (`path[,index]`), if the app set one. Blocking COM
/// call on the window's property store; call from a worker.
pub fn window_icon_resource(window: WindowId) -> Option<String> {
    ensure_com();
    // SAFETY: a stale handle only makes the call fail; the PROPVARIANT is cleared and the
    // allocated string freed with the allocator that produced them.
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(hwnd_of(window)).ok()?;
        let mut value = store.GetValue(&PKEY_RELAUNCH_ICON_RESOURCE).ok()?;
        let text = PropVariantToStringAlloc(&value);
        let _ = PropVariantClear(&mut value);
        let text = text.ok()?;
        let out = text.to_string().ok();
        CoTaskMemFree(Some(text.0 as *const c_void));
        out.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())
    }
}

/// Splits `path[,index]`; a trailing part that is not a number belongs to the path.
fn split_resource(res: &str) -> (&str, i32) {
    let res = res.trim().trim_start_matches('@');
    match res.rsplit_once(',') {
        Some((p, i)) => match i.trim().parse::<i32>() {
            Ok(i) => (p.trim(), i),
            Err(_) => (res, 0),
        },
        None => (res, 0),
    }
}

/// Icon from a resource string: an `.ico` file as the shell renders it, else icon `index`
/// of an exe/dll at up to 256 px.
pub fn icon_from_resource(res: &str, size_px: u32) -> PlatformResult<RgbaImage> {
    let (path, index) = split_resource(res);
    if path.to_lowercase().ends_with(".ico") {
        return extract(path, size_px);
    }
    let side = size_px.clamp(16, 256);
    let mut large = HICON::default();
    // SAFETY: valid path string and out pointer; the returned icon is owned and destroyed by
    // `Icon`. The size packs the large size in the low word.
    unsafe { SHDefExtractIconW(&HSTRING::from(path), index, 0, Some(&mut large), None, side) }
        .ok()
        .map_err(os_err("SHDefExtractIconW"))?;
    if large.is_invalid() {
        return Err(PlatformError::NotFound);
    }
    let icon = Icon(large);
    hicon_to_rgba(icon.0)
}

// ---- extraction ----

fn apps_folder(aumid: &str) -> String {
    format!("shell:AppsFolder\\{aumid}")
}

fn parsing_name_for_id(id: &str) -> String {
    if is_file_path(id) {
        id.to_owned()
    } else {
        apps_folder(id)
    }
}

fn extract(parsing_name: &str, size_px: u32) -> PlatformResult<RgbaImage> {
    ensure_com();
    match shell_icon(parsing_name, size_px) {
        Err(e) if is_file_path(parsing_name) && !matches!(e, PlatformError::NotFound) => {
            tracing::debug!(error = %e, "falling back to the jumbo system image list");
            jumbo_icon(parsing_name).map_err(|_| e)
        }
        other => other,
    }
}

fn shell_icon(parsing_name: &str, size_px: u32) -> PlatformResult<RgbaImage> {
    // SAFETY: valid NUL-terminated wide string; no bind context.
    let factory: IShellItemImageFactory =
        unsafe { SHCreateItemFromParsingName(&HSTRING::from(parsing_name), None) }
            .map_err(os_err("SHCreateItemFromParsingName"))?;
    let side = size_px.clamp(1, MAX_ICON_PX) as i32;
    // SAFETY: plain value arguments; the returned HBITMAP is owned (and freed) by `Bitmap`.
    let hbm = Bitmap(
        unsafe {
            factory.GetImage(
                SIZE { cx: side, cy: side },
                SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
            )
        }
        .map_err(os_err("IShellItemImageFactory::GetImage"))?,
    );
    let (w, h, mut px) = dib_pixels(hbm.0)?;
    // Measured on build 26300: semi-transparent pixels with color > alpha (impossible when
    // premultiplied) in every source, and exe bitmaps identical to the straight HICON data.
    bgra_to_straight_rgba(&mut px, false, None);
    to_image(w, h, px)
}

fn jumbo_icon(path: &str) -> PlatformResult<RgbaImage> {
    let mut sfi = SHFILEINFOW::default();
    // SAFETY: `sfi` is a valid out struct of the size passed; SHGFI_SYSICONINDEX returns a
    // shared system list handle that must not be destroyed (we only use `iIcon`).
    let found = unsafe {
        SHGetFileInfoW(
            &HSTRING::from(path),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut sfi),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_SYSICONINDEX,
        )
    };
    if found == 0 {
        return Err(PlatformError::NotFound);
    }
    jumbo_by_index(sfi.iIcon)
}

/// Icon `index` of the system image list at jumbo size (256 px).
pub(super) fn jumbo_by_index(index: i32) -> PlatformResult<RgbaImage> {
    // SAFETY: SHIL_JUMBO is a valid list id; the interface is reference counted.
    let list: IImageList =
        unsafe { SHGetImageList(SHIL_JUMBO as i32) }.map_err(os_err("SHGetImageList"))?;
    // SAFETY: a system image list index; the returned HICON is owned (and freed) by `Icon`.
    let icon = Icon(
        unsafe { list.GetIcon(index, ILD_TRANSPARENT.0) }.map_err(os_err("IImageList::GetIcon"))?,
    );
    hicon_to_rgba(icon.0)
}

fn hicon_to_rgba(icon: HICON) -> PlatformResult<RgbaImage> {
    let mut ii = ICONINFO::default();
    // SAFETY: valid icon handle and out struct; both returned bitmaps are owned below.
    unsafe { GetIconInfo(icon, &mut ii) }.map_err(os_err("GetIconInfo"))?;
    let color = Bitmap(ii.hbmColor);
    let mask = Bitmap(ii.hbmMask);
    if color.0.is_invalid() {
        // shortcut: monochrome icons (AND/XOR mask only) are not decoded; none seen in practice.
        return Err(PlatformError::Unavailable {
            feature: "monochrome icon",
        });
    }
    let (w, h, mut px) = dib_pixels(color.0)?;
    let mask_px = if px.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
        dib_pixels(mask.0)
            .ok()
            .filter(|(mw, mh, _)| (*mw, *mh) == (w, h))
            .map(|(_, _, m)| m)
    } else {
        None
    };
    // Icon color bitmaps carry straight alpha.
    bgra_to_straight_rgba(&mut px, false, mask_px.as_deref());
    to_image(w, h, px)
}

fn to_image(w: u32, h: u32, px: Vec<u8>) -> PlatformResult<RgbaImage> {
    RgbaImage::new(w, h, px).ok_or(PlatformError::Os {
        api: "GetDIBits",
        code: 0,
    })
}

/// Reads any bitmap as 32bpp top-down BGRA rows. Returns (width, height, pixels).
fn dib_pixels(hbm: HBITMAP) -> PlatformResult<(u32, u32, Vec<u8>)> {
    let fail = |api| PlatformError::Os { api, code: 0 };
    let mut bm = BITMAP::default();
    // SAFETY: `bm` is a BITMAP-sized out buffer for a bitmap handle.
    let n = unsafe {
        GetObjectW(
            hbm.into(),
            size_of::<BITMAP>() as i32,
            Some(&mut bm as *mut BITMAP as *mut c_void),
        )
    };
    if n == 0 || bm.bmWidth <= 0 || bm.bmHeight == 0 {
        return Err(fail("GetObjectW"));
    }
    let (w, h) = (bm.bmWidth as u32, bm.bmHeight.unsigned_abs());
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32), // negative: top-down rows
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut px = vec![0u8; w as usize * h as usize * 4];
    // SAFETY: memory DC compatible with the screen, released by `MemDc`.
    let dc = MemDc(unsafe { CreateCompatibleDC(None) });
    if dc.0.is_invalid() {
        return Err(fail("CreateCompatibleDC"));
    }
    // SAFETY: `px` holds exactly w*h 32bpp pixels as described by `info`; the bitmap is not
    // selected into any DC.
    let lines = unsafe {
        GetDIBits(
            dc.0,
            hbm,
            0,
            h,
            Some(px.as_mut_ptr().cast()),
            &mut info,
            DIB_RGB_COLORS,
        )
    };
    if lines != h as i32 {
        return Err(fail("GetDIBits"));
    }
    Ok((w, h, px))
}

/// BGRA (as read by `GetDIBits`) → straight RGBA, in place.
///
/// No pixel with alpha means a legacy icon without an alpha channel: opacity comes from the
/// AND `mask` (black = opaque) when given, else every pixel is opaque.
fn bgra_to_straight_rgba(px: &mut [u8], premultiplied: bool, mask: Option<&[u8]>) {
    let has_alpha = px.as_chunks::<4>().0.iter().any(|p| p[3] != 0);
    for (i, p) in px.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        p.swap(0, 2);
        if !has_alpha {
            p[3] = match mask {
                Some(m) if m.get(i * 4).is_some_and(|&v| v != 0) => 0,
                _ => 255,
            };
        } else if premultiplied && p[3] != 0 && p[3] != 255 {
            let a = u32::from(p[3]);
            for c in &mut p[..3] {
                *c = ((u32::from(*c) * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
}

// ---- owned GDI/USER handles ----

struct Bitmap(HBITMAP);
impl Drop for Bitmap {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: we own this bitmap and it is not selected into any DC.
            let _ = unsafe { DeleteObject(self.0.into()) };
        }
    }
}

struct Icon(HICON);
impl Drop for Icon {
    fn drop(&mut self) {
        // SAFETY: we own this icon (created by IImageList::GetIcon).
        if let Err(e) = unsafe { DestroyIcon(self.0) } {
            tracing::warn!(error = %e, "DestroyIcon failed");
        }
    }
}

struct MemDc(HDC);
impl Drop for MemDc {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: DC created by CreateCompatibleDC and owned here.
            let _ = unsafe { DeleteDC(self.0) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resource_strings_split_into_path_and_index() {
        assert_eq!(
            split_resource(r"C:\U\Chrome\User Data\Profile 1\Google Profile.ico"),
            (r"C:\U\Chrome\User Data\Profile 1\Google Profile.ico", 0)
        );
        assert_eq!(split_resource(r"C:\a\b.exe,-101"), (r"C:\a\b.exe", -101));
        assert_eq!(split_resource(r"C:\a,b\c.ico"), (r"C:\a,b\c.ico", 0));
        assert_eq!(split_resource(r"@C:\a\b.dll,-7"), (r"C:\a\b.dll", -7));
    }

    #[test]
    fn swaps_bgra_to_rgba_and_keeps_straight_alpha() {
        let mut px = vec![10, 20, 30, 128, 1, 2, 3, 255];
        bgra_to_straight_rgba(&mut px, false, None);
        assert_eq!(px, vec![30, 20, 10, 128, 3, 2, 1, 255]);
    }

    #[test]
    fn unpremultiplies() {
        // premultiplied BGRA of straight (200, 100, 50) at alpha 128
        let mut px = vec![25, 50, 100, 128, 0, 0, 0, 0];
        bgra_to_straight_rgba(&mut px, true, None);
        assert_eq!(&px[..4], &[199, 100, 50, 128]);
        assert_eq!(&px[4..], &[0, 0, 0, 0]);
    }

    #[test]
    fn no_alpha_uses_mask_or_opaque() {
        let mut px = vec![1, 2, 3, 0, 4, 5, 6, 0];
        let mask = [0, 0, 0, 0, 255, 255, 255, 0];
        bgra_to_straight_rgba(&mut px, false, Some(&mask));
        assert_eq!(px, vec![3, 2, 1, 255, 6, 5, 4, 0]);

        let mut px = vec![1, 2, 3, 0];
        bgra_to_straight_rgba(&mut px, true, None);
        assert_eq!(px, vec![3, 2, 1, 255]);
    }

    #[test]
    fn classifies_ids() {
        assert_eq!(
            parsing_name_for_id(r"c:\windows\explorer.exe"),
            r"c:\windows\explorer.exe"
        );
        assert_eq!(
            parsing_name_for_id(r"\\srv\share\a.exe"),
            r"\\srv\share\a.exe"
        );
        assert_eq!(
            parsing_name_for_id("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
            r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"
        );
        assert_eq!(
            parsing_name_for_id(r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\notepad.exe"),
            r"shell:AppsFolder\{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\notepad.exe"
        );
    }

    /// N = semi-transparent pixels, V = those with a color channel > alpha (impossible when
    /// premultiplied), Z = fully transparent pixels with non-zero color.
    fn alpha_stats(px: &[u8]) -> String {
        let (mut n, mut v, mut z) = (0, 0, 0);
        for p in px.as_chunks::<4>().0 {
            let a = p[3];
            if a == 0 && p[..3].iter().any(|&c| c != 0) {
                z += 1;
            } else if a > 0 && a < 255 {
                n += 1;
                if p[..3].iter().any(|&c| c > a) {
                    v += 1;
                }
            }
        }
        format!("N={n} V={v} Z={z}")
    }

    /// Real Shell extraction: timing (256 px), GDI handle balance over 200 extractions and
    /// whether GetImage pixels are consistent with premultiplied alpha. Opens no window.
    #[test]
    #[ignore = "real Shell/GDI; run with --ignored"]
    fn real_extraction_timing_and_gdi_balance() {
        use crate::platform::AppCatalog;
        use std::time::Instant;
        use windows::Win32::System::Threading::{
            GR_GDIOBJECTS, GetCurrentProcess, GetGuiResources,
        };

        let gdi = || unsafe { GetGuiResources(GetCurrentProcess(), GR_GDIOBJECTS) };
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
        let mut targets = vec![
            format!(r"{windir}\explorer.exe"),
            format!(r"{windir}\System32\notepad.exe"),
        ];
        let start_menu = r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs";
        let lnk = std::fs::read_dir(start_menu)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .find(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")));
        if let Some(l) = lnk {
            targets.push(l.to_string_lossy().into_owned());
        }
        let packaged = WindowsPlatform
            .installed_apps()
            .unwrap()
            .into_iter()
            .find(|e| e.app_id.as_str().contains('!'))
            .map(|e| e.app_id.as_str().to_owned());
        if let Some(a) = packaged {
            targets.push(apps_folder(&a));
        }

        let _ = extract(&targets[0], 256).unwrap(); // warm-up (COM, Shell caches)
        let before = gdi();
        for t in &targets {
            let t0 = Instant::now();
            let n = 20;
            let mut img = None;
            for _ in 0..n {
                img = Some(extract(t, 256).unwrap());
            }
            let img = img.unwrap();
            println!(
                "icon {t}: {:?}/extraction, {}x{}",
                t0.elapsed() / n,
                img.width(),
                img.height()
            );
        }
        for _ in 0..200 {
            let _ = extract(&targets[1], 256).unwrap();
        }
        let after = gdi();
        println!("GDI objects: before={before} after={after} (200 extractions + timing runs)");

        for t in &targets {
            let f: IShellItemImageFactory =
                unsafe { SHCreateItemFromParsingName(&HSTRING::from(t.as_str()), None) }.unwrap();
            let hbm = Bitmap(
                unsafe {
                    f.GetImage(
                        SIZE { cx: 256, cy: 256 },
                        SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
                    )
                }
                .unwrap(),
            );
            let (_, _, raw) = dib_pixels(hbm.0).unwrap();
            println!("raw GetImage {t}: {}", alpha_stats(&raw));
        }
        for t in &targets[..2] {
            let j = jumbo_icon(t).unwrap();
            println!(
                "jumbo {t}: {}x{} {}",
                j.width(),
                j.height(),
                alpha_stats(j.pixels())
            );
        }
        assert!(after <= before + 2, "GDI leak: {before} -> {after}");
    }
}
