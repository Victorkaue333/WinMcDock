//! Windows high-contrast mode (`SPI_GETHIGHCONTRAST`) and its system colours (`GetSysColor`).

use windows::Win32::Graphics::Gdi::{
    COLOR_BTNFACE, COLOR_BTNTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_WINDOW,
    COLOR_WINDOWTEXT, GetSysColor, SYS_COLOR_INDEX,
};
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};

/// Opaque RGB colours of the active high-contrast theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemColors {
    pub window: [u8; 3],
    pub window_text: [u8; 3],
    pub button_face: [u8; 3],
    pub button_text: [u8; 3],
    pub highlight: [u8; 3],
    pub highlight_text: [u8; 3],
}

/// `Some` only while Windows high contrast is on.
pub fn high_contrast_colors() -> Option<SystemColors> {
    let mut hc = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    // SAFETY: SPI_GETHIGHCONTRAST fills one correctly sized HIGHCONTRASTW.
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            hc.cbSize,
            Some((&mut hc as *mut HIGHCONTRASTW).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    if let Err(e) = read {
        tracing::debug!(error = %e, "high contrast state unreadable");
        return None;
    }
    if !hc.dwFlags.contains(HCF_HIGHCONTRASTON) {
        return None;
    }
    let rgb = |i: SYS_COLOR_INDEX| {
        // SAFETY: plain query of a standard colour index; COLORREF is 0x00BBGGRR.
        let c = unsafe { GetSysColor(i) };
        [c as u8, (c >> 8) as u8, (c >> 16) as u8]
    };
    Some(SystemColors {
        window: rgb(COLOR_WINDOW),
        window_text: rgb(COLOR_WINDOWTEXT),
        button_face: rgb(COLOR_BTNFACE),
        button_text: rgb(COLOR_BTNTEXT),
        highlight: rgb(COLOR_HIGHLIGHT),
        highlight_text: rgb(COLOR_HIGHLIGHTTEXT),
    })
}
