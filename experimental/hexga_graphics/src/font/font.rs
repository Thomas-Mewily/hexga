// A [`Font`] loaded from a `.ttf` / `.otf` file: its metrics, and a texture for each char (rasterized when it is first drawn).
use crate::*;
use ab_glyph::{Font as _, ScaleFont as _};
use std::collections::{BTreeMap, HashMap};
use crate::texture::Texture;
use std::cell::OnceCell;
use std::sync::{Arc, Mutex};

/// A font loaded from a `.ttf` or `.otf` file. A handle: [`CloneHandle::clone_handle`] shares it (and its glyphs).
///
/// The `size` of its metrics ([`GetFontMetrics`]) is the height of a line without its gap (the ascent plus the descent), in any
/// unit: the one of the current matrix when drawn.
///
/// A [`Glyph`] is a char rasterized at a [`FontSize`] (in pixels): made the first time it is asked ([`Font::glyph`]), then kept.
/// To draw a text, [`Font::glyph_for_pixels`] chooses the font size from the size of the text on the screen (see
/// [`RasterSize`]). Rasterizing needs the gpu, measuring doesn't.
///
/// [`Font::default`] is [`Font::hexga_pixel`].
#[derive(Clone)]
pub struct Font {
    inner: Arc<FontInner>,
}
impl CloneHandle for Font {}

/// The size at which a [`Glyph`] is rasterized, in pixels: the height of a line without its gap.
pub type FontSize = u32;

struct FontInner {
    font: ab_glyph::FontArc,
    raster: RasterSize,
    sampler: Option<Sampler>,
    /// See [`Font::auto_raster_delay`].
    auto_raster_delay: Option<Time>,
    state: Mutex<FontState>,
}

#[derive(Default)]
struct FontState {
    /// The glyphs made, for each char, by font size.
    glyphs: HashMap<char, BTreeMap<FontSize, Glyph>>,
    /// The measures of each char already asked, in font units: reading an outline parses it, and allocates.
    unscaled: HashMap<char, GlyphMetrics>,
    /// The font sizes asked by [`Font::glyph_for_pixels`] but not made yet: since when, and when it was last asked.
    wanted: HashMap<FontSize, (Time, Time)>,
}

/// At which [`FontSize`] the chars of a [`Font`] are rasterized to be drawn (see [`Font::glyph_for_pixels`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RasterSize {
    /// At the size of the text on the screen, rounded with [`RasterSize::bucket`]: sharp at any size. While that font size
    /// isn't made, the closest one made is drawn instead, see [`Font::auto_raster_delay`].
    Screen,
    /// Always at this size, then stretched: one glyph per char. For a pixel font read with [`Sampler::NEAREST`], or to save memory.
    Fixed(FontSize),
}

impl RasterSize {
    /// The biggest font size made for the screen, in pixels: bigger texts are stretched.
    pub const MAX: FontSize = 512;

    /// The font size of a text of `pixels` on the screen: exact up to 24 pixels, then 8 sizes for each doubling (ex: 32,
    /// 36, 40... 64, 72, 80...), up to [`Self::MAX`]. A text that grows or shrinks reuses a few font sizes.
    pub fn bucket(pixels: float) -> FontSize {
        let pixels = float::max(pixels, 1.).round() as FontSize;
        if pixels <= 24 {
            return pixels;
        }
        let step = ((1 as FontSize) << (31 - pixels.leading_zeros())) / 8;
        Ord::min(((pixels + step / 2) / step) * step, Self::MAX)
    }

    /// The font size of a text of `pixels` on the screen.
    pub fn for_pixels(self, pixels: float) -> FontSize {
        match self {
            Self::Screen => Self::bucket(pixels),
            Self::Fixed(size) => Ord::max(size, 1),
        }
    }
}

/// A char of a [`Font`] rasterized at a [`FontSize`]: its texture, and its measures in pixels at this font size.
///
/// To draw it at another size, scale its measures (and its texture) by `size / font_size`: the same scale on both axes.
#[derive(Clone, Debug, PartialEq)]
pub struct Glyph {
    pub char: char,
    /// The size it was rasterized at, in pixels.
    pub font_size: FontSize,
    /// In pixels at [`Self::font_size`]: how far the pen moves, and where the texture goes relative to the pen, y up. The
    /// size of the bounds is the size of the texture.
    pub metrics: GlyphMetrics,
    /// White, its alpha is the coverage of the char: multiply it by a color. A char without ink (a space...) has
    /// [`Texture::transparent_pixel`] and empty bounds. Read it with [`Font::sampler`].
    pub texture: Texture,
}

impl Glyph {
    /// The char has nothing to draw (a space, `\n`...).
    pub fn is_empty(&self) -> bool {
        self.metrics.bounds.size.x <= 0. || self.metrics.bounds.size.y <= 0.
    }
    /// How much its pixels are scaled to draw it at `size` (in any unit): the same on both axes.
    pub fn scale_for(&self, size: float) -> float {
        size / self.font_size as float
    }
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
    /// The [`Self::auto_raster_delay`] of a new font.
    pub const DEFAULT_AUTO_RASTER_DELAY: Time = Time::from_secs(0.25);

    /// Reads a `.ttf` or `.otf` font, rasterized at the size of the text on the screen ([`RasterSize::Screen`]), read with the
    /// default sampler.
    pub fn from_bytes(bytes: impl Into<Vec<u8>>) -> Result<Self, InvalidFont> {
        let font = ab_glyph::FontArc::try_from_vec(bytes.into()).map_err(|_| InvalidFont)?;
        Ok(Self::from_font(font, RasterSize::Screen, None, Some(Self::DEFAULT_AUTO_RASTER_DELAY)))
    }

    fn from_font(font: ab_glyph::FontArc, raster: RasterSize, sampler: Option<Sampler>, auto_raster_delay: Option<Time>) -> Self {
        Self { inner: Arc::new(FontInner { font, raster, sampler, auto_raster_delay, state: Mutex::new(FontState::default()) }) }
    }
    /// The same font with other settings: a new font, its glyphs are made again.
    fn rebuild(&self, raster: RasterSize, sampler: Option<Sampler>, auto_raster_delay: Option<Time>) -> Self {
        Self::from_font(self.inner.font.clone(), raster, sampler, auto_raster_delay)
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
                let size = (height * PIXELS_PER_EM / em).round() as FontSize;
                Font::from_font(font, RasterSize::Fixed(size), Some(Sampler::NEAREST), Some(Self::DEFAULT_AUTO_RASTER_DELAY))
            })
            .clone_handle()
        })
    }

    /// The same font, rasterized at another size. A new font: its glyphs are made again.
    pub fn with_raster_size(&self, raster: RasterSize) -> Self {
        self.rebuild(raster, self.inner.sampler, self.inner.auto_raster_delay)
    }
    /// The same font, read with `sampler` (`None`: the current one when drawn). A new font: its glyphs are made again.
    pub fn with_sampler(&self, sampler: impl Into<Option<Sampler>>) -> Self {
        self.rebuild(self.inner.raster, sampler.into(), self.inner.auto_raster_delay)
    }
    /// The same font, with another [`Self::auto_raster_delay`]. A new font: its glyphs are made again.
    pub fn with_auto_raster_delay(&self, delay: impl Into<Option<Time>>) -> Self {
        self.rebuild(self.inner.raster, self.inner.sampler, delay.into())
    }

    /// At which size the chars are rasterized to be drawn.
    pub fn raster_size(&self) -> RasterSize {
        self.inner.raster
    }
    /// How the glyph textures are read. `None`: with the current sampler.
    pub fn sampler(&self) -> Option<Sampler> {
        self.inner.sampler
    }
    /// With [`RasterSize::Screen`], how long a text must be shown at a font size not made yet before it is made: until
    /// then, the closest font size made is drawn (scaled). Avoids making a font size for each frame of a text that grows.
    /// `None`: never, only the first font size of a char is made (then scaled).
    pub fn auto_raster_delay(&self) -> Option<Time> {
        self.inner.auto_raster_delay
    }

    fn state(&self) -> std::sync::MutexGuard<'_, FontState> {
        self.inner.state.lock().unwrap_or_else(|poison| poison.into_inner())
    }

    /// The glyph of `c` at `font_size` pixels, made the first time.
    pub fn glyph(&self, c: char, font_size: FontSize) -> Glyph {
        let font_size = Ord::max(font_size, 1);
        if let Some(glyph) = self.get_glyph(c, font_size) {
            return glyph;
        }
        let glyph = self.rasterize(c, font_size);
        self.state().glyphs.entry(c).or_default().insert(font_size, glyph.clone());
        glyph
    }
    /// The glyph of `c` at `font_size` pixels, if it was made.
    pub fn get_glyph(&self, c: char, font_size: FontSize) -> Option<Glyph> {
        self.state().glyphs.get(&c)?.get(&font_size).cloned()
    }
    /// The glyph of `c` made at the font size closest to `font_size` (the bigger one if two are as close), if one was made.
    pub fn closest_glyph(&self, c: char, font_size: FontSize) -> Option<Glyph> {
        let state = self.state();
        let sizes = state.glyphs.get(&c)?;
        let above = sizes.range(font_size..).next();
        let below = sizes.range(..font_size).next_back();
        match (below, above) {
            (Some((b, below)), Some((a, above))) => Some(if font_size - b < a - font_size { below } else { above }.clone()),
            (Some((_, glyph)), None) | (None, Some((_, glyph))) => Some(glyph.clone()),
            (None, None) => None,
        }
    }
    /// The font sizes made for `c`, from the smallest.
    pub fn font_sizes(&self, c: char) -> Vec<FontSize> {
        self.state().glyphs.get(&c).map(|sizes| sizes.keys().copied().collect()).unwrap_or_default()
    }

    /// The glyph to draw `c` for a text of `pixels` on the screen (the height of a line without its gap).
    ///
    /// Its font size is [`RasterSize::for_pixels`], made the first time with [`RasterSize::Fixed`]. With [`RasterSize::Screen`],
    /// while it isn't made: the closest font size made, until the text was shown at this size for [`Self::auto_raster_delay`]
    /// (then it is made). The first glyph of a char is always made at once.
    pub fn glyph_for_pixels(&self, c: char, pixels: float) -> Glyph {
        let font_size = self.inner.raster.for_pixels(pixels);
        if matches!(self.inner.raster, RasterSize::Fixed(_)) {
            return self.glyph(c, font_size);
        }
        if let Some(glyph) = self.get_glyph(c, font_size) {
            return glyph;
        }
        let Some(closest) = self.closest_glyph(c, font_size) else {
            return self.glyph(c, font_size);
        };
        let Some(delay) = self.inner.auto_raster_delay else {
            return closest;
        };
        let now = Time::since_launch();
        let since = {
            let mut state = self.state();
            let (since, last) = state.wanted.entry(font_size).or_insert((now, now));
            // Not asked for a while: it starts again.
            if now - *last > delay {
                *since = now;
            }
            *last = now;
            *since
        };
        if now - since >= delay {
            self.state().wanted.remove(&font_size);
            self.glyph(c, font_size)
        } else {
            closest
        }
    }

    fn rasterize(&self, c: char, font_size: FontSize) -> Glyph {
        let inner = &*self.inner;
        let scale = font_size as f32;
        let id = inner.font.glyph_id(c);
        let advance = inner.font.as_scaled(scale).h_advance(id) as float;
        let empty = || Glyph { char: c, font_size, metrics: GlyphMetrics { advance, bounds: Rect2::new(Vec2::ZERO, Vec2::ZERO) }, texture: Texture::transparent_pixel() };
        let Some(outline) = inner.font.outline_glyph(id.with_scale_and_position(scale, ab_glyph::point(0., 0.))) else {
            return empty();
        };
        let bounds = outline.px_bounds();
        let size = vec2i(bounds.width().round() as int, bounds.height().round() as int);
        if size.x <= 0 || size.y <= 0 {
            return empty();
        }
        // Top row first, like the outline.
        let mut pixels = vec![RgbaU8::new(255, 255, 255, 0); size.area_usize()];
        outline.draw(|x, y, coverage| {
            if let Some(pixel) = pixels.get_mut(y as usize * size.x as usize + x as usize) {
                pixel.a = (coverage.clamp(0., 1.) * 255.).round() as u8;
            }
        });
        let texture = Texture::<RgbaU8>::new(size);
        texture.write_pixels(Rect2i::new(Vec2i::ZERO, size), &pixels);
        // ab_glyph: y down from the baseline. Here: y up.
        let pos = vec2(bounds.min.x as float, -(bounds.max.y as float));
        Glyph { char: c, font_size, metrics: GlyphMetrics { advance, bounds: Rect2::new(pos, vec2(size.x as float, size.y as float)) }, texture }
    }

    /// The measures of `c` in font units: read from the font the first time only.
    fn unscaled_glyph_metrics(&self, c: char) -> GlyphMetrics {
        let font = &self.inner.font;
        *self.state().unscaled.entry(c).or_insert_with(|| {
            let id = font.glyph_id(c);
            // The outline is in font units, y up: no rasterization, no gpu.
            let bounds = match font.outline(id) {
                Some(outline) => {
                    let (min, max) = (outline.bounds.min, outline.bounds.max);
                    Rect2::new(vec2(min.x as float, min.y as float), vec2((max.x - min.x) as float, (max.y - min.y) as float))
                }
                None => Rect2::new(Vec2::ZERO, Vec2::ZERO),
            };
            GlyphMetrics { advance: font.h_advance_unscaled(id) as float, bounds }
        })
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
        let scale = self.scaled(size).scale_factor().horizontal as float;
        let GlyphMetrics { advance, bounds } = self.unscaled_glyph_metrics(c);
        GlyphMetrics { advance: advance * scale, bounds: Rect2::new(bounds.pos * scale, bounds.size * scale) }
    }

    fn kerning(&self, left: char, right: char, size: float) -> float {
        let font = self.scaled(size);
        font.kern(font.glyph_id(left), font.glyph_id(right)) as float
    }
}


stack_extension! {
    /// The stack of the font of the next texts: `Draw.push_font(font)`, then `Draw.pop_font()`. Changing the font never splits a draw call.
    pub stack(Font) {
        FontStackPush::push_font(font: Font => font);
        FontStackDup::dup_font;
        FontStackPop::pop_font -> Font;
        FontStackScope::{scope_font, scope_font_fn, with_font};
        FontStackExtension;
    }
}


#[cfg(test)]
mod ttf_tests {
    use super::*;

    #[test]
    fn cached_metrics_are_the_ones_of_the_font() {
        let font = Font::hexga_pixel();
        for size in [1., 13.5, 64.] {
            let scaled = font.scaled(size);
            for c in "Ag é\u{10FFFF}".chars() {
                // Read from the font, then from the cache.
                for _ in 0..2 {
                    let metrics = font.glyph_metrics(c, size);
                    assert!((metrics.advance - scaled.h_advance(scaled.glyph_id(c)) as float).abs() < 1e-4);
                    let bounds = font.inner.font.outline(scaled.glyph_id(c)).map(|outline| outline.bounds);
                    let height = bounds.map_or(0., |bounds| (bounds.max.y - bounds.min.y) * scaled.scale_factor().vertical);
                    assert!((metrics.bounds.size.y - height as float).abs() < 1e-4);
                }
            }
        }
    }

    #[test]
    fn raster_sizes_are_exact_when_small_then_8_for_each_doubling() {
        assert_eq!(RasterSize::bucket(0.2), 1);
        assert_eq!(RasterSize::bucket(13.4), 13);
        assert_eq!(RasterSize::bucket(24.), 24);
        assert_eq!(RasterSize::bucket(33.), 32);
        assert_eq!(RasterSize::bucket(35.), 36);
        assert_eq!(RasterSize::bucket(70.), 72);
        assert_eq!(RasterSize::bucket(100_000.), RasterSize::MAX);
        assert_eq!(RasterSize::Fixed(17).for_pixels(300.), 17);
    }
}
