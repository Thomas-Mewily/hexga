//! A small, backend agnostic font API: measure a font, a char, or a text, and draw it.
//!
//! Coordinates are in pixels for the requested `size`, **y up**, relative to the *pen origin*
//! (the start of the baseline of the first line). The next lines go down.
//!
//! - Measuring only needs [`GetFontMetrics`] (3 required methods). Everything else ([`GetFontMetricsExt::glyphs`],
//!   [`GetFontMetricsExt::measure_text`]) is built on top of it.
//! - Drawing needs [`IFont`]: the [`IGlyph`] of each char. [`IFontExt::draw_text_in`] (or [`DrawText`](crate::draw::DrawText)) draws a text with it.
//! - [`Font`] is the font of the font stack: an outline font (`.ttf`, `.otf`, `.woff`, `.woff2`), rasterized or drawn from
//!   signed distance fields, or a texture font ([`BitmapFontFile`]).
pub(crate) mod measure;
pub(crate) use measure::*;

pub(crate) mod glyph;
pub(crate) use glyph::*;

pub(crate) mod outline;

pub(crate) mod bitmap;
pub(crate) use bitmap::*;

pub(crate) mod font;
pub(crate) use font::*;

pub mod prelude {
    pub use super::bitmap::{BitmapFontFile, BitmapGlyph, BitmapGrid};
    pub use super::font::{Font, FontRender, FontSettings};
    pub use super::glyph::{FontSize, Glyph, GlyphImage, RasterSize};
    pub use super::measure::{FontMetrics, GlyphMeasure, GlyphMetrics, TextMeasure};
}

pub mod traits {
    pub use super::font::{FontStackDup, FontStackExtension, FontStackPop, FontStackPush, FontStackScope};
    pub use super::glyph::{IFont, IFontExt, IGlyph};
    pub use super::measure::{GetFont, GetFontMetrics, GetFontMetricsExt, SetFont};
}
