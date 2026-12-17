//! Mídia (the island, RF-033): on/off, media, always shown, notifications and microphone.

use super::super::ui::Settings;
use crate::config::Config;

#[derive(Debug, Clone, PartialEq)]
pub struct MediaPage {
    pub island_enabled: bool,
    pub island_show_media: bool,
    pub island_always_show: bool,
    pub island_show_notifications: bool,
    pub island_show_mic: bool,
}

impl MediaPage {
    pub fn from_config(c: &Config) -> Self {
        Self {
            island_enabled: c.island.enabled,
            island_show_media: c.island.show_media,
            island_always_show: c.island.always_show,
            island_show_notifications: c.island.show_notifications,
            island_show_mic: c.island.show_mic,
        }
    }

    pub fn apply(&self, c: &mut Config) {
        c.island.enabled = self.island_enabled;
        c.island.show_media = self.island_show_media;
        c.island.always_show = self.island_always_show;
        c.island.show_notifications = self.island_show_notifications;
        c.island.show_mic = self.island_show_mic;
    }

    pub(crate) fn read(s: &Settings) -> Self {
        Self {
            island_enabled: s.get_island_enabled(),
            island_show_media: s.get_island_show_media(),
            island_always_show: s.get_island_always_show(),
            island_show_notifications: s.get_island_show_notifications(),
            island_show_mic: s.get_island_show_mic(),
        }
    }

    pub(crate) fn write(&self, s: &Settings) {
        s.set_island_enabled(self.island_enabled);
        s.set_island_show_media(self.island_show_media);
        s.set_island_always_show(self.island_always_show);
        s.set_island_show_notifications(self.island_show_notifications);
        s.set_island_show_mic(self.island_show_mic);
    }
}
