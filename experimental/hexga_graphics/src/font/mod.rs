//! A small, backend agnostic font API: measure a font, a char, or a text.
//!
//! Coordinates are in pixels for the requested `size`, **y up**, relative to the *pen origin*
//! (the start of the baseline of the first line). The next lines go down.
//!
//! A backend only has to implement [`GetFontMetrics`] (3 required methods).
//! Everything else ([`GetFontMetricsExt::glyphs`], [`GetFontMetricsExt::measure_text`]) is built on top of it.
use super::*;

/// Vertical metrics of a font at a given size.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct FontMetrics {
    /// Distance from the baseline to the top of the line (positive).
    pub ascent: float,
    /// Distance from the baseline to the bottom of the line (positive, going down).
    pub descent: float,
    /// Extra space between two lines.
    pub line_gap: float,
}
impl FontMetrics {
    /// Distance between the baselines of two consecutive lines.
    pub fn line_height(&self) -> float {
        self.ascent + self.descent + self.line_gap
    }
}

/// Horizontal metrics of one char at a given size.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct GlyphMetrics {
    /// How far the pen moves after this char.
    pub advance: float,
    /// Ink bounds relative to the pen position. Empty for a space.
    pub bounds: Rect2,
}

/// A font able to give its metrics. It does not draw anything.
pub trait GetFontMetrics {
    /// Vertical metrics for a font of `size` pixels.
    fn font_metrics(&self, size: float) -> FontMetrics;

    /// Metrics of `c` for a font of `size` pixels. Unknown chars should use the font's fallback glyph.
    fn glyph_metrics(&self, c: char, size: float) -> GlyphMetrics;

    /// Extra advance between `left` followed by `right`. Usually negative or zero.
    fn kerning(&self, left: char, right: char, size: float) -> float {
        let _ = (left, right, size);
        0.
    }
}

/// One char placed by [`GetFontMetricsExt::glyphs`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlyphMeasure {
    pub char: char,
    /// Index of the char in the iterator (counting every char, `\n` included).
    pub index: usize,
    /// Line index, starting at 0.
    pub line: usize,
    /// Pen position on the baseline, where the glyph should be drawn.
    pub pen: Vec2,
    pub metrics: GlyphMetrics,
}
impl GlyphMeasure {
    /// Ink bounds in text space (the glyph bounds moved to the pen).
    pub fn bounds(&self) -> Rect2 {
        Rect2::new(self.pen + self.metrics.bounds.pos, self.metrics.bounds.size)
    }
}

/// Size of a measured text.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct TextMeasure {
    /// Widest line advance, and `line_count * line_height`.
    pub size: Vec2,
    pub line_count: usize,
    pub line_height: float,
}

/// Lazily places chars one after the other, handling `\n` and kerning.
pub struct Glyphs<'a, F: ?Sized, I> {
    font: &'a F,
    chars: I,
    size: float,
    metrics: FontMetrics,
    pen: Vec2,
    line: usize,
    index: usize,
    previous: Option<char>,
}

impl<'a, F: GetFontMetrics + ?Sized, I: Iterator<Item = char>> Iterator for Glyphs<'a, F, I> {
    type Item = GlyphMeasure;

    fn next(&mut self) -> Option<GlyphMeasure> {
        let c = self.chars.next()?;
        let index = self.index;
        self.index += 1;

        if c == '\n' {
            let measure = GlyphMeasure { char: c, index, line: self.line, pen: self.pen, metrics: GlyphMetrics::default() };
            self.line += 1;
            self.pen = vec2(0., self.pen.y - self.metrics.line_height());
            self.previous = None;
            return Some(measure);
        }

        if let Some(p) = self.previous {
            self.pen.x += self.font.kerning(p, c, self.size);
        }
        let metrics = self.font.glyph_metrics(c, self.size);
        let measure = GlyphMeasure { char: c, index, line: self.line, pen: self.pen, metrics };
        self.pen.x += metrics.advance;
        self.previous = Some(c);
        Some(measure)
    }
}

pub trait GetFontMetricsExt: GetFontMetrics {
    /// Iterates over the placed glyphs of `chars`: `font.glyphs("hi\nyou".chars(), 16.)`.
    fn glyphs<I: IntoIterator<Item = char>>(&self, chars: I, size: float) -> Glyphs<'_, Self, I::IntoIter> {
        Glyphs { font: self, chars: chars.into_iter(), size, metrics: self.font_metrics(size), pen: Vec2::ZERO, line: 0, index: 0, previous: None }
    }

    /// Advance of a single char.
    fn char_advance(&self, c: char, size: float) -> float {
        self.glyph_metrics(c, size).advance
    }

    /// Measures all the chars. An empty text is 0 line high.
    fn measure_text<I: IntoIterator<Item = char>>(&self, chars: I, size: float) -> TextMeasure {
        let line_height = self.font_metrics(size).line_height();
        let (mut width, mut line_count, mut any) = (0., 0, false);
        for g in self.glyphs(chars, size) {
            any = true;
            line_count = g.line + 1;
            width = float::max(width, g.pen.x + g.metrics.advance);
        }
        TextMeasure { size: vec2(width, line_count as float * line_height), line_count, line_height }
    }
}
impl<F: GetFontMetrics + ?Sized> GetFontMetricsExt for F {}

mod ttf;
pub use ttf::*;

/// The font of the next texts drawn without their own font: [`Font::default`] at the beginning of a frame.
pub trait GetFont {
    fn font(&self) -> Font;
}
pub trait SetFont {
    /// Replaces the current font (the last one of the stack).
    fn set_font(&mut self, font: Font) -> &mut Self;

    /// Draws with the font inside `f`, then restores the previous one.
    fn with_font<O>(&mut self, font: Font, f: impl FnOnce(&mut Self) -> O) -> O
    where
        Self: GetFont,
    {
        let previous = self.font();
        self.set_font(font);
        let output = f(self);
        self.set_font(previous);
        output
    }
}

/// The font stack: `Draw.push_font(font)`, then `Draw.pop_font()`. Changing the font never splits a draw call.
pub trait FontStackPush: Push<Font> {
    fn push_font(&mut self, font: Font) -> Self::Output {
        Push::push(self, font)
    }
}
impl<T> FontStackPush for T where T: Push<Font> {}

pub trait FontStackDup: Dup<Font> {
    fn dup_font(&mut self) -> bool {
        self.dup()
    }
}
impl<T> FontStackDup for T where T: Dup<Font> {}

pub trait FontStackPop: Pop<Font> {
    /// The removed font, `None` when the stack has only its first one.
    fn pop_font(&mut self) -> Option<Font> {
        Pop::pop(self)
    }
}
impl<T> FontStackPop for T where T: Pop<Font> {}

pub trait FontStackExtension: FontStackPush + FontStackDup + FontStackPop {}
impl<T> FontStackExtension for T where T: FontStackPush + FontStackDup + FontStackPop {}

pub mod prelude {
    pub use super::ttf::{Font, FontSize, Glyph, InvalidFont, RasterSize};
    pub use super::{FontMetrics, GlyphMeasure, GlyphMetrics, TextMeasure};
}

pub mod traits {
    pub use super::{FontStackDup, FontStackExtension, FontStackPop, FontStackPush, GetFont, GetFontMetrics, GetFontMetricsExt, SetFont};
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every char is `size` wide, 1 pixel kerning after `A`.
    struct Mono;
    impl GetFontMetrics for Mono {
        fn font_metrics(&self, size: float) -> FontMetrics {
            FontMetrics { ascent: size * 0.8, descent: size * 0.2, line_gap: 0. }
        }
        fn glyph_metrics(&self, _: char, size: float) -> GlyphMetrics {
            GlyphMetrics { advance: size, bounds: Rect2::new(Vec2::ZERO, vec2(size, size)) }
        }
        fn kerning(&self, l: char, _: char, _: float) -> float {
            if l == 'A' { -1. } else { 0. }
        }
    }

    #[test]
    fn measure() {
        assert_eq!(Mono.measure_text("abc".chars(), 10.).size, vec2(30., 10.));
        assert_eq!(Mono.measure_text("ab\nc".chars(), 10.).size, vec2(20., 20.));
        assert_eq!(Mono.measure_text("".chars(), 10.).line_count, 0);
        assert_eq!(Mono.measure_text("AB".chars(), 10.).size.x, 19.);
    }

    #[test]
    fn glyph_positions() {
        let g: Vec<_> = Mono.glyphs("a\nb".chars(), 10.).collect();
        assert_eq!(g[2].pen, vec2(0., -10.));
        assert_eq!(g[2].line, 1);
    }
}
