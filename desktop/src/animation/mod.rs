//! Time-based animation: magnification, interpolation, springs and the animation clock.
//!
//! Pure and deterministic: every time value is injected (`dt`, `Duration`), never read from the OS.

pub mod bounce;
pub mod clock;
pub mod launch;
pub mod magnify;
pub mod motion;
