//! Animações: "Movimento" (Nenhum / Lente / Crescer), "Ao abrir um app" and reduced motion.

use super::super::mapping::{idx, pick};
use super::super::ui::Settings;
use crate::config::{Config, LaunchStyle, MagnifyStyle, ReduceMotion};

const MAGNIFY_STYLES: [MagnifyStyle; 2] = [MagnifyStyle::Lens, MagnifyStyle::Grow];
const LAUNCH_STYLES: [LaunchStyle; 3] =
    [LaunchStyle::Bounce, LaunchStyle::Pulse, LaunchStyle::Shake];
pub(crate) const REDUCE_MOTION: [ReduceMotion; 3] = [
    ReduceMotion::FollowSystem,
    ReduceMotion::On,
    ReduceMotion::Off,
];

#[derive(Debug, Clone, PartialEq)]
pub struct AnimationsPage {
    pub magnification: bool,
    /// 0 Lente, 1 Crescer ("Nenhum" is `magnification == false`).
    pub magnify_style: i32,
    /// Percent, 100..=200.
    pub max_scale: f32,
    pub reduce_motion: i32,
    pub bounce: bool,
    /// 0 Pulo, 1 Pulso, 2 Tremor ("Nenhuma" is `bounce == false`).
    pub launch_style: i32,
}

impl AnimationsPage {
    pub fn from_config(c: &Config) -> Self {
        Self {
            magnification: c.magnification.enabled,
            magnify_style: idx(&MAGNIFY_STYLES, c.magnification.style),
            max_scale: c.magnification.max_scale * 100.0,
            reduce_motion: idx(&REDUCE_MOTION, c.animations.reduce_motion),
            bounce: c.animations.launch_bounce,
            launch_style: idx(&LAUNCH_STYLES, c.animations.launch_style),
        }
    }

    pub fn apply(&self, c: &mut Config) {
        c.magnification.enabled = self.magnification;
        c.magnification.style = pick(&MAGNIFY_STYLES, self.magnify_style, c.magnification.style);
        c.magnification.max_scale = self.max_scale / 100.0;
        c.animations.reduce_motion = pick(
            &REDUCE_MOTION,
            self.reduce_motion,
            c.animations.reduce_motion,
        );
        c.animations.launch_bounce = self.bounce;
        c.animations.launch_style =
            pick(&LAUNCH_STYLES, self.launch_style, c.animations.launch_style);
    }

    pub(crate) fn read(s: &Settings) -> Self {
        Self {
            magnification: s.get_magnification(),
            magnify_style: s.get_magnify_style(),
            max_scale: s.get_max_scale(),
            reduce_motion: s.get_reduce_motion(),
            bounce: s.get_bounce(),
            launch_style: s.get_launch_style(),
        }
    }

    pub(crate) fn write(&self, s: &Settings) {
        s.set_magnification(self.magnification);
        s.set_magnify_style(self.magnify_style);
        s.set_max_scale(self.max_scale);
        s.set_reduce_motion(self.reduce_motion);
        s.set_bounce(self.bounce);
        s.set_launch_style(self.launch_style);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::UiState;
    use super::*;

    #[test]
    fn motion_choices_roundtrip() {
        let base = Config::default();
        for (on, style) in [(false, 0), (true, 0), (true, 1)] {
            let mut s = UiState::from_config(&base);
            s.animations.magnification = on;
            s.animations.magnify_style = style;
            s.animations.bounce = on;
            s.animations.launch_style = style + 1;
            s.windows.wheel_cycle = on;
            s.windows.show_settings_button = on;
            let out = s.apply(&base);
            assert_eq!(UiState::from_config(&out), s);
            assert_eq!(out.magnification.enabled, on);
            assert_eq!(out.windows.wheel_cycles_windows, on);
            assert_eq!(out.system_items.settings, on);
        }
        let mut s = UiState::from_config(&base);
        assert_eq!(
            (
                s.animations.magnify_style,
                s.animations.launch_style,
                s.layout.bar_padding
            ),
            (0, 0, 12.0)
        );
        s.animations.magnify_style = 1;
        s.animations.launch_style = 2;
        let out = s.apply(&base);
        assert_eq!(out.magnification.style, MagnifyStyle::Grow);
        assert_eq!(out.animations.launch_style, LaunchStyle::Shake);
    }
}
