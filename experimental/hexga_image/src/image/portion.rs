//! An image loaded from its own file or a region of an atlas asset.
use super::*;
use hexga_asset::{Asset, FileSystemLoadSave, Saveable};
use hexga_io::prelude::*;
use hexga_spatial::SerdeGrid;

#[derive(Clone)]
enum Source {
    Atlas(Asset<ImageAtlas>),
    Image(Asset<Image>),
}

/// An editable image resource. Its source asset stays loaded while this value exists.
#[derive(Clone)]
pub struct ImageSheet {
    source: Source,
    index: Option<String>,
    value: Image,
    max_size: Option<Vec2i>,
}

/// An image resource resolved from either a standalone file or an atlas region.
pub type ImagePortion = ImageSheet;

impl ImageSheet {
    pub fn load(path: impl AsRef<Path>) -> FileResult<Self> {
        let path = path.as_ref();
        if Fs.resolve_path(path).is_ok_and(|resolved| Fs.metadata_at(resolved).is_ok_and(|metadata| metadata.file_type() == Some(hexga_io::FileKind::File))) {
            let asset = Asset::<Image>::load(path)?;
            let value = (*asset.value()).clone();
            return Ok(Self { source: Source::Image(asset), index: None, value, max_size: None });
        }
        let mut file = path;
        while let Some(parent) = file.parent() {
            if parent.as_os_str().is_empty() {
                break;
            }
            file = parent;
            if !Fs.resolve_paths(file).is_ok_and(|paths| paths.iter().any(|path| Fs.metadata_at(path).is_ok_and(|metadata| metadata.file_type() == Some(hexga_io::FileKind::File)))) {
                continue;
            }
            let rest = path.strip_prefix(file).unwrap_or(path).iter().map(|part| part.to_string_lossy()).collect::<Vec<_>>().join("/");
            let without_extension = Path::new(&rest).with_extension("").to_string_lossy().replace('\\', "/");
            let asset = Asset::<ImageAtlas>::load(file)?;
            for name in [rest.as_str(), without_extension.as_str()] {
                let value = {
                    let atlas = asset.value();
                    atlas.regions.get(name).map(|region| atlas.image.subimage(*region))
                };
                if let Some(value) = value {
                    return Ok(Self { source: Source::Atlas(asset), index: Some(name.to_owned()), max_size: Some(value.size()), value });
                }
            }
        }
        Err(FileError::new(IoErrorKind::NotFound).with_path(Some(path.to_path_buf())))
    }

    pub fn save(&mut self) -> FileResult {
        match &mut self.source {
            Source::Image(asset) => {
                *asset.value_mut() = self.value.clone();
                asset.save()
            }
            Source::Atlas(asset) => {
                let name = self.index.as_ref().expect("atlas portion has a name");
                {
                    let mut atlas = asset.value_mut();
                    let Some(region) = atlas.regions.get_mut(name) else {
                        return Err(FileError::new(IoErrorKind::NotFound));
                    };
                    let old = *region;
                    let size = self.value.size();
                    if size.x > old.size.x || size.y > old.size.y {
                        return Err(FileError::new(EncodeError::custom("image is bigger than its atlas region")));
                    }
                    region.size = size;
                    if let Some(mut view) = GridViewMut::from_rect(&mut atlas.image, old) {
                        view.fill_uniform(ColorU8::rgba(0, 0, 0, 0));
                    }
                    atlas.get_mut(name.as_str()).ok_or_else(|| FileError::new(IoErrorKind::NotFound))?
                        .update_from(&GridView::new(&self.value)).map_err(|()| FileError::new(EncodeError::custom("cannot copy image into atlas region")))?;
                }
                asset.save()
            }
        }
    }

    /// Changes the image while respecting the region reserved in an atlas.
    pub fn replace(&mut self, image: Image) -> Result<(), EncodeError> {
        if self.max_size.is_some_and(|size| image.size().x > size.x || image.size().y > size.y) {
            return Err(EncodeError::custom("image is bigger than its atlas region"));
        }
        self.value = image;
        Ok(())
    }

    /// The pixels can be edited without changing the image dimensions.
    pub fn pixels_mut(&mut self) -> &mut [ColorU8] {
        self.value.pixels_mut()
    }

    /// A mutable grid view of the current image dimensions.
    pub fn view_mut(&mut self) -> GridViewMut<'_, Image, ColorU8, int, 2> {
        GridViewMut::new(&mut self.value)
    }

    pub fn file(&self) -> Option<PathBuf> {
        match &self.source {
            Source::Atlas(asset) => asset.get_path(),
            Source::Image(asset) => asset.get_path(),
        }
    }

    pub fn index(&self) -> Option<&String> {
        self.index.as_ref()
    }
}

impl Deref for ImageSheet {
    type Target = Image;
    fn deref(&self) -> &Image {
        &self.value
    }
}

/// Pixel data serialized with the grid policy, while `ImageSheet` retains the source asset separately.
type SheetGrid = GridOf<ColorU8, int, 2, RowMajorYDown, (), FmtImage, SerdeGrid>;

#[cfg(feature = "serde")]
impl Serialize for ImageSheet {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value.clone().with_serde::<SerdeGrid>().serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for ImageSheet {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = SheetGrid::deserialize(deserializer)?.with_serde::<SerdeImage>();
        Ok(Self { source: Source::Image(Asset::from_value(value.clone())), index: None, value, max_size: None })
    }
}

impl Load for ImageSheet {
    fn load_from_fs_at<P: AsRef<Path>>(path: P) -> FileResult<Self> {
        Self::load(path)
    }
}

impl Save for ImageSheet {
    fn save_to_fs_at<P: AsRef<Path>>(&self, _path: P) -> FileResult {
        ImageSheet::save(&mut self.clone())
    }
}
