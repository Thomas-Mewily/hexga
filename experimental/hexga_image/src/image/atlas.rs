//! An image atlas: images packed in a single image, each one in a named region of it.
use super::*;
use hexga_io::prelude::*;
use hexga_packing::NamedRectanglePacker;
use hexga_generational::gen_id::GenID;
use std::collections::BTreeMap;
use std::hash::Hash;
use std::ops::Deref;

pub(crate) mod prelude {
    pub use super::{ImageAtlas, ImageAtlasIndex};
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
/// Saved as two files with the same name: the image (`texture.png`) and its regions (`texture.ron`).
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
    /// Iterates over named image views in the atlas.
    pub fn iter(&self) -> impl Iterator<Item = (&S, GridView<'_, Image, ColorU8, int, 2>)> {
        self.regions.iter().filter_map(|(name, region)| GridView::from_rect(&self.image, region.rect()).map(|view| (name, view)))
    }

    /// Allocates a named region and copies the image into it.
    pub fn insert(&mut self, name: S, mut region: V, image: &Image) -> Result<GenID<V>, EncodeError> {
        if !region.set_rect(Rect2i::new(region.pos(), image.size())) {
            return Err(EncodeError::custom("region cannot hold the image size"));
        }
        let id = self.regions.allocate(name, region).map_err(|_| EncodeError::custom("no room for the image in the atlas"))?;
        self.get_mut(id).expect("newly allocated region is inside the atlas image")
            .update_from(&GridView::new(image)).map_err(|()| EncodeError::custom("cannot copy image into atlas region"))?;
        Ok(id)
    }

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

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_region_in_memory() {
        // In memory, like on the web
        Fs.scope_fn_with(FileSystem::new(hexga_io::FsMemory::default()), |_| {
            let red = Image::new_uniform(vec2i(4, 4), ColorU8::rgba(255, 0, 0, 255));
            let mut regions = NamedRectanglePacker::new(rect2i(0, 0, 8, 4));
            regions.insert("a".to_owned(), rect2i(0, 0, 4, 4));
            regions.insert("b".to_owned(), rect2i(4, 0, 4, 4));
            let mut atlas = ImageAtlas { image: Image::new(vec2i(8, 4)), regions };
            atlas.get_mut("b").unwrap().update_from(&GridView::new(&red)).unwrap();
            atlas.save("texture").unwrap();
            let mut portion = ImagePortion::load("texture/b.png").unwrap();
            assert_eq!(portion.index(), Some(&"b".to_owned()));
            assert!(portion.replace(Image::new(vec2i(5, 5))).is_err());
            assert_eq!(portion.size(), vec2i(4, 4));
            portion.replace(Image::new_uniform(vec2i(2, 2), ColorU8::rgb(0, 0, 255))).unwrap();
            ImageSheet::save(&mut portion).unwrap();
            let mut loaded: ImageAtlas = ImageAtlas::load("texture").unwrap();
            assert_eq!(loaded.regions["b"], rect2i(4, 0, 2, 2));
            assert_eq!(loaded.get("b").unwrap().cells().next().unwrap().1.b, 255);
            loaded.get_mut("b").unwrap().fill_uniform(ColorU8::rgb(0, 0, 255));
            loaded.save("texture").unwrap();
            let reloaded: ImageAtlas = ImageAtlas::load("texture").unwrap();
            assert_eq!(reloaded.get("b").unwrap().cells().next().unwrap().1.b, 255);
            red.save("flatten/b.png").unwrap();
            let mut flat = ImagePortion::load("flatten/b.png").unwrap();
            assert!(flat.index().is_none());
            flat.pixels_mut()[0] = ColorU8::rgb(0, 255, 0);
            ImageSheet::save(&mut flat).unwrap();
            assert_eq!(Image::load("flatten/b.png").unwrap().pixels()[0].g, 255);
        });
    }

    #[test]
    fn atlas_with_custom_key_and_value() {
        Fs.scope_fn_with(FileSystem::new(hexga_io::FsMemory::default()), |_| {
            let mut regions = NamedRectanglePacker::<Box<str>, MinMax<int, 2>>::new(rect2i(0, 0, 4, 4));
            regions.insert("tile".into(), MinMax::from(rect2i(0, 0, 2, 2)));
            let mut atlas = ImageAtlas { image: Image::new(vec2i(4, 4)), regions };
            let id = atlas.regions.regions.ids().next().unwrap();
            assert_eq!(atlas.get("tile").unwrap().size(), vec2i(2, 2));
            assert_eq!(atlas.get(id).unwrap().size(), vec2i(2, 2));
            atlas.get_mut(id).unwrap().fill_uniform(ColorU8::rgb(0, 255, 0));
            assert_eq!(atlas.get("tile").unwrap().cells().next().unwrap().1.g, 255);
            atlas.save("custom").unwrap();
            let loaded: ImageAtlas<Box<str>, MinMax<int, 2>> = ImageAtlas::load("custom").unwrap();
            assert_eq!(loaded.get("tile").unwrap().cells().next().unwrap().1.g, 255);
        });
    }

    #[test]
    fn allocates_new_image_regions() {
        let mut atlas = ImageAtlas { image: Image::new(vec2i(4, 2)), regions: NamedRectanglePacker::<String>::new(rect2i(0, 0, 4, 2)) };
        let red = Image::new_uniform(vec2i(2, 2), ColorU8::rgb(255, 0, 0));
        let a = atlas.insert("a".to_owned(), rect2i(0, 0, 2, 2), &red).unwrap();
        let b = atlas.insert("b".to_owned(), rect2i(0, 0, 2, 2), &red).unwrap();
        assert_eq!(atlas.iter().count(), 2);
        assert!(atlas.insert("a".to_owned(), rect2i(0, 0, 1, 1), &red).is_err());
        assert_ne!(atlas.regions.regions.get(a).unwrap().pos, atlas.regions.regions.get(b).unwrap().pos);
        assert!(atlas.insert("c".to_owned(), rect2i(0, 0, 1, 1), &red).is_err());
        assert_eq!(atlas.get(b).unwrap().cells().next().unwrap().1.r, 255);
    }
}
