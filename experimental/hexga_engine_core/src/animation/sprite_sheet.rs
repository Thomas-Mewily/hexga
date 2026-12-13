//! [`SpriteSheet`]: an animation whose frames are parts of textures, described by a data file (see [`SpriteSheetFile`]).
use super::*;
use hexga::animation::Gif;
use hexga::encoding::{FromUrl, ToUrl};

/// An animation whose frames are parts of textures (a frame of a sprite sheet, a whole image...): a data file (see
/// [`SpriteSheetFile`] for its format) and the images it refers to.
///
/// Saved back as it was loaded: the data file, and the images it refers to that are not there yet (when it is saved
/// elsewhere). Made from images too ([`From`]): they are put together in one image.
///
/// Each frame gets a texture of its own (the ones of its value, not the image of the sheet). So, in the atlas, its edge
/// pixels are repeated around it: drawn scaled, or moved by a fraction of a pixel, it doesn't show the pixels of the
/// frames next to it, even when the sheet has no space between them.
#[derive(Clone, Debug)]
pub struct SpriteSheet {
    file: SpriteSheetFile,
    /// The images, by their path relative to the data file.
    images: Vec<(PathBuf, Asset<Image>)>,
    /// The path of [`Self::images`] that is the image named after the data file (`walk.png` for `walk.ron`).
    same_name: Option<PathBuf>,
    animation: AnimationModel<TextureRegion>,
}

/// Compares the files and the frames.
impl PartialEq for SpriteSheet {
    fn eq(&self, other: &Self) -> bool {
        self.file == other.file && self.animation == other.animation
    }
}

/// The name of the image of a sheet that has no file yet: it is renamed after the data file when saved.
const GENERATED: &str = "sheet.png";

impl SpriteSheet {
    /// As written in its file.
    pub fn file(&self) -> &SpriteSheetFile {
        &self.file
    }
    /// The frames, each one a whole texture.
    pub fn animation(&self) -> &AnimationModel<TextureRegion> {
        &self.animation
    }

    /// Loads the images of the file, and makes the textures of the frames: `data` is the path of the data file (its
    /// images are relative to it).
    pub fn from_file(mut file: SpriteSheetFile, data: &Path) -> FileResult<Self> {
        let error = |reason: String| EncodeError::custom(reason).at_path(Some(data.to_path_buf()));
        let mut loader = Loader { dir: data.parent().unwrap_or(Path::new("")), images: Vec::new(), textures: Vec::new() };
        let mut same_name = None;

        // A sheet serialized on its own has its image as a data URL: saved as the image named after the data file.
        if file.texture.as_ref().is_some_and(|texture| str::starts_with(texture, "data:")) {
            let url = file.texture.take().unwrap_or_default();
            let image = Image::from_url(&url).map_err(|e| error(e.to_string()))?;
            loader.images.push((PathBuf::from(GENERATED), in_memory_asset(image)));
            same_name = Some(PathBuf::from(GENERATED));
        }
        let default = match &file.texture {
            Some(texture) => Some(PathBuf::from(texture)),
            None => {
                if same_name.is_none() {
                    same_name = same_name_image(data);
                }
                same_name.clone()
            }
        };
        let no_texture = || error("A frame of the sprite sheet has no texture: no `texture`, and no image with the same name".to_owned());
        let duration = |duration: FrameDuration| match duration {
            FrameDuration::Fract(_, fps) if fps > 0. => Ok(Duration::from(duration)),
            FrameDuration::Fract(_, fps) => Err(error(format!("The fps of a duration is positive, not {fps}"))),
            FrameDuration::Secs(_) => Ok(Duration::from(duration)),
        };

        let mut animation = AnimationModel::new().with_repeat(file.repeat).with_ping_pong(file.ping_pong);
        match &file.frames {
            SpriteFrames::Grid(grid) => {
                let relative = default.ok_or_else(no_texture)?;
                let size = loader.image(&relative)?.value().size();
                let duration = duration(grid.duration)?;
                for rect in grid.rects(size).map_err(error)? {
                    animation.push_value(loader.frame(&relative, Some(rect), data)?, duration);
                }
            }
            SpriteFrames::List(frames) => {
                for frame in frames {
                    let relative = frame.texture.as_ref().map(PathBuf::from).or_else(|| default.clone()).ok_or_else(no_texture)?;
                    animation.push_value(loader.frame(&relative, frame.rect, data)?, duration(frame.duration)?);
                }
            }
        }
        Ok(Self { file, images: loader.images, same_name, animation })
    }
}

/// The images of a sheet being loaded, and the textures made of their parts.
struct Loader<'a> {
    dir: &'a Path,
    images: Vec<(PathBuf, Asset<Image>)>,
    /// A part used by several frames has one texture.
    textures: Vec<(PathBuf, Option<Rect2i>, Texture)>,
}

impl Loader<'_> {
    fn image(&mut self, relative: &Path) -> FileResult<Asset<Image>> {
        if let Some((_, image)) = self.images.iter().find(|(path, _)| path.as_path() == relative) {
            return Ok(image.clone_handle());
        }
        let image = <Asset<Image> as FileSystemLoadSave<Image>>::load(self.dir.join(relative))?;
        self.images.push((relative.to_path_buf(), image.clone_handle()));
        Ok(image)
    }

    /// The texture of a part of an image (`None`: the whole image). `data` is the data file, for the errors.
    fn frame(&mut self, relative: &Path, rect: Option<Rect2i>, data: &Path) -> FileResult<TextureRegion> {
        if let Some((.., texture)) = self.textures.iter().find(|(path, part, _)| path.as_path() == relative && *part == rect) {
            return Ok(TextureRegion::whole(texture.clone_handle()));
        }
        let image = self.image(relative)?;
        let image = image.value();
        let texture = match rect {
            None => Texture::from(&*image),
            Some(rect) => {
                let (size, end) = (image.size(), rect.pos + rect.size);
                if rect.pos.x < 0 || rect.pos.y < 0 || rect.size.x <= 0 || rect.size.y <= 0 || end.x > size.x || end.y > size.y {
                    let reason = format!("The rect {rect:?} of a frame is not inside its image of {}x{} pixels", size.x, size.y);
                    return Err(EncodeError::custom(reason).at_path(Some(data.to_path_buf())));
                }
                Texture::from(&image.subimage(rect))
            }
        };
        self.textures.push((relative.to_path_buf(), rect, texture.clone_handle()));
        Ok(TextureRegion::whole(texture))
    }
}

/// An image that isn't loaded from a file.
fn in_memory_asset(image: Image) -> Asset<Image> {
    <Asset<Image> as WrapperNew>::new_wrapper((None, image))
}

/// The image next to the data file with the same name (`walk.png` for `walk.ron`), relative to its folder.
fn same_name_image(data: &Path) -> Option<PathBuf> {
    let stem = data.file_stem()?;
    Image::load_custom_extensions().map(|extension| data.with_extension(extension)).find(|path| matches!(Fs.file_type_at(path), Ok(Some(hexga::io::FileKind::File)))).map(|path| {
        let mut name = PathBuf::from(stem);
        name.set_extension(path.extension().unwrap_or_default());
        name
    })
}

/// The frames put together in one new image: on a grid when they have the same size and duration.
impl From<&AnimationModel<Image>> for SpriteSheet {
    fn from(images: &AnimationModel<Image>) -> Self {
        let empty = SpriteFrames::List(Vec::new());
        let mut file = SpriteSheetFile { texture: None, frames: empty, repeat: images.repeat(), ping_pong: images.ping_pong() };
        let mut animation = AnimationModel::new().with_repeat(file.repeat).with_ping_pong(file.ping_pong);
        let frames = images.frames();
        if frames.is_empty() {
            return Self { file, images: Vec::new(), same_name: None, animation };
        }

        let cell = frames.iter().fold(Vec2i::ONE, |cell, frame| {
            let size = frame.value.size();
            vec2i(Ord::max(cell.x, size.x), Ord::max(cell.y, size.y))
        });
        // About as many columns as rows.
        let count = frames.len() as int;
        let mut columns = 1;
        while columns * columns < count {
            columns += 1;
        }
        let rows = (count + columns - 1) / columns;

        // Each frame at the top left of its cell (y goes up).
        let rects: Vec<Rect2i> = frames
            .iter()
            .enumerate()
            .map(|(index, frame)| {
                let (index, size) = (index as int, frame.value.size());
                let bottom = (rows - 1 - index / columns) * cell.y;
                Rect2i::new(vec2i((index % columns) * cell.x, bottom + cell.y - size.y), size)
            })
            .collect();
        let atlas = Image::from_fn(vec2i(columns * cell.x, rows * cell.y), |p: Vec2i| {
            let index = ((rows - 1 - p.y / cell.y) * columns + p.x / cell.x) as usize;
            let pixel = frames.iter().nth(index).zip(rects.iter().nth(index)).and_then(|(frame, rect)| frame.value.get(p - rect.pos).copied());
            pixel.unwrap_or(ColorU8::rgba(0, 0, 0, 0))
        });
        for frame in frames {
            animation.push_value(TextureRegion::whole(Texture::from(&frame.value)), frame.duration);
        }
        let first = frames.iter().map(|frame| frame.duration).next().unwrap_or_default();
        file.frames = if frames.iter().all(|frame| frame.value.size() == cell && frame.duration == first) {
            let count = (count != columns * rows).then_some(count);
            SpriteFrames::Grid(SpriteGrid { count, layout: Some(vec2i(columns, rows)), ..SpriteGrid::new(cell, first) })
        } else {
            let listed = rects.iter().zip(frames).map(|(rect, frame)| SpriteFrame { texture: None, rect: Some(*rect), duration: frame.duration.into() });
            SpriteFrames::List(listed.collect())
        };

        let images = vec![(PathBuf::from(GENERATED), in_memory_asset(atlas))];
        Self { file, images, same_name: Some(PathBuf::from(GENERATED)), animation }
    }
}
/// See the conversion of an `AnimationModel<Image>`.
impl From<&Gif> for SpriteSheet {
    fn from(gif: &Gif) -> Self {
        Self::from(&**gif)
    }
}

impl IAnimationModel for SpriteSheet {
    type Value = TextureRegion;
    fn duration(&self) -> Duration {
        self.animation.duration()
    }
    fn repeat(&self) -> bool {
        self.animation.repeat()
    }
    fn value_at(&self, time: Duration) -> Option<TextureRegion> {
        self.animation.value_at(time)
    }
}

impl Load for SpriteSheet {
    /// The textures are relative to the data file.
    fn load_from_fs_at<P: AsRef<Path>>(path: P) -> FileResult<Self> {
        let path = path.as_ref();
        let bytes = Fs.read_bytes_at(path).map_err(|e| FileError::new(e).with_path(Some(path.to_path_buf())))?;
        let file = SpriteSheetFile::load_from_bytes_at(&bytes, path)?;
        Self::from_file(file, path)
    }
}

impl Save for SpriteSheet {
    /// The data file, and the images it refers to that are not there yet (or that were never saved).
    fn save_to_fs_at<P: AsRef<Path>>(&self, path: P) -> FileResult {
        let path = path.as_ref();
        let bytes = self.file.save_to_bytes_at(path)?;
        Fs.write_bytes_at(path, &bytes).map_err(|e| FileError::new(e).with_path(Some(path.to_path_buf())))?;

        let dir = path.parent().unwrap_or(Path::new(""));
        for (relative, content) in &self.images {
            let mut targets = Vec::new();
            // The image named after the data file follows its name.
            let same_name = self.same_name.as_ref() == Some(relative);
            if same_name {
                targets.push(path.with_extension(relative.extension().unwrap_or_default()));
            }
            let written = |name: &Option<String>| name.as_ref().is_some_and(|name| Path::new(name) == relative.as_path());
            let in_a_frame = matches!(&self.file.frames, SpriteFrames::List(frames) if frames.iter().any(|frame| written(&frame.texture)));
            if !same_name || written(&self.file.texture) || in_a_frame {
                targets.push(dir.join(relative));
            }
            for target in targets {
                if content.get_path().is_none() || Fs.file_type_at(&target).ok().flatten().is_none() {
                    content.value().save_to_fs_at(&target)?;
                }
            }
        }
        Ok(())
    }
}

/// Serialized as its file ([`SpriteSheetFile`]). Deserialized with the textures relative to the current directory (see
/// [`Fs`]).
#[cfg(feature = "serde")]
impl Serialize for SpriteSheet {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // An image that was never saved goes with the file, as a data URL.
        let generated = self.images.iter().find(|(path, image)| Some(path) == self.same_name.as_ref() && image.get_path().is_none());
        match generated {
            Some((_, image)) if self.file.texture.is_none() => {
                let url = image.value().to_url("png").map_err(serde::ser::Error::custom)?;
                SpriteSheetFile { texture: Some(url), ..self.file.clone() }.serialize(serializer)
            }
            _ => self.file.serialize(serializer),
        }
    }
}
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for SpriteSheet {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let file = SpriteSheetFile::deserialize(deserializer)?;
        Self::from_file(file, Path::new("sprite_sheet")).map_err(serde::de::Error::custom)
    }
}

impl AnimationFileLoadSave for SpriteSheet {}
