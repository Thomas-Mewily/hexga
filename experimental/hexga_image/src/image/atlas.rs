//! An image atlas: images packed in a single image, each one in a named region of it.
use super::*;
use hexga_io::prelude::*;
use hexga_packing::NamedRectanglePacker;
use hexga_generational::gen_id::GenID;
use std::collections::BTreeMap;
use std::hash::Hash;
use std::ops::Deref;

pub(crate) mod prelude {
    pub use super::{ImageAtlas, ImageAtlasIndex, ImagePortion};
}

/// A region by name or by its stable generational ID.
pub enum ImageAtlasIndex<'a, V> {
    Name(&'a str),
    Id(GenID<V>),
}

impl<'a, V> From<&'a str> for ImageAtlasIndex<'a, V> {
    fn from(name: &'a str) -> Self {
        Self::Name(name)
    }
}

impl<'a, V> From<&'a String> for ImageAtlasIndex<'a, V> {
    fn from(name: &'a String) -> Self {
        Self::Name(name)
    }
}

impl<'a, V> From<GenID<V>> for ImageAtlasIndex<'a, V> {
    fn from(id: GenID<V>) -> Self {
        Self::Id(id)
    }
}

/// Images packed in a single image (a texture atlas, a sprite sheet...): each one is a named region of [`Self::image`].
///
/// A [`FileIndexed`] file, saved as two files with the same name: the image (`texture.png`) and its regions (`texture.ron`,
/// `{"grass": ((0, 0), (16, 16))}`). The path of a region is `texture/grass` (see [`ImagePortion`]).
#[derive(Clone, PartialEq, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ImageAtlas<S: Clone + Eq + Hash = String, V: GetRectangle<int, 2> + SetRectangle<int, 2> = Rect2i> {
    pub image: Image,
    /// The region of each image, by name: its top left corner and its size, in pixels.
    pub regions: NamedRectanglePacker<S, V>,
}

impl<S, V> Default for ImageAtlas<S, V>
where
    S: Clone + Eq + Hash + Deref<Target = str> + std::borrow::Borrow<str>,
    V: GetRectangle<int, 2> + SetRectangle<int, 2>,
{
    fn default() -> Self {
        Self { image: Image::default(), regions: NamedRectanglePacker::default() }
    }
}

/// An image found with a path: its own image file (`texture/grass.png`), or a region of an [`ImageAtlas`] (`texture.png`
/// and `texture.ron`), with the same path (see [`Portion`]).
///
/// Saved where it was found. In an atlas, it can be smaller than its region (the region shrinks), not bigger: the images
/// are not packed again.
pub type ImagePortion = Portion<ImageAtlas, String, Image>;

/// The file of the regions of an atlas (`texture.ron`).
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(transparent))]
struct Regions<S: Ord, V>(BTreeMap<S, V>);
impl<S, V> Save for Regions<S, V>
where
    S: Ord + Serialize,
    V: Serialize,
{}
impl<S, V> Load for Regions<S, V>
where
    S: Ord + for<'de> Deserialize<'de>,
    V: for<'de> Deserialize<'de>,
{}

impl<S: Clone + Eq + Hash, V: GetRectangle<int, 2> + SetRectangle<int, 2>> ImageAtlas<S, V> {
    /// The image file of an atlas: the one with the same name, with an image extension (`texture.png`).
    fn image_file(regions_file: &Path) -> Option<PathBuf> {
        Image::load_custom_extensions().map(|extension| regions_file.with_extension(extension)).find(|path| Fs.exist_at(path))
    }
}

impl<S, V> Save for ImageAtlas<S, V>
where
    S: Clone + Eq + Hash + Ord + Deref<Target = str> + std::borrow::Borrow<str> + Serialize,
    V: Clone + GetRectangle<int, 2> + SetRectangle<int, 2> + Serialize,
{
    /// Two files with the same name: the image (`texture.png`, or the image extension it already has) and its regions
    /// (`texture.ron`).
    fn save_to_fs_at<P: AsRef<Path>>(&self, path: P) -> FileResult {
        let regions_file = path.as_ref().with_extension(Extension::RON);
        let image_file = Self::image_file(&regions_file).unwrap_or_else(|| regions_file.with_extension("png"));
        self.image.save_to_fs_at(image_file)?;
        Regions(self.regions.iter().map(|(name, region)| (name.clone(), region.clone())).collect()).save_to_fs_at(regions_file)
    }
}

impl<S, V> Load for ImageAtlas<S, V>
where
    S: Clone + Eq + Hash + Ord + Deref<Target = str> + std::borrow::Borrow<str> + for<'de> Deserialize<'de>,
    V: GetRectangle<int, 2> + SetRectangle<int, 2> + for<'de> Deserialize<'de>,
{
    /// Two files with the same name: the image (`texture.png`...) and its regions (`texture.ron`).
    fn load_from_fs_at<P: AsRef<Path>>(path: P) -> FileResult<Self> {
        let regions_file = path.as_ref().with_extension(Extension::RON);
        let image_file = Self::image_file(&regions_file).ok_or_else(|| FileError::new(IoErrorKind::NotFound).with_path(Some(regions_file.with_extension("png"))))?;
        let image = Image::load_from_fs_at(image_file)?;
        let image_size = image.size();
        Ok(Self {
            image,
            regions: {
                let mut regions = NamedRectanglePacker::new(Rect2i::new(Vec2i::ZERO, image_size));
                for (name, region) in Regions::load_from_fs_at(regions_file)?.0 {
                    regions.insert(name, region);
                }
                regions
            },
        })
    }
}

impl<S, V> ImageAtlas<S, V>
where
    S: Clone + Eq + Hash + Deref<Target = str> + std::borrow::Borrow<str>,
    V: GetRectangle<int, 2> + SetRectangle<int, 2>,
{
    /// Borrows an image region by name or generational ID.
    pub fn get<'a>(&self, index: impl Into<ImageAtlasIndex<'a, V>>) -> Option<GridView<'_, Image, ColorU8, int, 2>> {
        let region = match index.into() {
            ImageAtlasIndex::Name(name) => self.regions.get(name)?,
            ImageAtlasIndex::Id(id) => self.regions.regions.get(id)?,
        };
        GridView::from_rect(&self.image, region.rect())
    }

    /// Mutably borrows an image region by name or generational ID.
    pub fn get_mut<'a>(&mut self, index: impl Into<ImageAtlasIndex<'a, V>>) -> Option<GridViewMut<'_, Image, ColorU8, int, 2>> {
        let region = match index.into() {
            ImageAtlasIndex::Name(name) => self.regions.get(name)?,
            ImageAtlasIndex::Id(id) => self.regions.regions.get(id)?,
        };
        GridViewMut::from_rect(&mut self.image, region.rect())
    }

    pub fn item(&self, name: &str) -> Option<Image> {
        self.regions.get(name).map(|region| self.image.subimage(region.rect()))
    }

    /// The image can be smaller than its region (the region shrinks), not bigger.
    pub fn set_item(&mut self, name: &str, image: Image) -> EncodeResult {
        let Some(region) = self.regions.get_mut(name) else {
            return Err(EncodeError::custom(format!("no region `{name}` in the atlas: adding one is not supported")));
        };
        let old_rect = region.rect();
        let size = image.size();
        if size.x > old_rect.size.x || size.y > old_rect.size.y {
            return Err(EncodeError::custom(format!(
                "the image `{name}` ({}x{}) is bigger than its region in the atlas ({}x{}): the images are not packed again",
                size.x, size.y, old_rect.size.x, old_rect.size.y
            )));
        }
        let new_rect = Rect2i::new(old_rect.pos, size);
        if !region.set_rect(new_rect) {
            return Err(EncodeError::custom(format!("the region `{name}` cannot be resized")));
        }
        // The old image is cleared: the region can shrink.
        if let Some(mut old) = GridViewMut::from_rect(&mut self.image, old_rect) {
            old.fill_uniform(ColorU8::rgba(0, 0, 0, 0));
        }
        let mut destination = GridViewMut::from_rect(&mut self.image, new_rect).ok_or_else(|| EncodeError::custom(format!("the region `{name}` is outside of the atlas")))?;
        destination.update_from(&GridView::new(&image)).map_err(|()| EncodeError::custom(format!("can't copy the image `{name}` in the atlas")))
    }
}

impl<V> FileIndexed<String, Image> for ImageAtlas<String, V>
where
    V: Clone + GetRectangle<int, 2> + SetRectangle<int, 2> + Serialize + for<'de> Deserialize<'de>,
{
    fn item(&self, name: &String) -> Option<Image> {
        ImageAtlas::item(self, name)
    }

    fn set_item(&mut self, name: &String, image: Image) -> EncodeResult {
        ImageAtlas::set_item(self, name, image)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_region_in_memory() {
        // In memory, like on the web
        Fs.scope_fs(FileSystem::new(hexga_io::FsMemory::default()), || {
            let red = Image::new_uniform(vec2i(4, 4), ColorU8::rgba(255, 0, 0, 255));
            let mut regions = NamedRectanglePacker::new(rect2i(0, 0, 8, 4));
            regions.insert("a".to_owned(), rect2i(0, 0, 4, 4));
            regions.insert("b".to_owned(), rect2i(4, 0, 4, 4));
            let mut atlas = ImageAtlas { image: Image::new(vec2i(8, 4)), regions };
            atlas.set_item(&"b".to_owned(), red.clone()).unwrap();
            atlas.save("texture").unwrap();

            let mut b = ImagePortion::load("texture/b.png").unwrap();
            assert_eq!((&*b, b.index()), (&red, Some(&"b".to_owned())));
            // Smaller: the region shrinks. Bigger: refused.
            *b = Image::new_uniform(vec2i(2, 2), ColorU8::rgba(0, 0, 255, 255));
            b.save().unwrap();
            let loaded: ImageAtlas = ImageAtlas::load("texture").unwrap();
            assert_eq!(loaded.regions["b"], rect2i(4, 0, 2, 2));
            *b = Image::new(vec2i(5, 5));
            assert!(b.save().is_err());
        });
    }

    #[test]
    fn atlas_with_custom_key_and_value() {
        Fs.scope_fs(FileSystem::new(hexga_io::FsMemory::default()), || {
            let mut regions = NamedRectanglePacker::<Box<str>, MinMax<int, 2>>::new(rect2i(0, 0, 4, 4));
            regions.insert("tile".into(), MinMax::from(rect2i(0, 0, 2, 2)));
            let mut atlas = ImageAtlas { image: Image::new(vec2i(4, 4)), regions };
            let id = atlas.regions.regions.ids().next().unwrap();
            assert_eq!(atlas.get("tile").unwrap().size(), vec2i(2, 2));
            assert_eq!(atlas.get(id).unwrap().size(), vec2i(2, 2));
            atlas.get_mut(id).unwrap().fill_uniform(ColorU8::rgb(0, 255, 0));
            assert_eq!(atlas.get("tile").unwrap().cells().next().unwrap().1.g, 255);
            let tile = Image::new_uniform(vec2i(1, 1), ColorU8::rgb(255, 0, 0));
            atlas.set_item("tile", tile.clone()).unwrap();
            assert_eq!(atlas.item("tile"), Some(tile.clone()));
            assert_eq!(atlas.regions["tile"].rect(), rect2i(0, 0, 1, 1));
            atlas.save("custom").unwrap();
            let loaded: ImageAtlas<Box<str>, MinMax<int, 2>> = ImageAtlas::load("custom").unwrap();
            assert_eq!(loaded.item("tile"), Some(tile));
        });
    }
}
