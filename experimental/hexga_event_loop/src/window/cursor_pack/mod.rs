//! Custom cursors loaded from folders: [`CursorPack`], shown with [`CurrentCursor::set_sources`](Sources::set_sources).
//!
//! The folder is a pack of animations (see [`hexga_animation`]): one file for each cursor, named after its
//! [`CursorIcon`] (`pointer.gif`, `col-resize.cur` or `col_resize.cur`). The cursors it doesn't have stay the ones of
//! the engine. A `animations.ron` file can make cursors of the other ones: `(animations: {"progress": "wait"})`.
use super::*;
use hexga_animation::prelude::*;
use hexga_animation::{AnimationFile, Gif};
use hexga_encoding::prelude::*;
use hexga_image::prelude::*;
use hexga_io::prelude::*;
#[cfg(feature = "serde")]
use serde::Deserializer;

#[cfg(test)]
mod tests;

/// The cursors of a [`CursorPack`], by name.
pub type CursorAnimations = Animations<CursorAnimation>;

/// The images of one cursor. Loaded from:
///
/// | File | Cursor |
/// |---|---|
/// | `.cur` | its image, with its center |
/// | `.png`, `.jpg`... | its image |
/// | `.gif`, `.aseprite`, `.ase` | an animated cursor |
/// | a data file (`.ron`, `.json`...) | a file of the same folder, with another center: `(image: "hand.png", center: (6, 0))` |
///
/// The center is the pixel that points, from the top left. A `.cur` file has its own, the other images point with their
/// middle (50%, 50%). A data file is only needed for another one.
#[derive(Clone, PartialEq, Debug)]
pub struct CursorAnimation(AnimationModel<Arc<CursorImage>>);

/// The data file of a [`CursorAnimation`].
#[cfg(feature = "serde")]
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CursorFile {
    /// Relative to the data file.
    image: String,
    /// In place of the one of the image.
    #[serde(default, deserialize_with = "some")]
    center: Option<Vec2i>,
}
#[cfg(feature = "serde")]
impl Load for CursorFile {}

/// Written without `Some`.
#[cfg(feature = "serde")]
fn some<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Vec2i>, D::Error> {
    Vec2i::deserialize(deserializer).map(Some)
}

const CUR: &extension = "cur";
const GIF: &extension = "gif";
#[cfg(feature = "aseprite")]
const ASEPRITE: [&extension; 2] = ["aseprite", "ase"];
/// The duration of a cursor with a single image.
const IMAGE_DURATION: Duration = Duration::from_secs(1.);

fn is_data(extension: Option<&extension>) -> bool {
    extension.is_some_and(|extension| hexga_encoding::FormatMarkup::ALL.iter().any(|format| format.extension() == extension))
}

impl CursorAnimation {
    /// The frames of the cursor.
    pub fn model(&self) -> &AnimationModel<Arc<CursorImage>> {
        &self.0
    }

    /// The same center for every frame.
    pub fn with_center(self, center: Vec2i) -> Self {
        Self(self.0.map_ref(|image| Arc::new(CursorImage { image: image.image.clone(), center })))
    }

    /// Frames that point with their middle.
    fn from_images(images: &AnimationModel<Image>) -> Self {
        Self(images.map_ref(|image| Arc::new(centered(image.clone()))))
    }

    #[cfg(feature = "serde")]
    fn from_file(file: CursorFile, dir: &Path) -> FileResult<Self> {
        let path = dir.join(&file.image);
        // A data file referring to a data file could refer to itself.
        if is_data(path.extension().and_then(|e| e.to_str())) {
            return Err(EncodeError::custom("The image of a cursor is not a data file").at_path(Some(path)));
        }
        let animation = Self::load_from_fs_at(path)?;
        Ok(match file.center {
            Some(center) => animation.with_center(center),
            None => animation,
        })
    }
}

/// A cursor that points with the middle of its image.
fn centered(image: Image) -> CursorImage {
    let center = vec2i(image.width() / 2, image.height() / 2);
    CursorImage { image, center }
}

/// A single image.
impl From<CursorImage> for CursorAnimation {
    fn from(image: CursorImage) -> Self {
        Self(AnimationModel::from_values([Arc::new(image)], IMAGE_DURATION))
    }
}
impl From<AnimationModel<Arc<CursorImage>>> for CursorAnimation {
    fn from(model: AnimationModel<Arc<CursorImage>>) -> Self {
        Self(model)
    }
}

impl IAnimationModel for CursorAnimation {
    type Value = Arc<CursorImage>;
    fn duration(&self) -> Duration {
        self.0.duration()
    }
    fn repeat(&self) -> bool {
        self.0.repeat()
    }
    fn value_at(&self, time: Duration) -> Option<Arc<CursorImage>> {
        self.0.value_at(time)
    }
}

impl Load for CursorAnimation {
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
        let images = Image::load_custom_extensions().filter(|e| *e != CUR && *e != GIF);
        [CUR, GIF].into_iter().chain(images).chain(aseprite.iter().copied())
    }

    /// A data file refers to another file, relative to it.
    fn load_from_fs_at<P: AsRef<Path>>(path: P) -> FileResult<Self> {
        let path = path.as_ref();
        #[cfg(feature = "serde")]
        if is_data(path.extension().and_then(|e| e.to_str())) {
            let file = CursorFile::load_from_fs_at(path)?;
            return Self::from_file(file, path.parent().unwrap_or(Path::new("")));
        }
        let bytes = Fs.read_bytes_at(path).map_err(|e| FileError::new(e).with_path(Some(path.to_path_buf())))?;
        Self::load_from_bytes_at(&bytes, path)
    }

    fn load_from_reader_with_custom_extension<R>(reader: R, extension: Option<&extension>) -> EncodeResult<Self>
    where
        R: std::io::Read,
    {
        if extension.is_none_or(|e| e == CUR) {
            return CursorImage::load_from_reader_with_custom_extension(reader, extension).map(Self::from);
        }
        if extension == Some(GIF) {
            return Gif::load_from_reader_with_custom_extension(reader, extension).map(|gif| Self::from_images(&gif));
        }
        #[cfg(feature = "aseprite")]
        if extension.is_some_and(|e| ASEPRITE.iter().any(|aseprite| *aseprite == e)) {
            return Aseprite::load_from_reader_with_custom_extension(reader, extension).map(|file| Self::from_images(file.animation()));
        }
        Image::load_from_reader_with_custom_extension(reader, extension).map(|image| Self::from(centered(image)))
    }
}

/// Without a data file, a file relative to the current directory (see [`Fs`]).
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for CursorAnimation {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let file = CursorFile::deserialize(deserializer)?;
        Self::from_file(file, Path::new("")).map_err(serde::de::Error::custom)
    }
}

impl AnimationFile for CursorAnimation {
    fn animation_file_extensions() -> impl Iterator<Item = &'static extension> {
        Self::load_custom_extensions().chain(hexga_encoding::FormatMarkup::ALL.iter().map(|format| format.extension()))
    }
    fn animation_file_extension(&self) -> &'static extension {
        CUR
    }
    fn load_animation_file(path: &Path) -> FileResult<Self> {
        Self::load_from_fs_at(path)
    }
    /// Only a single image, in a `.cur` file.
    fn save_animation_file(&self, path: &Path) -> FileResult {
        match self.0.frames() {
            [frame] if path.extension().and_then(|e| e.to_str()) == Some(CUR) => frame.value.save_to_fs_at(path),
            _ => Err(EncodeError::custom("Only a cursor with a single image is saved, in a .cur file").at_path(Some(path.to_path_buf()))),
        }
    }
}

/// Custom cursors, from a folder:
///
/// ```ignore
/// CurrentCursor.set_sources(["asset/cursors"]); // or many of them, the last one over the others
/// CurrentCursor.set_theme(CursorPack::load_folder("asset/cursors")?); // the same, with its error
/// CurrentWindow.set_cursor(CursorIcon::Pointer);
/// ```
///
/// A cursor it doesn't have stays the one of the engine. The transitions of the pack are played between its cursors.
pub struct CursorPack {
    animation: AnimationPack<Arc<CursorAnimations>>,
    /// The cursor shown is one of the pack.
    shown: bool,
}

impl CursorPack {
    /// See the documentation of this module for the folder.
    pub fn load_folder(path: impl AsRef<Path>) -> FileResult<Self> {
        CursorAnimations::load_folder(path).map(Self::from)
    }

    pub fn animations(&self) -> &CursorAnimations {
        &self.animation.model
    }

    /// The name of the animation of this cursor, if the pack has it: the one of the icon, with `-` or `_`.
    pub fn name_of(&self, icon: CursorIcon) -> Option<String> {
        [icon.name().to_owned(), icon.name().replace('-', "_")].into_iter().find(|name| self.animations().get(name.as_str()).is_some())
    }
}

/// For the cursors that are not in a folder (on the web, built from bytes...).
impl From<CursorAnimations> for CursorPack {
    fn from(animations: CursorAnimations) -> Self {
        Self { animation: AnimationPack::from(Arc::new(animations)), shown: false }
    }
}

impl CursorTheme for CursorPack {
    fn show(&mut self, icon: CursorIcon) -> bool {
        let Some(name) = self.name_of(icon) else {
            self.shown = false;
            return false;
        };
        // From a cursor of the engine, there is nothing to make a transition from.
        match self.shown {
            true => self.animation.transition_to(&name),
            false => self.animation.play(&name),
        }
        self.shown = true;
        true
    }

    fn image_after(&mut self, dt: Duration) -> Option<Arc<CursorImage>> {
        self.animation.update(dt);
        self.animation.value()
    }

    /// Not for a single image.
    fn is_animated(&self) -> bool {
        match self.animation.current_animation().and_then(|name| self.animations().get(name)) {
            Some(AnimationNode::Model(cursor)) => cursor.0.frames().len() > 1,
            _ => true,
        }
    }
}

/// The packs of the sources of [`CurrentCursor`]: the last one that has a cursor is over the others.
pub(crate) struct CursorPacks {
    packs: Vec<CursorPack>,
    /// The one of the cursor shown.
    shown: Option<usize>,
}
impl CursorPacks {
    /// A pack that can't be read is skipped, with a warning.
    pub fn load(sources: &[FsSource]) -> Self {
        let load = |source: &FsSource| match source.read(|path| CursorPack::load_folder(path)) {
            Ok(pack) => Some(pack),
            Err(error) => {
                warn!("can't read the cursors of {}: {error:?}", source.path.display());
                None
            }
        };
        Self { packs: sources.iter().filter_map(load).collect(), shown: None }
    }
}
impl CursorTheme for CursorPacks {
    fn show(&mut self, icon: CursorIcon) -> bool {
        let shown = self.packs.iter().rposition(|pack| pack.name_of(icon).is_some());
        // The one that had the previous cursor no longer has it: nothing to make a transition from later.
        for (index, pack) in self.packs.iter_mut().enumerate() {
            pack.shown &= Some(index) == shown;
        }
        self.shown = shown;
        shown.is_some_and(|index| self.packs[index].show(icon))
    }
    fn image_after(&mut self, dt: Duration) -> Option<Arc<CursorImage>> {
        self.packs[self.shown?].image_after(dt)
    }
    fn is_animated(&self) -> bool {
        self.shown.is_some_and(|index| self.packs[index].is_animated())
    }
}
