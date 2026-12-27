//! [`Font`]: the font of the font stack. An outline font (`.ttf`, `.otf`, `.woff`, `.woff2`), rasterized or drawn from signed
//! distance fields, or a texture font (see [`BitmapFontFile`]).
use crate::*;
use crate::texture::Texture;
use super::bitmap::BitmapFont;
use super::outline::{OutlineFont, OutlineFormat, OUTLINE_EXTENSIONS};
use hexga::encoding::{DeducedExtension, FromUrl};
use std::cell::OnceCell;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// How the chars of a [`Font`] are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum FontRender {
    /// A texture for each char and font size (see [`RasterSize`]).
    #[default]
    Raster,
    /// One multi-channel signed distance field for each char, drawn sharp at any size by a shader. For an outline font: a
    /// texture font is drawn as it is.
    #[cfg(feature = "font_sdf")]
    Sdf,
}

/// How a [`Font`] is drawn: everything but its chars.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontSettings {
    pub render: FontRender,
    /// At which size its chars are rasterized, with [`FontRender::Raster`].
    pub raster: RasterSize,
    /// With [`RasterSize::Screen`], the biggest font size made for a text on the screen (see [`RasterSize::for_screen`]). `None`:
    /// the one of every font, [`RasterSize::max`].
    pub max_raster: Option<FontSize>,
    /// How its textures are read. `None`: with the current sampler.
    pub sampler: Option<Sampler>,
    /// With [`RasterSize::Screen`], how long a text must be shown at a font size not made yet before it is made: until then,
    /// the closest font size made is drawn (scaled). Avoids making a font size for each frame of a text that grows. `None`:
    /// never, only the first font size of a char is made (then scaled).
    pub auto_raster_delay: Option<Time>,
    /// See [`IFont::continuity`].
    pub continuity: Continuity,
    /// See [`IFont::hint_size`].
    pub hint_size: Option<FontSize>,
}

impl FontSettings {
    pub const DEFAULT_AUTO_RASTER_DELAY: Time = Time::from_secs(0.25);

    /// Rasterized at the size of the text on the screen, at any size: the settings of a font that is read.
    pub const SMOOTH: Self = Self {
        render: FontRender::Raster,
        raster: RasterSize::Screen,
        max_raster: None,
        sampler: None,
        auto_raster_delay: Some(Self::DEFAULT_AUTO_RASTER_DELAY),
        continuity: Continuity::Continuous,
        hint_size: None,
    };

    /// A pixel font whose line is `size` pixels high: rasterized once at this size, read with [`Sampler::NEAREST`], drawn at a
    /// whole number of times its size, on whole pixels. The settings of a texture font.
    pub const fn pixel(size: FontSize) -> Self {
        Self {
            render: FontRender::Raster,
            raster: RasterSize::Fixed(size),
            max_raster: None,
            sampler: Some(Sampler::NEAREST),
            auto_raster_delay: Some(Self::DEFAULT_AUTO_RASTER_DELAY),
            continuity: Continuity::Discrete,
            hint_size: Some(size),
        }
    }

    pub const fn with_render(self, render: FontRender) -> Self {
        Self { render, ..self }
    }
    pub const fn with_raster_size(self, raster: RasterSize) -> Self {
        Self { raster, ..self }
    }
    pub const fn with_max_raster(self, max_raster: Option<FontSize>) -> Self {
        Self { max_raster, ..self }
    }
    pub const fn with_sampler(self, sampler: Option<Sampler>) -> Self {
        Self { sampler, ..self }
    }
    pub const fn with_auto_raster_delay(self, auto_raster_delay: Option<Time>) -> Self {
        Self { auto_raster_delay, ..self }
    }
    pub const fn with_continuity(self, continuity: Continuity) -> Self {
        Self { continuity, ..self }
    }
    pub const fn with_hint_size(self, hint_size: Option<FontSize>) -> Self {
        Self { hint_size, ..self }
    }
}
impl Default for FontSettings {
    /// [`Self::SMOOTH`]
    fn default() -> Self {
        Self::SMOOTH
    }
}

/// The font of the font stack ([`FontStackExtension`]). A handle: [`CloneHandle::clone_handle`] shares it (and its glyphs).
///
/// - An outline font, loaded from a `.ttf` or `.otf` file (`.woff` and `.woff2` with the `font_woff2` feature):
///   `Font::load("font.ttf")`. Rasterized at the size of the text on the screen ([`FontSettings::SMOOTH`]), or drawn from
///   signed distance fields ([`FontRender::Sdf`], with the `font_sdf` feature).
/// - A texture font: its chars drawn in an image, described by a data file (see [`BitmapFontFile`]): `Font::load("font.ron")`.
///   Drawn as a pixel font ([`FontSettings::pixel`]).
///
/// The `size` of its metrics ([`GetFontMetrics`]) is the height of a line without its gap (the ascent plus the descent), in any
/// unit: the one of the current matrix when drawn. How it is drawn is its [`FontSettings`]: another one is a new font that
/// shares the chars ([`Self::with_settings`]).
///
/// A [`Glyph`] is a char made at a [`FontSize`] (in pixels): made the first time it is asked ([`Font::glyph`]), then kept.
/// Making one needs the gpu, measuring doesn't.
///
/// [`Font::default`] is [`Font::hexga_pixel`].
#[derive(Clone)]
pub struct Font {
    inner: Arc<FontInner>,
}
impl CloneHandle for Font {}

struct FontInner {
    source: FontSource,
    settings: FontSettings,
    state: Mutex<FontState>,
}

/// Where the chars come from.
#[derive(Clone)]
enum FontSource {
    Outline(Arc<OutlineFont>),
    Bitmap(Arc<BitmapFont>),
}

#[derive(Default)]
struct FontState {
    /// The glyphs made, for each char, by font size.
    glyphs: HashMap<char, BTreeMap<FontSize, Glyph>>,
    /// The font sizes asked by [`IFont::glyph_for_pixels`] but not made yet: since when, and when it was last asked.
    wanted: HashMap<FontSize, (Time, Time)>,
    /// The signed distance field of each char.
    #[cfg(feature = "font_sdf")]
    sdf: HashMap<char, Glyph>,
}

impl Font {
    fn new(source: FontSource, settings: FontSettings) -> Self {
        Self { inner: Arc::new(FontInner { source, settings, state: Mutex::new(FontState::default()) }) }
    }

    /// A texture font: the chars of `image` described by `file` (its [`BitmapFontFile::texture`] isn't read), drawn as a pixel
    /// font ([`FontSettings::pixel`]).
    pub fn from_bitmap(file: BitmapFontFile, image: Image) -> EncodeResult<Self> {
        let font = BitmapFont::new(file, image).map_err(EncodeError::custom)?;
        let settings = FontSettings::pixel(font.line_height());
        Ok(Self::new(FontSource::Bitmap(Arc::new(font)), settings))
    }

    /// A texture font: `data` is the path of the data file, its image is relative to it.
    fn from_bitmap_file(file: BitmapFontFile, data: &Path) -> FileResult<Self> {
        let error = |reason: String| EncodeError::custom(reason).at_path(Some(data.to_path_buf()));
        let dir = data.parent().unwrap_or(Path::new(""));
        let image = match file.texture.as_deref() {
            Some(url) if url.starts_with("data:") => Image::from_url(url).map_err(|e| error(e.to_string()))?,
            Some(texture) => Image::load_from_fs_at(dir.join(texture))?,
            // The image with the same name: `pixel.png` for `pixel.ron`.
            None => {
                let same_name = Image::load_custom_extensions().map(|extension| data.with_extension(extension)).find(|path| matches!(Fs.file_type_at(path), Ok(Some(hexga::io::FileKind::File))));
                Image::load_from_fs_at(same_name.ok_or_else(|| error("A texture font has no `texture`, and no image with the same name".to_owned()))?)?
            }
        };
        let font = BitmapFont::new(file, image).map_err(error)?;
        let settings = FontSettings::pixel(font.line_height());
        Ok(Self::new(FontSource::Bitmap(Arc::new(font)), settings))
    }

    /// The pixel font of Hexga, by Thomas Mewily, under the CC BY-SA 4.0 license (see `license.txt` next to it).
    ///
    /// A pixel font ([`FontSettings::pixel`]): rasterized once with one texel for each of its pixels, read with
    /// [`Sampler::NEAREST`], drawn at a whole number of times its size on whole pixels: it stays sharp. The same font is
    /// shared by every call. `Font::hexga_pixel().with_settings(FontSettings::SMOOTH)` is the same font, smooth at any size.
    pub fn hexga_pixel() -> Self {
        // A font holds gpu textures, which aren't `Send` on every target (ex: the web): one for each thread.
        thread_local! {
            static FONT: OnceCell<Font> = const { OnceCell::new() };
        }
        FONT.with(|font| {
            font.get_or_init(|| {
                let outline = OutlineFont::from_bytes(Vec::from(include_bytes!("hexga-pixel.ttf").as_slice())).expect("the font of Hexga is valid");
                // 11 pixels of the font for each em (2048 units: a pixel is 2048 / 11 units).
                const PIXELS_PER_EM: f32 = 11.;
                let (em, line) = outline.line_units();
                let pixels = line * PIXELS_PER_EM / em;
                let hint = pixels.round() as FontSize;
                // A line is a bit less than 17 pixels high: rasterized at 17, a pixel of the font is exactly a texel.
                //
                // Not scaled here for the screen: its size on the screen is chosen when it is drawn, a whole number of times its
                // line, the closest to the size asked (see `IFontExt::draw_size`). Bigger on a bigger screen: ask for a size that
                // depends on the screen (like the texts of `hexga_ui`, from the size of the monitor).
                let outline = outline.with_scale(pixels / hint as f32);
                Font::new(FontSource::Outline(Arc::new(outline)), FontSettings::pixel(hint))
            })
            .clone_handle()
        })
    }

    /// How it is drawn.
    pub fn settings(&self) -> FontSettings {
        self.inner.settings
    }
    /// The same chars, drawn with `settings`. A new font: its glyphs are made again.
    pub fn with_settings(&self, settings: FontSettings) -> Self {
        Self::new(self.inner.source.clone(), settings)
    }
    /// See [`FontSettings::render`].
    pub fn with_render(&self, render: FontRender) -> Self {
        self.with_settings(self.settings().with_render(render))
    }
    /// See [`FontSettings::raster`].
    pub fn with_raster_size(&self, raster: RasterSize) -> Self {
        self.with_settings(self.settings().with_raster_size(raster))
    }
    /// See [`FontSettings::max_raster`].
    pub fn with_max_raster(&self, max_raster: impl Into<Option<FontSize>>) -> Self {
        self.with_settings(self.settings().with_max_raster(max_raster.into()))
    }
    /// See [`FontSettings::sampler`].
    pub fn with_sampler(&self, sampler: impl Into<Option<Sampler>>) -> Self {
        self.with_settings(self.settings().with_sampler(sampler.into()))
    }
    /// See [`FontSettings::auto_raster_delay`].
    pub fn with_auto_raster_delay(&self, delay: impl Into<Option<Time>>) -> Self {
        self.with_settings(self.settings().with_auto_raster_delay(delay.into()))
    }
    /// See [`IFont::continuity`].
    pub fn with_continuity(&self, continuity: Continuity) -> Self {
        self.with_settings(self.settings().with_continuity(continuity))
    }
    /// See [`IFont::hint_size`].
    pub fn with_hint_size(&self, hint_size: impl Into<Option<FontSize>>) -> Self {
        self.with_settings(self.settings().with_hint_size(hint_size.into()))
    }

    /// The data file of a texture font.
    pub fn bitmap_file(&self) -> Option<&BitmapFontFile> {
        match &self.inner.source {
            FontSource::Bitmap(font) => Some(font.file()),
            FontSource::Outline(_) => None,
        }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, FontState> {
        self.inner.state.lock().unwrap_or_else(|poison| poison.into_inner())
    }

    /// The font size of a glyph: a texture font has one, the height of its line.
    fn font_size(&self, font_size: FontSize) -> FontSize {
        match &self.inner.source {
            FontSource::Bitmap(font) => font.line_height(),
            FontSource::Outline(_) => Ord::max(font_size, 1),
        }
    }

    /// The glyph of `c` rasterized at `font_size` pixels, made the first time (a texture font has one size, the height of its
    /// line).
    pub fn glyph(&self, c: char, font_size: FontSize) -> Glyph {
        let font_size = self.font_size(font_size);
        if let Some(glyph) = self.get_glyph(c, font_size) {
            return glyph;
        }
        let glyph = match &self.inner.source {
            FontSource::Outline(font) => {
                // A pixel font: each pixel fully drawn, or not.
                let binarize = self.inner.settings.continuity == Continuity::Discrete && self.inner.settings.hint_size.is_some();
                font.rasterize(c, font_size, binarize)
            }
            FontSource::Bitmap(font) => font.glyph(c),
        };
        self.state().glyphs.entry(c).or_default().insert(font_size, glyph.clone());
        glyph
    }
    /// The glyph of `c` at `font_size` pixels, if it was made.
    pub fn get_glyph(&self, c: char, font_size: FontSize) -> Option<Glyph> {
        let font_size = self.font_size(font_size);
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

    /// Drawn from signed distance fields.
    fn is_sdf(&self) -> bool {
        #[cfg(feature = "font_sdf")]
        if self.inner.settings.render == FontRender::Sdf {
            return matches!(self.inner.source, FontSource::Outline(_));
        }
        false
    }

    /// The signed distance field of `c`, made the first time.
    #[cfg(feature = "font_sdf")]
    fn sdf_glyph(&self, font: &OutlineFont, c: char) -> Glyph {
        if let Some(glyph) = self.state().sdf.get(&c) {
            return glyph.clone();
        }
        let glyph = font.sdf_glyph(c);
        self.state().sdf.insert(c, glyph.clone());
        glyph
    }

    /// With [`RasterSize::Screen`], the glyph made at the font size of `pixels`, or the closest one while it waits for
    /// [`FontSettings::auto_raster_delay`]. The first glyph of a char is always made at once.
    fn raster_glyph_for_pixels(&self, c: char, pixels: float) -> Glyph {
        let settings = self.inner.settings;
        let font_size = settings.raster.for_pixels(pixels, settings.max_raster.unwrap_or_else(RasterSize::max));
        if matches!(settings.raster, RasterSize::Fixed(_)) {
            return self.glyph(c, font_size);
        }
        if let Some(glyph) = self.get_glyph(c, font_size) {
            return glyph;
        }
        let Some(closest) = self.closest_glyph(c, font_size) else {
            return self.glyph(c, font_size);
        };
        let Some(delay) = settings.auto_raster_delay else {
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
        // The wait is for the font size, not for each char: it stays in `wanted` (a few sizes at most, see
        // `RasterSize::bucket`), else every other char of the text would wait again, one after the other.
        if now - since >= delay { self.glyph(c, font_size) } else { closest }
    }
}

impl GetFontMetrics for Font {
    fn font_metrics(&self, size: float) -> FontMetrics {
        match &self.inner.source {
            FontSource::Outline(font) => font.font_metrics(size),
            FontSource::Bitmap(font) => font.font_metrics(size),
        }
    }
    fn glyph_metrics(&self, c: char, size: float) -> GlyphMetrics {
        match &self.inner.source {
            FontSource::Outline(font) => font.glyph_metrics(c, size),
            FontSource::Bitmap(font) => font.glyph_metrics(c, size),
        }
    }
    fn kerning(&self, left: char, right: char, size: float) -> float {
        match &self.inner.source {
            FontSource::Outline(font) => font.kerning(left, right, size),
            FontSource::Bitmap(_) => 0.,
        }
    }
}

impl IFont for Font {
    type Glyph = Glyph;

    /// A texture font has one glyph for each char. An outline font: its signed distance field ([`FontRender::Sdf`]), or the
    /// glyph made at the font size of `pixels` (see [`FontSettings::raster`]).
    fn glyph_for_pixels(&self, c: char, pixels: float) -> Glyph {
        match &self.inner.source {
            FontSource::Bitmap(font) => self.glyph(c, font.line_height()),
            #[cfg(feature = "font_sdf")]
            FontSource::Outline(font) if self.is_sdf() => self.sdf_glyph(font, c),
            FontSource::Outline(_) => self.raster_glyph_for_pixels(c, pixels),
        }
    }
    fn raster_glyph(&self, c: char, font_size: FontSize) -> Glyph {
        self.glyph(c, font_size)
    }
    fn continuity(&self) -> Continuity {
        self.inner.settings.continuity
    }
    fn hint_size(&self) -> Option<FontSize> {
        self.inner.settings.hint_size
    }
    fn sampler(&self) -> Option<Sampler> {
        self.inner.settings.sampler
    }
    fn text_shader(&self, pixels: float) -> Option<ShaderState> {
        #[cfg(feature = "font_sdf")]
        if self.is_sdf() {
            use super::outline::{SDF_FONT_SIZE, SDF_RANGE};
            // How many pixels of the screen the distance from 0 to 1 covers.
            let range = float::max(SDF_RANGE * pixels / SDF_FONT_SIZE as float, 1.);
            let mut params = [GVec4::ZERO; MAX_SHADER_PARAMS];
            params[0] = gvec4(range as Gfloat, 0., 0., 0.);
            return Some(ShaderState { shader: Some(sdf_shader()), params });
        }
        let _ = pixels;
        None
    }
    fn draw_glyph<D: GraphicsDrawer>(&self, drawer: &mut D, glyph: &Glyph, pen: Vec2, size: float) {
        let texture = match &glyph.image {
            GlyphImage::None => return,
            GlyphImage::Texture(texture) => match self.sampler() {
                Some(sampler) => TextureSampled::new(texture.clone_handle(), sampler),
                None => TextureSampled::from(texture.clone_handle()),
            },
            // A distance is read between its texels.
            #[cfg(feature = "font_sdf")]
            GlyphImage::Sdf { texture, .. } => TextureSampled::new(texture.clone_handle(), Sampler::LINEAR),
        };
        let color = drawer.color();
        drawer.quad().rect(glyph.rect_for(pen, size)).texture(texture).color(color);
    }
}

/// Draws a multi-channel signed distance field (see [`GlyphImage::Sdf`]): `param(0).x` is how many pixels of the screen its
/// distance from 0 to 1 covers.
#[cfg(feature = "font_sdf")]
const SDF_WGSL: &str = "
fn median(r: f32, g: f32, b: f32) -> f32 { return max(min(r, g), min(max(r, g), b)); }
fn fragment(in: Fragment) -> vec4<f32> {
    let texel = sample_0(in.uv0).rgb;
    let distance = median(texel.r, texel.g, texel.b) - 0.5;
    let alpha = clamp(distance * param(0).x + 0.5, 0.0, 1.0);
    return vec4<f32>(in.color.rgb, in.color.a * alpha);
}";

/// The shader of the fonts drawn from signed distance fields, made once.
#[cfg(feature = "font_sdf")]
fn sdf_shader() -> Shader {
    // A shader holds a gpu pipeline, which isn't `Send` on every target (ex: the web): one for each thread.
    thread_local! {
        static SHADER: OnceCell<Shader> = const { OnceCell::new() };
    }
    SHADER.with(|shader| shader.get_or_init(|| Shader::wgsl(SDF_WGSL).unwrap_or_else(|e| panic!("the shader of the signed distance fields: {e}"))).clone())
}

impl MediaType for Font {
    fn media_type() -> &'static str {
        "font"
    }
}

/// An outline font: a `.ttf` or `.otf` file (`.woff` and `.woff2` with the `font_woff2` feature), whatever its extension,
/// with [`FontSettings::SMOOTH`]. A texture font: its data file (`.ron`, `.json`... see [`BitmapFontFile`]), its image being
/// relative to it.
impl Load for Font {
    fn load_custom_extensions() -> impl Iterator<Item = &'static extension> {
        OUTLINE_EXTENSIONS.iter().copied()
    }

    fn load_from_fs_at<P: AsRef<Path>>(path: P) -> FileResult<Self> {
        let path = path.as_ref();
        let bytes = Fs.read_bytes_at(path).map_err(|e| FileError::new(e).with_path(Some(path.to_path_buf())))?;
        let outline = path.extension().and_then(|extension| extension.to_str()).is_some_and(|extension| OutlineFormat::from_extension(extension).is_some());
        if outline {
            return Self::load_from_bytes_at(&bytes, path);
        }
        let file = BitmapFontFile::load_from_bytes_at(&bytes, path)?;
        Self::from_bitmap_file(file, path)
    }

    fn load_from_reader_with_custom_extension<R>(mut reader: R, extension: Option<&extension>) -> EncodeResult<Self>
    where
        R: std::io::Read,
    {
        if extension.is_some_and(|extension| OutlineFormat::from_extension(extension).is_none()) {
            return Err(EncodeError::load_unsupported_extension::<Self>(extension.map(|e| e.to_owned().into())));
        }
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes)?;
        Ok(Self::new(FontSource::Outline(Arc::new(OutlineFont::from_bytes(bytes)?)), FontSettings::SMOOTH))
    }
}

/// An outline font writes the bytes it was read from (a `.woff2` stays a `.woff2`), or its `.ttf` / `.otf`. A texture font is
/// saved as its data file (`.ron`, `.json`...), with its image as a data URL.
impl Save for Font {
    fn save_custom_extensions() -> impl Iterator<Item = &'static extension> {
        OUTLINE_EXTENSIONS.iter().copied()
    }

    fn save_to_writer_with_custom_extension<'ext, W>(&self, mut writer: W, extension: Option<&'ext extension>) -> EncodeResult<DeducedExtension<'ext>>
    where
        W: std::io::Write,
    {
        let unsupported = || EncodeError::save_unsupported_extension::<Self>(extension.map(|e| e.to_owned().into()));
        let FontSource::Outline(font) = &self.inner.source else {
            return Err(unsupported());
        };
        let format = match extension {
            Some(extension) => Some(OutlineFormat::from_extension(extension).ok_or_else(unsupported)?),
            None => None,
        };
        writer.write_all(font.file_bytes(format).ok_or_else(unsupported)?)?;
        Ok(match extension {
            Some(extension) => extension.into(),
            None => font.format().extension().into(),
        })
    }
}

/// [`Font`] in a binary format.
#[cfg(feature = "serde")]
#[derive(Serialize, Deserialize)]
#[serde(rename = "Font", rename_all = "snake_case")]
enum BinaryFont {
    /// The bytes of its file.
    Outline(Vec<u8>),
    Bitmap(BitmapFontFile),
}
/// [`Font`] in a format made to be read.
#[cfg(feature = "serde")]
#[derive(Deserialize)]
#[serde(untagged, rename_all = "snake_case")]
enum WrittenFont {
    /// A data URL of its file.
    Url(String),
    Bitmap(BitmapFontFile),
}

/// An outline font is serialized as a data URL of its file (like an [`Image`] is serialized as a data URL of a png), a texture
/// font as its data file with a data URL of its image. Deserialized with the image of a texture font relative to the current
/// directory (see [`Fs`]). The settings aren't serialized.
#[cfg(feature = "serde")]
impl Serialize for Font {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use hexga::encoding::{ToUrl, UrlSerializer};
        match &self.inner.source {
            FontSource::Outline(font) if serializer.is_human_readable() => serializer.serialize_with_encoding_and_extension(self, font.format().extension()),
            FontSource::Outline(font) => BinaryFont::Outline(font.file_bytes(None).unwrap_or_default().to_vec()).serialize(serializer),
            FontSource::Bitmap(font) => {
                let url = font.image().to_url("png").map_err(serde::ser::Error::custom)?;
                let file = BitmapFontFile { texture: Some(url), ..font.file().clone() };
                match serializer.is_human_readable() {
                    true => file.serialize(serializer),
                    false => BinaryFont::Bitmap(file).serialize(serializer),
                }
            }
        }
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Font {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let data = Path::new("font");
        if deserializer.is_human_readable() {
            return match WrittenFont::deserialize(deserializer)? {
                WrittenFont::Url(url) => Self::from_url(&url).map_err(D::Error::custom),
                WrittenFont::Bitmap(file) => Self::from_bitmap_file(file, data).map_err(D::Error::custom),
            };
        }
        match BinaryFont::deserialize(deserializer)? {
            BinaryFont::Outline(bytes) => Self::load_from_reader_with_custom_extension(bytes.as_slice(), None).map_err(D::Error::custom),
            BinaryFont::Bitmap(file) => Self::from_bitmap_file(file, data).map_err(D::Error::custom),
        }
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
        let kind = match &self.inner.source {
            FontSource::Outline(font) => font.format().extension(),
            FontSource::Bitmap(_) => "texture",
        };
        f.debug_struct("Font").field("kind", &kind).field("settings", &self.inner.settings).finish_non_exhaustive()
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
mod tests {
    use super::*;

    #[test]
    fn save_writes_the_bytes_it_was_loaded_from() {
        let bytes = include_bytes!("hexga-pixel.ttf");
        let font = Font::load_from_bytes_with_extension(bytes, Some("ttf")).unwrap();
        assert_eq!(font.settings(), FontSettings::SMOOTH);
        assert_eq!(font.save_to_bytes_with_custom_extension(Some("ttf")).unwrap(), bytes);
        assert!(Font::load_from_bytes_with_extension(b"not a font", Some("ttf")).is_err());
    }

    #[test]
    fn the_pixels_of_hexga_pixel_are_whole_at_its_hint_size() {
        let font = Font::hexga_pixel();
        let hint = font.hint_size().unwrap();
        assert_eq!(hint, 17);
        assert_eq!(font.continuity(), Continuity::Discrete);
        // `A` is 7 x 8 pixels of the font, and moves the pen by 8.
        let a = font.glyph_metrics('A', hint as float);
        assert!((a.advance - 8.).abs() < 0.01, "{a:?}");
        assert!((a.bounds.size - vec2(7., 8.)).length() < 0.01, "{a:?}");
        // Drawn on 40 pixels: on 34, twice its size.
        assert!((font.draw_size(1., 40.) - 34. / 40.).abs() < 1e-5);
        // Never smaller than its size.
        assert!((font.draw_size(1., 5.) - 17. / 5.).abs() < 1e-5);
        assert_eq!(font.with_settings(FontSettings::SMOOTH).draw_size(1., 40.), 1.);
    }

    #[test]
    fn a_no_break_space_is_a_space() {
        let font = Font::hexga_pixel();
        // Not in the font. It is between the thousands in many locales.
        assert_eq!(font.glyph_metrics('\u{a0}', 17.), font.glyph_metrics(' ', 17.));
        assert_ne!(font.glyph_metrics('漢', 17.), font.glyph_metrics(' ', 17.));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn a_texture_font_is_serialized_with_its_image() {
        let image = Image::from_fn(vec2i(8, 4), |p: Vec2i| if p.x >= 4 && p.y >= 1 { ColorU8::rgba(255, 255, 255, 255) } else { ColorU8::rgba(0, 0, 0, 0) });
        let font = Font::from_bitmap(BitmapFontFile::new(BitmapGrid { first: ' ', ..BitmapGrid::new(vec2i(4, 4)) }), image).unwrap();
        assert_eq!(font.hint_size(), Some(4));
        let ron = font.save_to_bytes_with_extension(Some("ron")).unwrap().0;
        let back = Font::load_from_bytes_with_extension(&ron, Some("ron")).unwrap();
        assert_eq!(back.bitmap_file().map(|file| file.grid.clone()), font.bitmap_file().map(|file| file.grid.clone()));
        assert_eq!(back.glyph_metrics('!', 4.), font.glyph_metrics('!', 4.));
    }
}
