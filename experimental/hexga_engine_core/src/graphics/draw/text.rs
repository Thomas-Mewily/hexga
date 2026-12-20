//! Draws a text with a [`Font`]: a quad for each char, with the texture of its [`Glyph`].
use std::ops::Deref;

use super::*;

/// A text, its pen origin (the start of the baseline of its first line) at `pos`. `\n` goes to the next line, below.
///
/// Drawn with the current color ([`ColorStackExtension`], or [`DrawWithExt::with_color`] for this text only), and the current
/// font ([`FontStackExtension`]) if it has none.
///
/// Each char is drawn with a [`Glyph`] rasterized at a [`FontSize`] (in pixels), scaled to `size` with the same scale on both
/// axes. Without [`Self::font_size`], the font chooses it from the size of the text on the screen ([`Font::glyph_for_pixels`]).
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
pub struct DrawText<T = &'static str>
where
    T: Deref<Target = str>,
{
    pub text: T,
    pub pos: Vec2,
    /// The height of a line without its gap (the ascent plus the descent), see [`Font`], in the unit of the current matrix.
    pub size: float,
    /// `None`: the current font.
    pub font: Option<Font>,
    /// The size its glyphs are rasterized at, in pixels (made the first time). `None`: chosen by the font, see
    /// [`Font::glyph_for_pixels`].
    pub font_size: Option<FontSize>,
}

impl<T> DrawText<T>
where
    T: Deref<Target = str>,
{
    pub fn new(text: T, pos: Vec2, size: float) -> Self {
        Self { text, pos, size, font: None, font_size: None }
    }
    pub fn with_font(self, font: Font) -> Self {
        Self { font: Some(font), ..self }
    }
    /// Its glyphs rasterized at `font_size` pixels, whatever its size on the screen.
    pub fn with_font_size(self, font_size: FontSize) -> Self {
        Self { font_size: Some(font_size), ..self }
    }
}

impl<T> Drawable for DrawText<T>
where
    T: Deref<Target = str>,
{
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        let font = self.font.as_ref().map(|font| font.clone_handle()).unwrap_or_else(|| renderer.font());
        let color = renderer.color();
        let pixels = screen_pixels(renderer, self.size);
        for placed in font.glyphs(self.text.chars(), self.size) {
            // `\n`, `\t`...: no ink, even if the font has a glyph for them.
            if placed.char.is_control() {
                continue;
            }
            let glyph = match self.font_size {
                Some(font_size) => font.glyph(placed.char, font_size),
                None => font.glyph_for_pixels(placed.char, pixels),
            };
            if glyph.is_empty() {
                continue;
            }
            // Its pixels, scaled the same on both axes.
            let scale = glyph.scale_for(self.size);
            let bounds = glyph.metrics.bounds;
            let rect = Rect2::new(self.pos + placed.pen + bounds.pos * scale, bounds.size * scale);
            let texture = match font.sampler() {
                Some(sampler) => TextureSampled::new(glyph.texture, sampler),
                None => TextureSampled::from(glyph.texture),
            };
            rect.with_texture(texture).with(color).draw_in(renderer);
        }
    }
}

/// How many pixels of the viewport `size` covers vertically, with the current matrix: the height of a text on the screen.
fn screen_pixels<R: Drawer>(renderer: &R, size: float) -> float {
    // The matrix goes to `-1..1` on each axis of the viewport.
    let up = renderer.matrix() * vec4(0., size, 0., 0.);
    let viewport = renderer.viewport().rect.size;
    let pixels = vec2(up.x * viewport.x, up.y * viewport.y) / 2.;
    (pixels.x * pixels.x + pixels.y * pixels.y).sqrt()
}

/// Draws a [`DrawText`] with any [`Drawer`]: `Draw.text(DrawText::new(...))`.
pub trait DrawTextExt: Drawer + Sized {
    fn text<T>(&mut self, text: DrawText<T>)
    where
        T: Deref<Target = str>,
    {
        text.draw_in(self);
    }
}
impl<R: Drawer> DrawTextExt for R {}
