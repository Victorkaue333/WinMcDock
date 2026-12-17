//! Domain model: dock state, commands, platform events and capabilities.
//! Depends on no other module of this crate and on no OS or UI crate.

pub mod a11y;
mod app;
mod capabilities;
mod command;
mod dock;
pub mod drag;
pub mod image;
pub mod media;
pub mod mic;
pub mod notice;
pub mod pins;
pub mod tray_panel;
pub mod update;

pub use app::{AppId, LaunchTarget, PinnedApp, RunningApp, WindowId, WindowInfo};
pub use capabilities::{Capabilities, CapabilityLevel};
pub use command::{Command, PlatformEvent, SystemSurface};
pub use dock::{AppItem, AudioState, DockItem, DockState, SystemControlKind};
pub use image::{BgraFrame, RgbaImage};
