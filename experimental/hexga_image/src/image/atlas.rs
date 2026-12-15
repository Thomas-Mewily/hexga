//! An image atlas: images packed in a single image, each one in a named region of it.
use super::*;
use hexga_io::prelude::*;
use std::collections::BTreeMap;

pub(crate) mod prelude {
    pub use super::{ImageAtlas, ImagePortion};
}

/// Images packed in a single image (a texture atlas, a sprite sheet...): each one is a named region of [`Self::image`].
///
/// A [`Composite`] file, saved as two files with the same name: the image (`texture.png`) and its regions (`texture.ron`,
/// `{"grass": ((0, 0), (16, 16))}`). The path of a region is `texture/grass` (see [`ImagePortion`]).
#[derive(Clone, PartialEq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ImageAtlas {
    pub image: Image,
    /// The region of each image, by name: its top left corner and its size, in pixels.
    pub regions: BTreeMap<String, Rect2i>,
}

/// An image found with a path: its own image file (`texture/grass.png`), or a region of an [`ImageAtlas`] (`texture.png`
/// and `texture.ron`), with the same path (see [`Portion`]).
///
/// Saved where it was found. In an atlas, it can be smaller than its region (the region shrinks), not bigger: the images
/// are not packed again.
pub type ImagePortion = Portion<ImageAtlas>;

/// The file of the regions of an atlas (`texture.ron`).
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(transparent))]
struct Regions(BTreeMap<String, Rect2i>);
impl Save for Regions {}
impl Load for Regions {}

impl ImageAtlas {
    /// The image file of an atlas: the one with the same name, with an image extension (`texture.png`).
    fn image_file(regions_file: &Path) -> Option<PathBuf> {
        Image::load_custom_extensions().map(|extension| regions_file.with_extension(extension)).find(|path| Fs.exist_at(path))
    }
}

impl Save for ImageAtlas {
    /// Two files with the same name: the image (`texture.png`, or the image extension it already has) and its regions
    /// (`texture.ron`).
    fn save_to_fs_at<P: AsRef<Path>>(&self, path: P) -> FileResult {
        let regions_file = path.as_ref().with_extension(Extension::RON);
        let image_file = Self::image_file(&regions_file).unwrap_or_else(|| regions_file.with_extension("png"));
        self.image.save_to_fs_at(image_file)?;
        Regions(self.regions.clone()).save_to_fs_at(regions_file)
    }
}

impl Load for ImageAtlas {
    /// Two files with the same name: the image (`texture.png`...) and its regions (`texture.ron`).
    fn load_from_fs_at<P: AsRef<Path>>(path: P) -> FileResult<Self> {
        let regions_file = path.as_ref().with_extension(Extension::RON);
        let image_file = Self::image_file(&regions_file).ok_or_else(|| FileError::new(IoErrorKind::NotFound).with_path(Some(regions_file.with_extension("png"))))?;
        Ok(Self {
            image: Image::load_from_fs_at(image_file)?,
            regions: Regions::load_from_fs_at(regions_file)?.0,
        })
    }
}

impl FileIndexed for ImageAtlas {
    type Index = String;
    type Item = Image;

    fn item(&self, name: &String) -> Option<Image> {
        Get::get(&self.regions, name).map(|region| self.image.subimage(*region))
    }

    /// The image can be smaller than its region (the region shrinks), not bigger.
    fn set_item(&mut self, name: &String, image: Image) -> EncodeResult {
        let Some(region) = GetMut::get_mut(&mut self.regions, name) else {
            return Err(EncodeError::custom(format!("no region `{name}` in the atlas: adding one is not supported")));
        };
        let size = image.size();
        if size.x > region.size.x || size.y > region.size.y {
            return Err(EncodeError::custom(format!(
                "the image `{name}` ({}x{}) is bigger than its region in the atlas ({}x{}): the images are not packed again",
                size.x, size.y, region.size.x, region.size.y
            )));
        }
        // The old image is cleared: the region can shrink.
        if let Some(mut old) = GridViewMut::from_rect(&mut self.image, *region) {
            old.fill_uniform(ColorU8::rgba(0, 0, 0, 0));
        }
        region.size = size;
        let region = *region;
        let mut destination = GridViewMut::from_rect(&mut self.image, region).ok_or_else(|| EncodeError::custom(format!("the region `{name}` is outside of the atlas")))?;
        destination.update_from(&GridView::new(&image)).map_err(|()| EncodeError::custom(format!("can't copy the image `{name}` in the atlas")))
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
            let mut atlas = ImageAtlas { image: Image::new(vec2i(8, 4)), regions: BTreeMap::from([("a".to_owned(), rect2i(0, 0, 4, 4)), ("b".to_owned(), rect2i(4, 0, 4, 4))]) };
            atlas.set_item(&"b".to_owned(), red.clone()).unwrap();
            atlas.save("texture").unwrap();

            let mut b = ImagePortion::load("texture/b.png").unwrap();
            assert_eq!((&*b, b.index()), (&red, Some(&"b".to_owned())));
            // Smaller: the region shrinks. Bigger: refused.
            *b = Image::new_uniform(vec2i(2, 2), ColorU8::rgba(0, 0, 255, 255));
            b.save().unwrap();
            assert_eq!(ImageAtlas::load("texture").unwrap().regions["b"], rect2i(4, 0, 2, 2));
            *b = Image::new(vec2i(5, 5));
            assert!(b.save().is_err());
        });
    }
}
