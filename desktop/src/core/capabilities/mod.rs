//! What the running platform can actually do (RF-022, ADR-004).

/// Support level of one platform feature. The reason is a short static diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityLevel {
    Supported,
    Degraded(&'static str),
    Unavailable(&'static str),
}

impl CapabilityLevel {
    /// True when the UI may offer the feature (possibly with a fallback).
    pub fn is_available(self) -> bool {
        !matches!(self, Self::Unavailable(_))
    }
}

/// Per-feature support declared by the platform adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    pub backdrop_blur: CapabilityLevel,
    pub window_enumeration: CapabilityLevel,
    pub window_activation: CapabilityLevel,
    pub thumbnails: CapabilityLevel,
    pub badges: CapabilityLevel,
    pub third_party_tray: CapabilityLevel,
    pub volume: CapabilityLevel,
    pub microphone: CapabilityLevel,
    pub output_device_switch: CapabilityLevel,
    pub network_status: CapabilityLevel,
    pub battery: CapabilityLevel,
    pub keyboard_language: CapabilityLevel,
    pub autostart: CapabilityLevel,
    pub multi_monitor: CapabilityLevel,
    pub show_desktop: CapabilityLevel,
    /// Which apps use the microphone (the island's dot, RF-033).
    pub mic_activity: CapabilityLevel,
    /// Wi-Fi networks in the network panel (ADR-021).
    pub wifi: CapabilityLevel,
    /// Bluetooth switch in the network panel (ADR-021).
    pub bluetooth: CapabilityLevel,
}

impl Capabilities {
    /// Every feature unavailable for the same reason (e.g. adapter not wired yet).
    pub const fn none(reason: &'static str) -> Self {
        let u = CapabilityLevel::Unavailable(reason);
        Self {
            backdrop_blur: u,
            window_enumeration: u,
            window_activation: u,
            thumbnails: u,
            badges: u,
            third_party_tray: u,
            volume: u,
            microphone: u,
            output_device_switch: u,
            network_status: u,
            battery: u,
            keyboard_language: u,
            autostart: u,
            multi_monitor: u,
            show_desktop: u,
            mic_activity: u,
            wifi: u,
            bluetooth: u,
        }
    }

    /// All features with their names, for logging and settings screens.
    pub fn entries(&self) -> [(&'static str, CapabilityLevel); 18] {
        [
            ("backdrop_blur", self.backdrop_blur),
            ("window_enumeration", self.window_enumeration),
            ("window_activation", self.window_activation),
            ("thumbnails", self.thumbnails),
            ("badges", self.badges),
            ("third_party_tray", self.third_party_tray),
            ("volume", self.volume),
            ("microphone", self.microphone),
            ("output_device_switch", self.output_device_switch),
            ("network_status", self.network_status),
            ("battery", self.battery),
            ("keyboard_language", self.keyboard_language),
            ("autostart", self.autostart),
            ("multi_monitor", self.multi_monitor),
            ("show_desktop", self.show_desktop),
            ("mic_activity", self.mic_activity),
            ("wifi", self.wifi),
            ("bluetooth", self.bluetooth),
        ]
    }
}
