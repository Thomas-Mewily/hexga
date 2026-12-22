//! Draws a text with a font ([`IFont`]: the current [`Font`], or its own): a quad for each char, with the image of its glyph.
use std::ops::Deref;

use super::*;

/// A text, its pen origin (the start of the baseline of its first line) at `pos`. `\n` goes to the next line, below.
///
/// Drawn with the current color ([`ColorStackExtension`], or [`DrawWithExt::with_color`] for this text only), and the current
/// font ([`FontStackExtension`]) if it has none. Its own font is any [`IFont`]: a [`Font`], or another way to store glyphs.
///
/// Each char is drawn with the glyph the font gives for the size of the text on the screen ([`IFont::glyph_for_pixels`]), or
/// rasterized at [`Self::font_size`], scaled to `size` with the same scale on both axes. A pixel font
/// ([`Continuity::Discrete`]) is drawn at a whole number of times its size, on whole pixels (see [`IFontExt::draw_text_in`]).
///
/// The text is anything that derefs to a `str` (`&str`, `String`, `Arc<str>`, [`CharStr`]...): it is only read, nothing is allocated for it.
///
/// ```ignore
/// Draw.text(DrawText::new("Hello", vec2(-0.5, 0.), 0.1));
/// Draw.text(DrawText::new(format!("Score: {score}"), vec2(-0.5, 0.2), 0.1));
/// // A char, without allocating.
/// DrawText::new("Red", vec2(-0.5, 0.3), 0.1).with_color(Color::RED).draw();
/// Draw.text(DrawText::new('A'.to_char_str(), vec2(-0.5, 0.4), 0.1));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct DrawText<T = &'static str, F = Font>
where
    T: Deref<Target = str>,
{
    pub text: T,
    pub pos: Vec2,
    /// The height of a line without its gap (the ascent plus the descent), see [`Font`], in the unit of the current matrix.
    pub size: float,
    /// `None`: the current font.
    pub font: Option<F>,
    /// The size its glyphs are rasterized at, in pixels (made the first time, see [`IFont::raster_glyph`]). `None`: chosen by
    /// the font, see [`IFont::glyph_for_pixels`].
    pub font_size: Option<FontSize>,
}

impl<T> DrawText<T>
where
    T: Deref<Target = str>,
{
    pub fn new(text: T, pos: Vec2, size: float) -> Self {
        Self { text, pos, size, font: None, font_size: None }
    }
}

impl<T, F> DrawText<T, F>
where
    T: Deref<Target = str>,
{
    /// Drawn with `font` (any [`IFont`]), not the current one.
    pub fn with_font<F2>(self, font: F2) -> DrawText<T, F2> {
        let Self { text, pos, size, font: _, font_size } = self;
        DrawText { text, pos, size, font: Some(font), font_size }
    }
    /// Its glyphs rasterized at `font_size` pixels, whatever its size on the screen.
    pub fn with_font_size(self, font_size: FontSize) -> Self {
        Self { font_size: Some(font_size), ..self }
    }
}

impl<D: GraphicsDrawer, T, F> Drawable<D> for DrawText<T, F>
where
    T: Deref<Target = str>,
    F: IFont,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        match &self.font {
            Some(font) => font.draw_text_in(drawer, &self.text, self.pos, self.size, self.font_size),
            None => drawer.font().draw_text_in(drawer, &self.text, self.pos, self.size, self.font_size),
        }
    }
}

/// The size of `text` with the current font of `drawer`, a line being `size` high: the width of its widest line, and the height
/// of all its lines. As it is drawn: a pixel font at a whole number of times its size ([`IFontExt::draw_size_in`]). For
/// [`DrawerText::text_size`].
pub fn text_size<D: GraphicsDrawer + ?Sized>(drawer: &D, text: &str, size: float) -> Vec2 {
    let font = drawer.font();
    font.measure_text(text.chars(), font.draw_size_in(drawer, size)).size
}

/// Draws `text` with the current font and color of `drawer`, a line being `size` high, the top left corner of its first line at
/// `pos`. For [`DrawerText::draw_text`].
pub fn draw_text<D: GraphicsDrawer>(drawer: &mut D, text: &str, pos: Vec2, size: float) {
    let font = drawer.font();
    let size = font.draw_size_in(drawer, size);
    let ascent = font.font_metrics(size).ascent;
    DrawText::new(text, vec2(pos.x, pos.y - ascent), size).with_font(font).draw_in(drawer);
}

/// Draws a [`DrawText`] with any [`GraphicsDrawer`]: `Draw.text(DrawText::new(...))`.
pub trait DrawTextExt: GraphicsDrawer + Sized {
    fn text<T, F>(&mut self, text: DrawText<T, F>)
    where
        T: Deref<Target = str>,
        F: IFont,
    {
        text.draw_in(self);
    }
}
impl<R: GraphicsDrawer> DrawTextExt for R {}
