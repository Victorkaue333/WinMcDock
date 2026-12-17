//! Icon normalization (Native, Rounded) and memory/disk cache over raw platform bitmaps.

pub mod cache;
pub mod normalize;
pub mod resample;
mod tile;

pub use cache::{DEFAULT_MEMORY_LIMIT_BYTES, IconCache, IconKey};
pub use normalize::{
    DEFAULT_TILE_COLORS, IconStyle, NormalizeParams, Rect, TileColors, TileShape, TileTheme,
    normalize, trim_transparent,
};
pub use resample::{PremulImage, resize, to_premultiplied, to_straight};
