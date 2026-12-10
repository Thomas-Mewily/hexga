use super::*;

pub mod prelude {}

pub mod traits {}

/// A unitless coordinate space. Fonts design in "font units";
/// you scale to pixels by dividing by units_per_em.
pub type FontEm = float;

#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct FontSize<F:Float=float> {
    pub rect: Rectangle2<F>,
    pub advance: Vector2<F>,
    pub glyph_count: u32,
}

/*
pub trait GlyphMeasurable {}

pub type GlyphID;

pub trait GlyphMeasurer: Get<char, Output=GlyphID> {
    /// Returns None if the font has no glyph for it.
    fn glyph_for_char(&self, c: char) -> Option<GlyphID> { self.glyph_for_char(c) }

    /// Metrics for a single glyph at a given size.
    fn glyph_metrics(&self, id: GlyphId, size: Em) -> Metrics;

    /// Design units per em (usually 1000 or 2048).
    fn units_per_em(&self) -> u16;

    fn iter_glyph(&self, text:)
    {

    }
}
*/