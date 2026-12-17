//! One module per Control Center page: the `UiState` part the page edits (from and to the
//! config, from and to the `Settings` global) and the page's own callbacks. "Monitores" and
//! "Desempenho" share `live`. Shared state and window-wide callbacks stay in `control_center/mod.rs`.

pub mod about;
pub mod animations;
pub mod appearance;
pub mod general;
pub mod icons;
pub mod items;
pub mod layout;
pub(super) mod live;
pub mod media;
pub mod system;
pub mod windows;
