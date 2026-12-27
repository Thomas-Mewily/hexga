//! [`TextureAnimation`]: an animation of textures, in one of the formats it is loaded from.
use super::*;
use hexga::encoding::DeducedExtension;
use hexga::animation::{AnimationFile, Gif};

/// An animation of textures, in the format it was loaded from, and saved back in:
///
/// | Variant | Files |
/// |---|---|
/// | [`Self::Gif`] | `.gif` |
/// | [`Self::Texture`] | `.png`, `.jpg`... (a single frame, lasting one second) |
/// | [`Self::SpriteSheet`] | a data file (`.ron`, `.json`...) and the images it refers to (see [`SpriteSheetFile`]) |
/// | `Aseprite` | `.aseprite`, `.ase` (with the `aseprite` feature) |
///
/// Its value is the current frame, a [`TextureRegion`] (cheap to clone): drawn on a rectangle with
/// `Draw.quad().rect(rect).texture(..)`, or on its own one (one unit for each pixel) as a [`Drawable`].
///
/// Loaded and saved as one file ([`Load`], [`Save`]), and as an animation of a pack folder ([`AnimationFile`]): see
/// [`SpriteAnimation`]. Loading it needs the gpu (it makes textures).
#[derive(Clone, PartialEq, Debug)]
pub enum TextureAnimation {
    /// One texture for each frame.
    Gif(AnimationModel<TextureRegion>),
    /// A single frame.
    Texture(TextureRegion),
    SpriteSheet(SpriteSheet),
    /// The file (saved as it was loaded), and its frames.
    #[cfg(feature = "aseprite")]
    Aseprite(Aseprite, AnimationModel<TextureRegion>),
}

/// The duration of a [`TextureAnimation::Texture`].
const IMAGE_DURATION: Duration = Duration::from_secs(1.);

const GIF: &extension = "gif";
#[cfg(feature = "aseprite")]
const ASEPRITE: [&extension; 2] = ["aseprite", "ase"];

fn is_gif(extension: Option<&extension>) -> bool {
    extension == Some(GIF)
}
fn is_aseprite(extension: Option<&extension>) -> bool {
    #[cfg(feature = "aseprite")]
    return extension.is_some_and(|e| ASEPRITE.iter().any(|aseprite| *aseprite == e));
    #[cfg(not(feature = "aseprite"))]
    return false;
}
fn is_data(extension: Option<&extension>) -> bool {
    extension.is_some_and(|e| hexga::encoding::FormatMarkup::ALL.iter().any(|format| format.extension() == e))
}
fn is_image(extension: Option<&extension>) -> bool {
    extension.is_some_and(|e| Image::load_custom_extensions().any(|image| image == e))
}

/// The formats a [`TextureAnimation`] converts to (see [`TextureAnimation::converted`]). An Aseprite file can only be read.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TextureAnimationFormat {
    /// Saved as a `.gif`.
    Gif,
    /// The first frame only.
    Texture,
    /// A data file and one image with every frame.
    SpriteSheet,
}

impl TextureAnimation {
    /// The same animation in another format: saved (see [`Save`]) in it.
    ///
    /// Each target is also a [`TryFrom`] of `&TextureAnimation`: [`Gif`], [`TextureRegion`] (the first frame),
    /// [`SpriteSheet`], and `AnimationModel<Image>` (the frames read back from the gpu).
    pub fn converted(&self, format: TextureAnimationFormat) -> EncodeResult<Self> {
        Ok(match format {
            TextureAnimationFormat::Gif => Self::Gif(self.into()),
            TextureAnimationFormat::Texture => Self::Texture(self.try_into()?),
            TextureAnimationFormat::SpriteSheet => Self::SpriteSheet(self.try_into()?),
        })
    }
}

/// The frames as parts of textures, whatever the format.
impl From<&TextureAnimation> for AnimationModel<TextureRegion> {
    fn from(animation: &TextureAnimation) -> Self {
        match animation {
            TextureAnimation::Gif(model) => model.clone(),
            TextureAnimation::Texture(region) => AnimationModel::from_values([region.clone_handle()], IMAGE_DURATION),
            TextureAnimation::SpriteSheet(sheet) => sheet.animation().clone(),
            #[cfg(feature = "aseprite")]
            TextureAnimation::Aseprite(_, model) => model.clone(),
        }
    }
}

/// The frames as images, read back from the gpu.
impl TryFrom<&TextureAnimation> for AnimationModel<Image> {
    type Error = EncodeError;

    fn try_from(animation: &TextureAnimation) -> EncodeResult<Self> {
        let model = AnimationModel::<TextureRegion>::from(animation);
        let mut images = AnimationModel::new().with_repeat(model.repeat()).with_ping_pong(model.ping_pong());
        for frame in model.frames() {
            images.push_value(read_back(&frame.value)?, frame.duration);
        }
        Ok(images)
    }
}

impl TryFrom<&TextureAnimation> for Gif {
    type Error = EncodeError;

    fn try_from(animation: &TextureAnimation) -> EncodeResult<Self> {
        AnimationModel::<Image>::try_from(animation).map(Gif)
    }
}

/// The first frame.
impl TryFrom<&TextureAnimation> for TextureRegion {
    type Error = EncodeError;

    fn try_from(animation: &TextureAnimation) -> EncodeResult<Self> {
        let model = AnimationModel::<TextureRegion>::from(animation);
        model.frames().first().map(|frame| frame.value.clone_handle()).ok_or_else(|| EncodeError::custom("The animation has no frame"))
    }
}

/// A sprite sheet is cloned. The frames of the other formats are read back from the gpu into one new texture.
impl TryFrom<&TextureAnimation> for SpriteSheet {
    type Error = EncodeError;

    fn try_from(animation: &TextureAnimation) -> EncodeResult<Self> {
        match animation {
            TextureAnimation::SpriteSheet(sheet) => Ok(sheet.clone()),
            _ => AnimationModel::<Image>::try_from(animation).map(|images| SpriteSheet::from(&images)),
        }
    }
}

/// The pixels of the region.
fn read_back(region: &TextureRegion) -> EncodeResult<Image> {
    let image = Image::try_from(&region.texture)?;
    let rect = region.rect;
    let rect = Rect2i::new(vec2i(rect.pos.x.round() as int, rect.pos.y.round() as int), region.texture_size());
    Ok(match rect == Rect2i::new(Vec2i::ZERO, image.size()) {
        true => image,
        false => image.subimage(rect),
    })
}

/// The frames as textures.
fn to_textures(images: &AnimationModel<Image>) -> AnimationModel<TextureRegion> {
    images.map_ref(|image| TextureRegion::whole(Texture::from(image)))
}

impl From<Gif> for TextureAnimation {
    fn from(gif: Gif) -> Self {
        Self::Gif(to_textures(&gif))
    }
}
impl From<SpriteSheet> for TextureAnimation {
    fn from(sheet: SpriteSheet) -> Self {
        Self::SpriteSheet(sheet)
    }
}
impl From<Texture> for TextureAnimation {
    fn from(texture: Texture) -> Self {
        Self::Texture(TextureRegion::whole(texture))
    }
}
#[cfg(feature = "aseprite")]
impl From<Aseprite> for TextureAnimation {
    fn from(aseprite: Aseprite) -> Self {
        let textures = to_textures(aseprite.animation());
        Self::Aseprite(aseprite, textures)
    }
}

impl IAnimationModel for TextureAnimation {
    type Value = TextureRegion;
    fn duration(&self) -> Duration {
        match self {
            Self::Gif(model) => model.duration(),
            Self::Texture(_) => IMAGE_DURATION,
            Self::SpriteSheet(sheet) => sheet.duration(),
            #[cfg(feature = "aseprite")]
            Self::Aseprite(_, model) => model.duration(),
        }
    }
    fn repeat(&self) -> bool {
        match self {
            Self::Gif(model) => model.repeat(),
            Self::Texture(_) => true,
            Self::SpriteSheet(sheet) => sheet.repeat(),
            #[cfg(feature = "aseprite")]
            Self::Aseprite(_, model) => model.repeat(),
        }
    }
    fn value_at(&self, time: Duration) -> Option<TextureRegion> {
        match self {
            Self::Gif(model) => model.value_at(time),
            Self::Texture(region) => Some(region.clone_handle()),
            Self::SpriteSheet(sheet) => sheet.value_at(time),
            #[cfg(feature = "aseprite")]
            Self::Aseprite(_, model) => model.value_at(time),
        }
    }
}

impl Load for TextureAnimation {
    fn load_custom_extensions() -> impl Iterator<Item = &'static extension> {
        let aseprite: &[&extension] = {
            #[cfg(feature = "aseprite")]
            {
                &ASEPRITE
            }
            #[cfg(not(feature = "aseprite"))]
            {
                &[]
            }
        };
        // `gif` first: the prefered one
        std::iter::once(GIF).chain(Image::load_custom_extensions().filter(|e| *e != GIF)).chain(aseprite.iter().copied())
    }

    /// A data file is a [`SpriteSheet`] (its textures are relative to it).
    fn load_from_fs_at<P: AsRef<Path>>(path: P) -> FileResult<Self> {
        let path = path.as_ref();
        if is_data(path.extension().and_then(|e| e.to_str())) {
            return SpriteSheet::load_from_fs_at(path).map(Self::SpriteSheet);
        }
        let bytes = Fs.read_bytes_at(path).map_err(|e| FileError::new(e).with_path(Some(path.to_path_buf())))?;
        Self::load_from_bytes_at(&bytes, path)
    }

    fn load_from_reader_with_custom_extension<R>(reader: R, extension: Option<&extension>) -> EncodeResult<Self>
    where
        R: std::io::Read,
    {
        if extension.is_none() || is_gif(extension) {
            return Gif::load_from_reader_with_custom_extension(reader, Some(GIF)).map(Self::from);
        }
        #[cfg(feature = "aseprite")]
        if is_aseprite(extension) {
            return Aseprite::load_from_reader_with_custom_extension(reader, extension).map(Self::from);
        }
        Texture::load_from_reader_with_custom_extension(reader, extension).map(Self::from)
    }
}

impl Save for TextureAnimation {
    fn save_custom_extensions() -> impl Iterator<Item = &'static extension> {
        Self::load_custom_extensions()
    }

    /// In a data file, saved as a [`SpriteSheet`] (converted when it is another format), with the image it refers to.
    fn save_to_fs_at<P: AsRef<Path>>(&self, path: P) -> FileResult {
        let path = path.as_ref();
        if is_data(path.extension().and_then(|e| e.to_str())) {
            let sheet = SpriteSheet::try_from(self).map_err(|e| EncodeError::custom(e.to_string()).at_path(Some(path.to_path_buf())))?;
            return sheet.save_to_fs_at(path);
        }
        let bytes = self.save_to_bytes_at(path)?;
        Fs.write_bytes_at(path, bytes).map_err(|e| FileError::new(e).with_path(Some(path.to_path_buf())))
    }

    /// A gif has all the frames, an image the first one, an Aseprite file only an Aseprite animation.
    fn save_to_writer_with_custom_extension<'ext, W>(&self, writer: W, extension: Option<&'ext extension>) -> EncodeResult<DeducedExtension<'ext>>
    where
        W: std::io::Write,
    {
        if extension.is_none() || is_gif(extension) {
            return Gif::try_from(self)?.save_to_writer_with_custom_extension(writer, Some(GIF)).map(|_| GIF.into());
        }
        if is_aseprite(extension) {
            #[cfg(feature = "aseprite")]
            if let Self::Aseprite(aseprite, _) = self {
                return aseprite.save_to_writer_with_custom_extension(writer, extension);
            }
            return Err(EncodeError::custom("Only an animation loaded from an Aseprite file is saved as an Aseprite file"));
        }
        let images = AnimationModel::<Image>::try_from(self)?;
        let first = images.frames().first().ok_or_else(|| EncodeError::custom("No frame to save as an image"))?;
        first.value.save_to_writer_with_custom_extension(writer, extension)
    }
}

impl AnimationFile for TextureAnimation {
    fn animation_file_extensions() -> impl Iterator<Item = &'static extension> {
        Self::load_custom_extensions().chain(hexga::encoding::FormatMarkup::ALL.iter().map(|format| format.extension()))
    }
    fn animation_file_extension(&self) -> &'static extension {
        match self {
            Self::Gif(_) => GIF,
            Self::Texture(_) => "png",
            Self::SpriteSheet(_) => hexga::encoding::FormatMarkup::PREFERED.extension(),
            #[cfg(feature = "aseprite")]
            Self::Aseprite(..) => ASEPRITE[0],
        }
    }
    fn load_animation_file(path: &Path) -> FileResult<Self> {
        Self::load_from_fs_at(path)
    }
    fn save_animation_file(&self, path: &Path) -> FileResult {
        self.save_to_fs_at(path)
    }
}

/// [`TextureAnimation`] in a binary format: each variant says what it is, with the bytes of its file.
#[cfg(feature = "serde")]
#[derive(Serialize, Deserialize)]
#[serde(rename = "TextureAnimation", rename_all = "snake_case")]
enum BinaryTextureAnimation<Sheet> {
    Gif(Vec<u8>),
    /// A png.
    Texture(Vec<u8>),
    SpriteSheet(Sheet),
    /// Last: without the `aseprite` feature, the other ones are still read.
    Aseprite(Vec<u8>),
}

/// In a format made to be read, a sprite sheet is serialized as its file (see [`SpriteSheetFile`]), the other ones as a
/// data URL of their file. A binary format also tells the variant. The frames are read back from the gpu.
#[cfg(feature = "serde")]
impl Serialize for TextureAnimation {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use hexga::encoding::UrlSerializer;
        use serde::ser::Error;
        if !serializer.is_human_readable() {
            let bytes = |extension| self.save_to_bytes_with_extension(Some(extension)).map(|(bytes, _)| bytes).map_err(S::Error::custom);
            let animation = match self {
                Self::SpriteSheet(sheet) => BinaryTextureAnimation::SpriteSheet(sheet),
                Self::Gif(_) => BinaryTextureAnimation::Gif(bytes(GIF)?),
                Self::Texture(_) => BinaryTextureAnimation::Texture(bytes("png")?),
                #[cfg(feature = "aseprite")]
                Self::Aseprite(..) => BinaryTextureAnimation::Aseprite(bytes(ASEPRITE[0])?),
            };
            return animation.serialize(serializer);
        }
        match self {
            Self::SpriteSheet(sheet) => sheet.serialize(serializer),
            #[cfg(feature = "aseprite")]
            Self::Aseprite(aseprite, _) => aseprite.serialize(serializer),
            Self::Texture(_) => {
                let images = AnimationModel::<Image>::try_from(self).map_err(S::Error::custom)?;
                let image = images.frames().first().map(|frame| &frame.value).ok_or_else(|| S::Error::custom("No frame"))?;
                serializer.serialize_with_encoding(image)
            }
            Self::Gif(_) => Gif::try_from(self).map_err(S::Error::custom)?.serialize(serializer),
        }
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for TextureAnimation {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use hexga::encoding::FromUrl;
        use serde::de::Error;

        if !deserializer.is_human_readable() {
            let animation = match BinaryTextureAnimation::<SpriteSheet>::deserialize(deserializer)? {
                BinaryTextureAnimation::Gif(bytes) => Gif::load_from_bytes_with_extension(&bytes, Some(GIF)).map(Self::from),
                BinaryTextureAnimation::Texture(bytes) => Texture::load_from_bytes_with_extension(&bytes, Some("png")).map(Self::from),
                BinaryTextureAnimation::SpriteSheet(sheet) => Ok(Self::SpriteSheet(sheet)),
                #[cfg(feature = "aseprite")]
                BinaryTextureAnimation::Aseprite(bytes) => Aseprite::load_from_bytes_with_extension(&bytes, Some(ASEPRITE[0])).map(Self::from),
                #[cfg(not(feature = "aseprite"))]
                BinaryTextureAnimation::Aseprite(_) => return Err(D::Error::custom("An Aseprite animation needs the `aseprite` feature")),
            };
            return animation.map_err(D::Error::custom);
        }

        #[derive(Deserialize)]
        #[serde(untagged, rename_all = "snake_case")]
        enum Repr {
            Url(String),
            SpriteSheet(SpriteSheetFile),
        }
        match Repr::deserialize(deserializer)? {
            Repr::SpriteSheet(file) => SpriteSheet::from_file(file, Path::new("sprite_sheet")).map(Self::SpriteSheet).map_err(D::Error::custom),
            Repr::Url(url) => {
                if url.starts_with("data:image/gif") {
                    return Gif::from_url(&url).map(Self::from).map_err(D::Error::custom);
                }
                #[cfg(feature = "aseprite")]
                if ASEPRITE.iter().any(|e| url.starts_with(&format!("data:image/{e}"))) {
                    return Aseprite::from_url(&url).map(Self::from).map_err(D::Error::custom);
                }
                Texture::from_url(&url).map(Self::from).map_err(D::Error::custom)
            }
        }
    }
}
