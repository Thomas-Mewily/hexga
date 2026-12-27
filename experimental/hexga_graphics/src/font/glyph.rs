//! What every font shares to be drawn: a [`Glyph`] ([`IGlyph`]), and a font that gives them ([`IFont`]), drawn by
//! [`IFontExt::draw_text_in`] (what [`DrawText`](crate::draw::DrawText) does).
use crate::*;
use crate::texture::Texture;
use std::sync::atomic::{AtomicU32, Ordering as AtomicOrdering};

/// The size at which a [`Glyph`] is made, in pixels: the height of a line without its gap.
pub type FontSize = u32;

/// At which [`FontSize`] the chars of a font are rasterized to be drawn (see [`IFont::glyph_for_pixels`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RasterSize {
    /// At the size of the text on the screen, rounded with [`RasterSize::bucket`], up to a max (see [`RasterSize::for_screen`]).
    /// While that font size isn't made, the closest one made is drawn instead, see [`FontSettings::auto_raster_delay`].
    Screen,
    /// Always at this size, then stretched: one glyph per char. For a pixel font read with [`Sampler::NEAREST`], or to save memory.
    Fixed(FontSize),
}

/// See [`RasterSize::max`].
static MAX_RASTER_SIZE: AtomicU32 = AtomicU32::new(RasterSize::DEFAULT_MAX);

impl RasterSize {
    /// The biggest font size ever made, in pixels: bigger texts are stretched.
    pub const LIMIT: FontSize = 1024;
    /// The default of [`Self::max`].
    pub const DEFAULT_MAX: FontSize = 256;

    /// The biggest font size made for a text on the screen, for the fonts without their own ([`FontSettings::max_raster`]).
    /// Up to twice as big, a text stretches the glyph made at this size: a new char is made fast. A bigger text is made at its
    /// size, to stay sharp (see [`Self::for_screen`]). By default [`Self::DEFAULT_MAX`].
    ///
    /// The same for every font and every thread.
    pub fn max() -> FontSize {
        MAX_RASTER_SIZE.load(AtomicOrdering::Relaxed)
    }
    /// See [`Self::max`]: between `1` and [`Self::LIMIT`]. Lower: a new char is made faster, a big text is less sharp. The
    /// glyphs already made are kept.
    pub fn set_max(max: FontSize) {
        MAX_RASTER_SIZE.store(Ord::clamp(max, 1, Self::LIMIT), AtomicOrdering::Relaxed);
    }

    /// The font size of a text of `pixels` on the screen: exact up to 24 pixels, then 8 sizes for each doubling (ex: 32,
    /// 36, 40... 64, 72, 80...), up to [`Self::LIMIT`]. A text that grows or shrinks reuses a few font sizes.
    pub fn bucket(pixels: float) -> FontSize {
        let pixels = float::max(pixels, 1.).round() as FontSize;
        if pixels <= 24 {
            return pixels;
        }
        let step = ((1 as FontSize) << (31 - pixels.leading_zeros())) / 8;
        Ord::min(((pixels + step / 2) / step) * step, Self::LIMIT)
    }

    /// The font size of a text of `pixels` on the screen, made at most at `max` pixels ([`Self::max`]): its
    /// [bucket](Self::bucket) when it is smaller, `max` itself up to twice as big (the text stretches it: a new char is made
    /// fast), its bucket again when it is even bigger (sharp, a big text has few chars).
    pub fn for_screen(pixels: float, max: FontSize) -> FontSize {
        let max = Ord::clamp(max, 1, Self::LIMIT);
        let bucket = Self::bucket(pixels);
        match bucket <= max || pixels > 2. * max as float {
            true => bucket,
            false => max,
        }
    }

    /// The font size of a text of `pixels` on the screen, made at most at `max` pixels for [`Self::Screen`] (see
    /// [`Self::for_screen`]).
    pub fn for_pixels(self, pixels: float, max: FontSize) -> FontSize {
        match self {
            Self::Screen => Self::for_screen(pixels, max),
            Self::Fixed(size) => Ord::max(size, 1),
        }
    }
}

/// What a [`Glyph`] draws.
#[derive(Clone, Debug, PartialEq)]
pub enum GlyphImage {
    /// Nothing: a space, `\n`, a char without ink.
    None,
    /// A texture multiplied by the color: white with the coverage of the char as alpha (an outline font), or the pixels of
    /// a texture font.
    Texture(Texture),
    /// A multi-channel signed distance field: each channel is the distance to an edge, `0.5` on it. Drawn with the shader
    /// of [`IFont::text_shader`]. `range` is the distance between `0` and `1`, in pixels of the texture.
    #[cfg(feature = "font_sdf")]
    Sdf { texture: Texture, range: float },
}

/// A char of a font, made at a [`FontSize`]: what it draws, and its measures in pixels at this font size.
///
/// To draw it at another size, scale its measures (and its texture) by `size / font_size` ([`IGlyph::scale_for`]): the
/// same scale on both axes.
#[derive(Clone, Debug, PartialEq)]
pub struct Glyph {
    pub char: char,
    /// The size its measures are in, in pixels: the one it was rasterized at, or the height of a line of a texture font.
    pub font_size: FontSize,
    /// In pixels at [`Self::font_size`]: how far the pen moves, and where its image goes relative to the pen, y up. The
    /// size of the bounds is the size of its texture.
    pub metrics: GlyphMetrics,
    pub image: GlyphImage,
}

/// A char ready to be drawn, given by an [`IFont`].
pub trait IGlyph {
    fn char(&self) -> char;
    /// The size its measures are in, in pixels.
    fn font_size(&self) -> FontSize;
    /// In pixels at [`Self::font_size`], y up, relative to the pen.
    fn metrics(&self) -> GlyphMetrics;
    /// Its rasterized texture, multiplied by the color. `None`: nothing to draw, or not a texture to draw as it is (a signed
    /// distance field).
    fn texture(&self) -> Option<&Texture>;

    /// The char has nothing to draw (a space, `\n`...).
    fn is_empty(&self) -> bool {
        let size = self.metrics().bounds.size;
        size.x <= 0. || size.y <= 0.
    }
    /// How much its pixels are scaled to draw it at `size` (in any unit): the same on both axes.
    fn scale_for(&self, size: float) -> float {
        size / Ord::max(self.font_size(), 1) as float
    }
    /// Where its image goes, its pen at `pen`, a line being `size` high.
    fn rect_for(&self, pen: Vec2, size: float) -> Rect2 {
        let (scale, bounds) = (self.scale_for(size), self.metrics().bounds);
        Rect2::new(pen + bounds.pos * scale, bounds.size * scale)
    }
}

impl IGlyph for Glyph {
    fn char(&self) -> char {
        self.char
    }
    fn font_size(&self) -> FontSize {
        self.font_size
    }
    fn metrics(&self) -> GlyphMetrics {
        self.metrics
    }
    fn texture(&self) -> Option<&Texture> {
        match &self.image {
            GlyphImage::Texture(texture) => Some(texture),
            _ => None,
        }
    }
    fn is_empty(&self) -> bool {
        matches!(self.image, GlyphImage::None) || self.metrics.bounds.size.x <= 0. || self.metrics.bounds.size.y <= 0.
    }
}

/// A font that can be drawn: it gives the [`IGlyph`] of each char. Measuring is [`GetFontMetrics`] (and
/// [`GetFontMetricsExt`]), drawing a text is [`IFontExt::draw_text_in`] (or [`DrawText`](crate::draw::DrawText)).
///
/// [`Font`] is the one of the font stack (`.ttf`, `.otf`, `.woff2`, a texture...): implement it for another way to store
/// the glyphs, and draw it with [`DrawText::with_font`](crate::draw::DrawText::with_font).
pub trait IFont: GetFontMetrics {
    type Glyph: IGlyph;

    /// The glyph to draw `c` for a text whose line covers `pixels` on the screen (the height of a line without its gap).
    fn glyph_for_pixels(&self, c: char, pixels: float) -> Self::Glyph;

    /// The glyph of `c` rasterized at `font_size` pixels (a texture, see [`IGlyph::texture`]), made the first time. A font
    /// drawn with a signed distance field rasterizes it too.
    fn raster_glyph(&self, c: char, font_size: FontSize) -> Self::Glyph;

    /// How the size of a text on the screen is used: [`Continuity::Discrete`] draws a line on a whole number of
    /// [`Self::hint_size`] (or of pixels, without one), and each char on a whole pixel. For a pixel font, sharp.
    fn continuity(&self) -> Continuity {
        Continuity::Continuous
    }
    /// The height of a line its pixels were drawn for, in pixels: a pixel font, a texture font. `None`: any.
    fn hint_size(&self) -> Option<FontSize> {
        None
    }
    /// The sampler of its glyph textures. `None`: the current one.
    fn sampler(&self) -> Option<Sampler> {
        None
    }
    /// The shader of a text whose line covers `pixels` on the screen: `None`, the current one. For a signed distance field.
    fn text_shader(&self, pixels: float) -> Option<ShaderState> {
        let _ = pixels;
        None
    }

    /// Draws a glyph, its pen at `pen`, a line being `size` high (in the unit of the current matrix), with the current color.
    fn draw_glyph<D: GraphicsDrawer>(&self, drawer: &mut D, glyph: &Self::Glyph, pen: Vec2, size: float) {
        let Some(texture) = glyph.texture() else {
            return;
        };
        let texture = match self.sampler() {
            Some(sampler) => TextureSampled::new(texture.clone_handle(), sampler),
            None => TextureSampled::from(texture.clone_handle()),
        };
        let color = drawer.color();
        drawer.quad().rect(glyph.rect_for(pen, size)).texture(texture).color(color);
    }
}

/// Measures and draws with any [`IFont`].
pub trait IFontExt: IFont {
    /// The size a text of `size` is drawn at, its line covering `pixels` on the screen: `size` itself, or with
    /// [`Continuity::Discrete`], the closest size whose line covers a whole number of [`IFont::hint_size`] (at least one), or
    /// of pixels.
    fn draw_size(&self, size: float, pixels: float) -> float {
        if self.continuity() == Continuity::Continuous || pixels <= 0. {
            return size;
        }
        let step = self.hint_size().map_or(1., |hint| Ord::max(hint, 1) as float);
        size * float::max((pixels / step).round(), 1.) * step / pixels
    }
    /// The size a text of `size` is drawn at by `drawer`, with its matrix and viewport (see [`Self::draw_size`]). A pixel font
    /// is drawn bigger or smaller than `size`: measure it at this size ([`GetFontMetricsExt::measure_text`]) to place it,
    /// then draw it at this size (it gives itself back).
    ///
    /// ```ignore
    /// let size = font.draw_size_in(&Draw, 0.1);
    /// let width = font.measure_text("Centered".chars(), size).size.x;
    /// Draw.text("Centered").pos(vec2(-width / 2., 0.)).size(size);
    /// ```
    fn draw_size_in<D: GraphicsDrawer + ?Sized>(&self, drawer: &D, size: float) -> float {
        self.draw_size(size, PixelGrid::of(drawer).length(vec2(0., size)))
    }

    /// Draws `c`, its pen at `pen`, a line being `size` high (in the unit of the current matrix), with the current color.
    fn draw_char<D: GraphicsDrawer>(&self, drawer: &mut D, c: char, pen: Vec2, size: float) {
        let mut bytes = [0; 4];
        self.draw_text_in(drawer, c.encode_utf8(&mut bytes), pen, size, None);
    }

    /// Draws `text`, its pen origin (the start of the baseline of its first line) at `pos`, a line being `size` high (in the
    /// unit of the current matrix), with the current color. `\n` goes to the next line, below.
    ///
    /// `font_size`: its glyphs rasterized at this size ([`IFont::raster_glyph`]), whatever its size on the screen. `None`:
    /// chosen by the font ([`IFont::glyph_for_pixels`]).
    fn draw_text_in<D: GraphicsDrawer>(&self, drawer: &mut D, text: &str, pos: Vec2, size: float, font_size: Option<FontSize>) {
        let grid = PixelGrid::of(drawer);
        let pixels = grid.length(vec2(0., size));
        let size = self.draw_size(size, pixels);
        let pixels = grid.length(vec2(0., size));
        let discrete = self.continuity() == Continuity::Discrete;

        let shader = match font_size {
            Some(_) => None,
            None => self.text_shader(pixels),
        };
        let shaded = shader.is_some();
        if let Some(shader) = shader {
            drawer.push_shader(shader);
        }
        for placed in self.glyphs(text.chars(), size) {
            // `\n`, `\t`...: no ink, even if the font has a glyph for them.
            if placed.char.is_control() {
                continue;
            }
            let glyph = match font_size {
                Some(font_size) => self.raster_glyph(placed.char, font_size),
                None => self.glyph_for_pixels(placed.char, pixels),
            };
            if glyph.is_empty() {
                continue;
            }
            let mut pen = pos + placed.pen;
            // Its image on a whole pixel: the same pixels of the font are as big everywhere.
            if discrete {
                let corner = glyph.rect_for(pen, size).pos;
                pen += grid.snap(corner) - corner;
            }
            self.draw_glyph(drawer, &glyph, pen, size);
        }
        if shaded {
            drawer.pop_shader();
        }
    }
}
impl<F: IFont + ?Sized> IFontExt for F {}

/// The pixels of the viewport, seen from the current matrix (without perspective).
struct PixelGrid {
    /// The pixel of the origin.
    origin: Vec2,
    /// The pixels for one unit along `x`, and along `y`.
    x: Vec2,
    y: Vec2,
}

impl PixelGrid {
    fn of<D: GraphicsDrawer + ?Sized>(drawer: &D) -> Self {
        let (matrix, viewport) = (drawer.matrix(), drawer.viewport().rect);
        let half = viewport.size / 2.;
        let origin = matrix * vec4(0., 0., 0., 1.);
        let w = if origin.w == 0. { 1. } else { origin.w };
        let axis = |v: Vec4| vec2(v.x, v.y) / w * half;
        Self {
            origin: viewport.pos + (vec2(origin.x, origin.y) / w + Vec2::ONE) * half,
            x: axis(matrix * vec4(1., 0., 0., 0.)),
            y: axis(matrix * vec4(0., 1., 0., 0.)),
        }
    }
    /// How many pixels `v` covers.
    fn length(&self, v: Vec2) -> float {
        (self.x * v.x + self.y * v.y).length()
    }
    /// The closest position to `pos` that is on the corner of a pixel.
    fn snap(&self, pos: Vec2) -> Vec2 {
        let pixel = self.origin + self.x * pos.x + self.y * pos.y;
        let delta = vec2(pixel.x.round(), pixel.y.round()) - pixel;
        let det = self.x.x * self.y.y - self.y.x * self.x.y;
        if det.abs() <= float::EPSILON {
            return pos;
        }
        pos + vec2(delta.x * self.y.y - self.y.x * delta.y, self.x.x * delta.y - delta.x * self.x.y) / det
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raster_sizes_are_exact_when_small_then_8_for_each_doubling() {
        assert_eq!(RasterSize::bucket(0.2), 1);
        assert_eq!(RasterSize::bucket(13.4), 13);
        assert_eq!(RasterSize::bucket(24.), 24);
        assert_eq!(RasterSize::bucket(33.), 32);
        assert_eq!(RasterSize::bucket(35.), 36);
        assert_eq!(RasterSize::bucket(70.), 72);
        assert_eq!(RasterSize::bucket(100_000.), RasterSize::LIMIT);
        assert_eq!(RasterSize::Fixed(17).for_pixels(300., 64), 17);
    }

    #[test]
    fn a_text_up_to_twice_the_max_stretches_it_a_bigger_one_is_made_at_its_size() {
        assert_eq!(RasterSize::for_screen(40., 64), 40);
        assert_eq!(RasterSize::for_screen(64., 64), 64);
        assert_eq!(RasterSize::for_screen(100., 64), 64);
        assert_eq!(RasterSize::for_screen(128., 64), 64);
        assert_eq!(RasterSize::for_screen(130., 64), 128);
        assert_eq!(RasterSize::for_screen(300., 64), RasterSize::bucket(300.));
        assert_eq!(RasterSize::for_screen(100_000., 64), RasterSize::LIMIT);
        // Never above the limit, never below one pixel.
        assert_eq!(RasterSize::for_screen(5000., 100_000), RasterSize::LIMIT);
        assert_eq!(RasterSize::for_screen(3., 0), 3);
    }

    #[test]
    fn a_pixel_grid_snaps_to_the_closest_pixel_corner() {
        // 2 pixels by unit, the origin on the pixel (10, 20).
        let grid = PixelGrid { origin: vec2(10., 20.), x: vec2(2., 0.), y: vec2(0., 2.) };
        assert!((grid.snap(vec2(1.2, -0.3)) - vec2(1., -0.5)).length() < 1e-5);
        assert_eq!(grid.length(vec2(0., 3.)), 6.);
        // Flipped and scaled differently on each axis.
        let grid = PixelGrid { origin: vec2(0.5, 0.), x: vec2(4., 0.), y: vec2(0., -1.) };
        assert!((grid.snap(vec2(0., 0.4)) - vec2(0.125, 0.)).length() < 1e-5);
    }
}
