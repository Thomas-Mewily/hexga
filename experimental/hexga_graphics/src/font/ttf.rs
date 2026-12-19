//! A [`Font`] loaded from a `.ttf` / `.otf` file: its metrics, and a texture for each char (rasterized when it is first drawn).
use super::*;
use ab_glyph::{Font as _, ScaleFont as _};
use std::collections::HashMap;
use std::cell::OnceCell;
use std::sync::{Arc, Mutex};

/// A font loaded from a `.ttf` or `.otf` file. A handle: [`CloneHandle::clone_handle`] shares it (and its glyph textures).
///
/// The `size` of its metrics ([`GetFontMetrics`]) is the height of a line without its gap (the ascent plus the descent), in any
/// unit: the one of the current matrix when drawn.
///
/// A char is rasterized the first time its texture is asked ([`Font::glyph`]) for a size on the screen, in pixels, and kept
/// for the next frames. See [`RasterSize`]: by default at the size it has on the screen, rounded to a few sizes (see
/// [`RasterSize::bucket`]), so it stays sharp at any size. It needs the gpu then, not before.
///
/// [`Font::default`] is [`Font::hexga_pixel`].
#[derive(Clone)]
pub struct Font {
    inner: Arc<FontInner>,
}
impl CloneHandle for Font {}

pub type FontSize = u32;

struct FontInner {
    font: ab_glyph::FontArc,
    raster: RasterSize,
    sampler: Option<Sampler>,
    /// For each char and each raster size, in pixels.
    glyphs: Mutex<HashMap<(char, FontSize), Option<Glyph>>>,
}

/// At which size, in pixels, the chars of a [`Font`] are rasterized. Its `size` (see [`Font`]): the height of a line without its gap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RasterSize {
    /// At the size of the text on the screen, rounded with [`RasterSize::bucket`]: sharp at any size, a texture for each
    /// size used.
    Screen,
    /// Always at this size, then stretched: one texture per char. For a pixel font read with [`Sampler::NEAREST`], or to
    /// save memory.
    Fixed(float),
}

impl RasterSize {
    /// The biggest size a char is rasterized at, in pixels: bigger texts are stretched.
    pub const MAX: FontSize = 512;

    /// The size, in pixels, at which a text of `pixels` on the screen is rasterized: exact up to 24 pixels, then 8 sizes for
    /// each doubling (ex: 32, 36, 40... 64, 72, 80...), up to [`Self::MAX`]. A text that grows or shrinks reuses a few textures.
    pub fn bucket(pixels: float) -> FontSize {
        let pixels = float::max(pixels, 1.).round() as FontSize;
        if pixels <= 24 {
            return pixels;
        }
        let step = ((1 as FontSize) << (31 - pixels.leading_zeros())) / 8;
        Ord::min(((pixels + step / 2) / step) * step, Self::MAX)
    }

    /// The size at which a text of `pixels` on the screen is rasterized.
    pub fn for_pixels(self, pixels: float) -> FontSize {
        match self {
            Self::Screen => Self::bucket(pixels),
            Self::Fixed(size) => float::max(size, 1.).round() as FontSize,
        }
    }
}

/// The texture of a char of a [`Font`], and where it goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Glyph {
    /// White, its alpha is the coverage of the char: multiply it by a color.
    pub texture: TextureSampled,
    /// Where the texture goes, relative to the pen, y up, for a font of size `1`: multiply it by the size.
    pub bounds: Rect2,
}

/// The bytes are not a font that can be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidFont;
impl std::fmt::Display for InvalidFont {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("invalid font data")
    }
}
impl std::error::Error for InvalidFont {}

impl Font {
    /// Reads a `.ttf` or `.otf` font, rasterized at the size of the text on the screen ([`RasterSize::Screen`]), read with the
    /// default sampler.
    pub fn from_bytes(bytes: impl Into<Vec<u8>>) -> Result<Self, InvalidFont> {
        let font = ab_glyph::FontArc::try_from_vec(bytes.into()).map_err(|_| InvalidFont)?;
        Ok(Self::from_font(font, RasterSize::Screen, None))
    }

    fn from_font(font: ab_glyph::FontArc, raster: RasterSize, sampler: Option<Sampler>) -> Self {
        Self { inner: Arc::new(FontInner { font, raster, sampler, glyphs: Mutex::new(HashMap::new()) }) }
    }

    /// The pixel font of Hexga, by Thomas Mewily, under the CC BY-SA 4.0 license (see `license.txt` next to it).
    ///
    /// Rasterized once with one texel for each of its pixels ([`RasterSize::Fixed`]) and read with [`Sampler::NEAREST`]: it
    /// stays sharp at any size. The same font is shared by every call.
    pub fn hexga_pixel() -> Self {
        // A font holds gpu textures, which aren't `Send` on every target (ex: the web): one for each thread.
        thread_local! {
            static FONT: OnceCell<Font> = const { OnceCell::new() };
        }
        FONT.with(|font| {
            font.get_or_init(|| {
                let font = ab_glyph::FontArc::try_from_slice(include_bytes!("hexga-pixel.ttf")).expect("the font of Hexga is valid");
                // 11 pixels for each em: the height of a line, in pixels.
                const PIXELS_PER_EM: f32 = 11.;
                let em = font.units_per_em().unwrap_or(2048.);
                let height = font.ascent_unscaled() - font.descent_unscaled();
                Font::from_font(font, RasterSize::Fixed((height * PIXELS_PER_EM / em) as float), Some(Sampler::NEAREST))
            })
            .clone_handle()
        })
    }

    /// The same font, rasterized at another size. The glyph textures are made again, they are not shared with `self`.
    pub fn with_raster_size(&self, raster: RasterSize) -> Self {
        Self::from_font(self.inner.font.clone(), raster, self.inner.sampler)
    }
    /// The same font, read with `sampler` (`None`: the current one when drawn). The glyph textures are made again.
    pub fn with_sampler(&self, sampler: impl Into<Option<Sampler>>) -> Self {
        Self::from_font(self.inner.font.clone(), self.inner.raster, sampler.into())
    }

    /// At which size the chars are rasterized.
    pub fn raster_size(&self) -> RasterSize {
        self.inner.raster
    }
    /// How the glyph textures are read. `None`: with the current sampler.
    pub fn sampler(&self) -> Option<Sampler> {
        self.inner.sampler
    }

    /// The texture of `c` for a text of `pixels` on the screen (the height of a line without its gap), rasterized the first
    /// time at [`RasterSize::for_pixels`]. `None` for a char without ink (a space, `\n`...).
    pub fn glyph(&self, c: char, pixels: float) -> Option<Glyph> {
        let raster = self.inner.raster.for_pixels(pixels);
        let mut glyphs = self.inner.glyphs.lock().unwrap_or_else(|poison| poison.into_inner());
        glyphs.entry((c, raster)).or_insert_with(|| self.rasterize(c, raster as f32)).clone()
    }

    fn rasterize(&self, c: char, raster: f32) -> Option<Glyph> {
        let inner = &*self.inner;
        let glyph = inner.font.glyph_id(c).with_scale_and_position(raster, ab_glyph::point(0., 0.));
        let outline = inner.font.outline_glyph(glyph)?;
        let bounds = outline.px_bounds();
        let size = vec2i(bounds.width().round() as int, bounds.height().round() as int);
        if size.x <= 0 || size.y <= 0 {
            return None;
        }
        // Top row first, like the outline.
        let mut pixels = vec![RgbaU8::new(255, 255, 255, 0); size.area_usize()];
        outline.draw(|x, y, coverage| {
            if let Some(pixel) = pixels.get_mut(y as usize * size.x as usize + x as usize) {
                pixel.a = (coverage.clamp(0., 1.) * 255.).round() as u8;
            }
        });
        let texture = crate::texture::Texture::<RgbaU8>::new(size);
        texture.write_pixels(Rect2i::new(Vec2i::ZERO, size), &pixels);
        let texture = match inner.sampler {
            Some(sampler) => TextureSampled::new(texture, sampler),
            None => TextureSampled::from(texture),
        };
        // ab_glyph: y down from the baseline. Here: y up.
        let scale = 1. / raster as float;
        let pos = vec2(bounds.min.x as float, -(bounds.max.y as float)) * scale;
        Some(Glyph { texture, bounds: Rect2::new(pos, vec2(size.x as float, size.y as float) * scale) })
    }

    fn scaled(&self, size: float) -> ab_glyph::PxScaleFont<&ab_glyph::FontArc> {
        self.inner.font.as_scaled(size as f32)
    }
}

impl Default for Font {
    /// [`Font::hexga_pixel`]
    fn default() -> Self {
        Self::hexga_pixel()
    }
}

/// The same handle: the same font, with the same glyph textures.
impl PartialEq for Font {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }
}
impl Eq for Font {}

impl std::fmt::Debug for Font {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Font").field("raster_size", &self.inner.raster).field("sampler", &self.inner.sampler).finish_non_exhaustive()
    }
}

impl GetFontMetrics for Font {
    fn font_metrics(&self, size: float) -> FontMetrics {
        let font = self.scaled(size);
        FontMetrics { ascent: font.ascent() as float, descent: -font.descent() as float, line_gap: font.line_gap() as float }
    }

    fn glyph_metrics(&self, c: char, size: float) -> GlyphMetrics {
        let font = self.scaled(size);
        let id = font.glyph_id(c);
        // The outline is in font units, y up: no rasterization, no gpu.
        let scale = font.scale_factor().horizontal as float;
        let bounds = match self.inner.font.outline(id) {
            Some(outline) => {
                let (min, max) = (outline.bounds.min, outline.bounds.max);
                Rect2::new(vec2(min.x as float, min.y as float) * scale, vec2((max.x - min.x) as float, (max.y - min.y) as float) * scale)
            }
            None => Rect2::new(Vec2::ZERO, Vec2::ZERO),
        };
        GlyphMetrics { advance: font.h_advance(id) as float, bounds }
    }

    fn kerning(&self, left: char, right: char, size: float) -> float {
        let font = self.scaled(size);
        font.kern(font.glyph_id(left), font.glyph_id(right)) as float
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
        assert_eq!(RasterSize::bucket(100_000.), RasterSize::MAX);
        assert_eq!(RasterSize::Fixed(17.).for_pixels(300.), 17);
    }
}
