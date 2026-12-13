//! [`Aseprite`]: an animation loaded from an Aseprite file (`.aseprite`, `.ase`).
use super::*;
use hexga_encoding::{DeducedExtension, MediaType};
use std::{
    io::{Cursor, Read, Write},
    ops::RangeInclusive,
};

/// An animation loaded from an Aseprite file (`.aseprite`, `.ase`): its frames (the visible layers, merged), their
/// durations, and its tags.
///
/// As a model, it is the whole timeline, and repeats. The tags are animations too: see [`Self::tag`] and
/// [`Self::to_animations`].
///
/// Saved as it was loaded (the same file): it can't be changed, this crate can't write the Aseprite format.
#[derive(Clone, PartialEq, Debug)]
pub struct Aseprite {
    animation: AnimationModel<Image>,
    tags: Vec<AsepriteTag>,
    /// The file it was loaded from.
    bytes: Arc<[u8]>,
}

/// A tag of an Aseprite file: some frames played as an animation.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AsepriteTag {
    pub name: String,
    /// The indices of its frames, in the timeline.
    pub frames: RangeInclusive<usize>,
    pub direction: AsepriteDirection,
}

/// How the frames of a tag are played.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum AsepriteDirection {
    #[default]
    Forward,
    Reverse,
    /// Forward, then backward (the first and last frames are not played twice).
    PingPong,
}

impl Aseprite {
    /// The whole timeline.
    pub fn animation(&self) -> &AnimationModel<Image> {
        &self.animation
    }
    pub fn tags(&self) -> &[AsepriteTag] {
        &self.tags
    }

    /// The frames of the tag, in the order they are played.
    pub fn tag(&self, name: &str) -> Option<AnimationModel<Image>> {
        let tag = self.tags.iter().find(|tag| tag.name == name)?;
        let (start, end) = (*tag.frames.start(), *tag.frames.end());
        let indices: Vec<usize> = match tag.direction {
            AsepriteDirection::Forward => (start..=end).collect(),
            AsepriteDirection::Reverse => (start..=end).rev().collect(),
            AsepriteDirection::PingPong => (start..=end).chain((start + 1..end).rev()).collect(),
        };
        let frames = self.animation.frames();
        Some(indices.into_iter().filter_map(|index| frames.get(index).cloned()).collect())
    }

    /// Its tags, as a pack of animations named after them.
    pub fn to_animations(&self) -> Animations<AnimationModel<Image>> {
        let mut animations = Animations::new();
        for tag in &self.tags {
            if let Some(animation) = self.tag(&tag.name) {
                animations.insert(tag.name.clone(), AnimationNode::Model(animation));
            }
        }
        animations
    }
}

impl IAnimationModel for Aseprite {
    type Value = Image;
    fn duration(&self) -> Duration {
        self.animation.duration()
    }
    fn repeat(&self) -> bool {
        self.animation.repeat()
    }
    fn value_at(&self, time: Duration) -> Option<Image> {
        self.animation.value_at(time)
    }
}

const EXTENSIONS: [&extension; 2] = ["aseprite", "ase"];

fn aseprite_error(e: impl Display) -> EncodeError {
    EncodeError::custom(format!("Failed to load the .aseprite file: {e}"))
}

impl MediaType for Aseprite {
    fn media_type() -> &'static str {
        "image"
    }
}

impl Load for Aseprite {
    fn load_custom_extensions() -> impl Iterator<Item = &'static extension> {
        EXTENSIONS.into_iter()
    }

    fn load_from_reader_with_custom_extension<R>(mut reader: R, extension: Option<&extension>) -> EncodeResult<Self>
    where
        R: Read,
    {
        if extension.is_some_and(|e| !EXTENSIONS.iter().any(|x| *x == e)) {
            return Err(EncodeError::load_unsupported_extension::<Self>(extension.map(|e| e.to_owned().into())));
        }
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes)?;
        let file = asefile::AsepriteFile::read(Cursor::new(&bytes)).map_err(aseprite_error)?;

        let frames = (0..file.num_frames())
            .map(|index| {
                let frame = file.frame(index);
                let buffer = frame.image();
                let (width, height) = buffer.dimensions();
                let size = vector2(int::cast_from(width), int::cast_from(height));
                if size.x.to_u32() != width || size.y.to_u32() != height {
                    return Err(EncodeError::custom(format!("Image is too big: {}", vector2(width, height))));
                }
                let pixels: Vec<ColorU8> = buffer.into_raw().as_chunks::<4>().0.iter().map(|c| ColorU8::rgba(c[0], c[1], c[2], c[3])).collect();
                let image = Image::from_vec(size, pixels).ok_or_else(|| EncodeError::custom("Invalid bytes len"))?;
                Ok(AnimationFrame::new(image, Duration::from_millis(frame.duration() as float)))
            })
            .collect::<EncodeResult<Vec<_>>>()?;

        let tags = (0..file.num_tags())
            .map(|index| {
                let tag = file.tag(index);
                #[allow(unreachable_patterns)]
                let direction = match tag.animation_direction() {
                    asefile::AnimationDirection::Reverse => AsepriteDirection::Reverse,
                    asefile::AnimationDirection::PingPong => AsepriteDirection::PingPong,
                    _ => AsepriteDirection::Forward,
                };
                AsepriteTag { name: tag.name().to_owned(), frames: tag.from_frame() as usize..=tag.to_frame() as usize, direction }
            })
            .collect();

        Ok(Self { animation: AnimationModel::from(frames), tags, bytes: bytes.into() })
    }
}

impl Save for Aseprite {
    fn save_custom_extensions() -> impl Iterator<Item = &'static extension> {
        EXTENSIONS.into_iter()
    }

    /// The file it was loaded from.
    fn save_to_writer_with_custom_extension<'ext, W>(&self, mut writer: W, extension: Option<&'ext extension>) -> EncodeResult<DeducedExtension<'ext>>
    where
        W: Write,
    {
        match extension {
            Some(extension) if EXTENSIONS.iter().any(|x| *x == extension) => {
                writer.write_all(&self.bytes)?;
                Ok(extension.into())
            }
            None => {
                writer.write_all(&self.bytes)?;
                Ok(EXTENSIONS[0].into())
            }
            Some(_) => Err(EncodeError::save_unsupported_extension::<Self>(extension.map(|e| e.to_owned().into()))),
        }
    }
}

impl AnimationFileLoadSave for Aseprite {}

/// A data URL of the file.
#[cfg(feature = "serde")]
impl Serialize for Aseprite {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use hexga_encoding::UrlSerializer;
        serializer.serialize_with_encoding(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Aseprite {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use hexga_encoding::{BytesVisitor, FromUrl};
        use serde::de::Error;

        if deserializer.is_human_readable() {
            let url = String::deserialize(deserializer)?;
            Self::from_url(&url).map_err(D::Error::custom)
        } else {
            let bytes = deserializer.deserialize_byte_buf(BytesVisitor)?;
            Self::from_bin_url(&bytes)
                .or_else(|_| Self::load_from_bytes_with_extension(&bytes, Some(EXTENSIONS[0])))
                .map_err(D::Error::custom)
        }
    }
}
