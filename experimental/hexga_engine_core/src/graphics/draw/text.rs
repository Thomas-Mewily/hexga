//! Draws a text with a [`Font`]: a quad for each char, with its glyph texture.
use super::*;

/// A text, its pen origin (the start of the baseline of its first line) at `pos`. `\n` goes to the next line, below.
///
/// Without its own font or color, it uses the current one of the renderer: see [`FontStackExtension`] and
/// [`ColorStackExtension`].
///
/// ```ignore
/// Draw.text(DrawText::new("Hello", vec2(-0.5, 0.), 0.1));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct DrawText {
    pub text: String,
    pub pos: Vec2,
    /// The height of a line without its gap (the ascent plus the descent), see [`Font`].
    pub size: float,
    /// `None`: the current color.
    pub color: Option<Color>,
    /// `None`: the current font.
    pub font: Option<Font>,
}

impl DrawText {
    pub fn new(text: impl Into<String>, pos: Vec2, size: float) -> Self {
        Self { text: text.into(), pos, size, color: None, font: None }
    }
    pub fn with_color(self, color: Color) -> Self {
        Self { color: Some(color), ..self }
    }
    pub fn with_font(self, font: Font) -> Self {
        Self { font: Some(font), ..self }
    }
}

impl Drawable for DrawText {
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        let font = self.font.as_ref().map(|font| font.clone_handle()).unwrap_or_else(|| renderer.font());
        let color = self.color.unwrap_or_else(|| renderer.color());
        let pixels = screen_pixels(renderer, self.size);
        for placed in font.glyphs(self.text.chars(), self.size) {
            // `\n`, `\t`...: no ink, even if the font has a glyph for them.
            if placed.char.is_control() {
                continue;
            }
            let Some(glyph) = font.glyph(placed.char, pixels) else { continue };
            let rect = Rect2::new(self.pos + placed.pen + glyph.bounds.pos * self.size, glyph.bounds.size * self.size);
            DrawQuad::new(rect, color).with_texture_region(&glyph.texture).draw_in(renderer);
        }
    }
}

/// How many pixels of the viewport `size` covers vertically, with the current matrix: the height of a text on the screen.
fn screen_pixels<R: Drawer>(renderer: &R, size: float) -> float {
    // The matrix goes to `-1..1` on each axis of the viewport.
    let up = renderer.matrix() * vec4(0., size, 0., 0.);
    let viewport = renderer.viewport().area.size;
    let pixels = vec2(up.x * viewport.x, up.y * viewport.y) / 2.;
    (pixels.x * pixels.x + pixels.y * pixels.y).sqrt()
}

/// Draws a [`DrawText`] with any [`Drawer`]: `Draw.text(DrawText::new(...))`.
pub trait DrawTextExt: Drawer + Sized {
    fn text(&mut self, text: DrawText) {
        text.draw_in(self);
    }
}
impl<R: Drawer> DrawTextExt for R {}
