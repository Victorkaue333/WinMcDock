//! Bluetooth and Wi-Fi radio switches for the network panel (ADR-021), through the documented
//! `Windows.Devices.Radios` (no admin; Windows may still refuse, e.g. airplane mode policy).
//! WinRT async calls are joined: workers only.

use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};

use super::{ensure_com, os_err};
use crate::platform::{PlatformError, PlatformResult};

/// Which radio of the PC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadioType {
    WiFi,
    Bluetooth,
}

impl RadioType {
    fn kind(self) -> RadioKind {
        match self {
            Self::WiFi => RadioKind::WiFi,
            Self::Bluetooth => RadioKind::Bluetooth,
        }
    }
}

fn find(radio: RadioType) -> PlatformResult<Option<Radio>> {
    ensure_com();
    let list = Radio::GetRadiosAsync()
        .and_then(|op| op.join())
        .map_err(os_err("Radio::GetRadiosAsync"))?;
    let n = list.Size().map_err(os_err("IVectorView::Size"))?;
    for i in 0..n {
        let r = list.GetAt(i).map_err(os_err("IVectorView::GetAt"))?;
        if r.Kind().map_err(os_err("Radio::Kind"))? == radio.kind() {
            return Ok(Some(r));
        }
    }
    Ok(None)
}

/// `None` when the PC has no such radio; otherwise whether it is on. A radio disabled in
/// Device Manager counts as absent.
pub fn radio_on(radio: RadioType) -> PlatformResult<Option<bool>> {
    let Some(r) = find(radio)? else {
        return Ok(None);
    };
    let state = r.State().map_err(os_err("Radio::State"))?;
    Ok(match state {
        RadioState::On => Some(true),
        RadioState::Off => Some(false),
        _ => None,
    })
}

/// Turns the radio on or off.
pub fn set_radio(radio: RadioType, on: bool) -> PlatformResult<()> {
    let access = Radio::RequestAccessAsync()
        .and_then(|op| op.join())
        .map_err(os_err("Radio::RequestAccessAsync"))?;
    if access != RadioAccessStatus::Allowed {
        tracing::warn!(status = access.0, "radio access refused");
        return Err(PlatformError::Unavailable {
            feature: "radio access",
        });
    }
    let r = find(radio)?.ok_or(PlatformError::Unavailable { feature: "radio" })?;
    let state = if on { RadioState::On } else { RadioState::Off };
    let status = r
        .SetStateAsync(state)
        .and_then(|op| op.join())
        .map_err(os_err("Radio::SetStateAsync"))?;
    if status == RadioAccessStatus::Allowed {
        Ok(())
    } else {
        tracing::warn!(status = status.0, "radio switch refused");
        Err(PlatformError::Unavailable {
            feature: "radio switch",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Read-only: reports which radios exist and their state. Never switches them.
    #[test]
    #[ignore = "reads this PC's devices; run with --ignored"]
    fn reads_radios_read_only() {
        let t0 = std::time::Instant::now();
        let wifi = radio_on(RadioType::WiFi);
        let bt = radio_on(RadioType::Bluetooth);
        println!("wifi={wifi:?} bluetooth={bt:?} in {:?}", t0.elapsed());
        assert!(wifi.is_ok() && bt.is_ok());
    }

    /// Startup pattern: the capability probe reads the radio on a short-lived thread with no
    /// other apartment alive, then a later worker reads it again (Network panel click).
    #[test]
    #[ignore = "reads this PC's devices; run with --ignored"]
    fn radio_read_survives_short_lived_threads() {
        for _ in 0..2 {
            let r = std::thread::spawn(|| radio_on(RadioType::Bluetooth))
                .join()
                .expect("radio thread panicked");
            assert!(r.is_ok(), "{r:?}");
        }
    }
}
