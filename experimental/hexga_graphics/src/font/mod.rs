//! A small, backend agnostic font API: measure a font, a char, or a text.
//!
//! Coordinates are in pixels for the requested `size`, **y up**, relative to the *pen origin*
//! (the start of the baseline of the first line). The next lines go down.
//!
//! A backend only has to implement [`GetFontMetrics`] (3 required methods).
//! Everything else ([`GetFontMetricsExt::glyphs`], [`GetFontMetricsExt::measure_text`]) is built on top of it.
pub(crate) mod measure;
pub(crate) use measure::*;

pub(crate) mod font;
pub(crate) use font::*;

pub mod prelude {
    pub use super::font::{Font, FontSize, Glyph, InvalidFont, RasterSize};
    pub use super::measure::{FontMetrics, GlyphMeasure, GlyphMetrics, TextMeasure};
}

pub mod traits {
    pub use super::font::{FontStackDup, FontStackExtension, FontStackPop, FontStackPush, FontStackScope};
    pub use super::measure::{GetFont, GetFontMetrics, GetFontMetricsExt, SetFont};
}
