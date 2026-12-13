//! [`Gif`]: an animation of images, saved and loaded as a `.gif`.
use super::*;
use ::image::{
    AnimationDecoder, Delay, Frame, RgbaImage,
    codecs::gif::{GifDecoder, GifEncoder, Repeat},
};
use hexga_encoding::{DeducedExtension, MediaType};
use std::io::{Cursor, Read, Write};

/// An animation of images, saved and loaded as a `.gif`: the durations of its frames, and if it repeats (a gif that
/// loops forever). Serialized as a data URL of the gif, like an [`Image`] is serialized as a data URL of a png.
///
/// Every frame has the size of the gif. Its value is a copy of the image: to draw it, turn its images into textures
/// (see [`AnimationModel::map`]).
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Gif(pub AnimationModel<Image>);

impl Gif {
    pub fn new(animation: AnimationModel<Image>) -> Self {
        Self(animation)
    }
    pub fn into_animation(self) -> AnimationModel<Image> {
        self.0
    }
}

impl Deref for Gif {
    type Target = AnimationModel<Image>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for Gif {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
impl From<AnimationModel<Image>> for Gif {
    fn from(animation: AnimationModel<Image>) -> Self {
        Self(animation)
    }
}
impl From<Gif> for AnimationModel<Image> {
    fn from(gif: Gif) -> Self {
        gif.0
    }
}

impl IAnimationModel for Gif {
    type Value = Image;
    fn duration(&self) -> Duration {
        self.0.duration()
    }
    fn repeat(&self) -> bool {
        self.0.repeat()
    }
    fn value_at(&self, time: Duration) -> Option<Image> {
        self.0.value_at(time)
    }
}

const GIF: &extension = "gif";

fn gif_error(action: &str, e: impl Display) -> EncodeError {
    EncodeError::custom(format!("Failed to {action} the .gif animation: {e}"))
}

impl MediaType for Gif {
    fn media_type() -> &'static str {
        "image"
    }
}

impl Save for Gif {
    fn save_custom_extensions() -> impl Iterator<Item = &'static extension> {
        [GIF].into_iter()
    }

    fn save_to_writer_with_custom_extension<'ext, W>(&self, writer: W, extension: Option<&'ext extension>) -> EncodeResult<DeducedExtension<'ext>>
    where
        W: Write,
    {
        if extension.is_some_and(|e| e != GIF) {
            return Err(EncodeError::save_unsupported_extension::<Self>(extension.map(|e| e.to_owned().into())));
        }

        let mut encoder = GifEncoder::new(writer);
        // Without a loop count, a gif plays once.
        if self.repeat() {
            encoder.set_repeat(Repeat::Infinite).map_err(|e| gif_error("save", e))?;
        }
        // A gif only plays forward: ping-pong is written in the order it plays.
        for frame in self.keyframes().iter() {
            let image = &frame.value;
            let bytes: &[u8] = hexga_core::bit::transmute_slice(image.pixels());
            let buffer = RgbaImage::from_raw(image.width().to_u32(), image.height().to_u32(), bytes.to_vec())
                .ok_or_else(|| EncodeError::custom("Invalid image size"))?;
            // A gif counts in hundredths of a second, and the encoder truncates: rounded first, else 0.12 s (a bit less
            // as a float) is written 0.11 s.
            let hundredths = (frame.duration.secs() as f64 * 100.).round() as u64;
            let delay = Delay::from_saturating_duration(std::time::Duration::from_millis(hundredths * 10));
            encoder.encode_frame(Frame::from_parts(buffer, 0, 0, delay)).map_err(|e| gif_error("save", e))?;
        }
        Ok(GIF.into())
    }
}

impl Load for Gif {
    fn load_custom_extensions() -> impl Iterator<Item = &'static extension> {
        [GIF].into_iter()
    }

    fn load_from_reader_with_custom_extension<R>(mut reader: R, extension: Option<&extension>) -> EncodeResult<Self>
    where
        R: Read,
    {
        if extension.is_some_and(|e| e != GIF) {
            return Err(EncodeError::load_unsupported_extension::<Self>(extension.map(|e| e.to_owned().into())));
        }
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes)?;

        // Only a gif that loops forever repeats (`image` doesn't tell a gif without loop count from it).
        let repeat = ::gif::DecodeOptions::new()
            .read_info(Cursor::new(&bytes))
            .map_err(|e| gif_error("load", e))?
            .repeat()
            == ::gif::Repeat::Infinite;

        let decoder = GifDecoder::new(Cursor::new(bytes)).map_err(|e| gif_error("load", e))?;
        // The decoder composes each frame on the whole canvas: every frame has the size of the gif.
        let frames = decoder.into_frames().collect_frames().map_err(|e| gif_error("load", e))?;

        let frames = frames
            .into_iter()
            .map(|frame| {
                let (numerator, denominator) = frame.delay().numer_denom_ms();
                let duration = Duration::from_millis(numerator as float / Ord::max(denominator, 1) as float);

                let buffer = frame.into_buffer();
                let (width, height) = buffer.dimensions();
                let size = vector2(int::cast_from(width), int::cast_from(height));
                if size.x.to_u32() != width || size.y.to_u32() != height {
                    return Err(EncodeError::custom(format!("Image is too big: {}", vector2(width, height))));
                }
                let pixels: Vec<ColorU8> = buffer.into_raw().as_chunks::<4>().0.iter().map(|c| ColorU8::rgba(c[0], c[1], c[2], c[3])).collect();
                let image = Image::from_vec(size, pixels).ok_or_else(|| EncodeError::custom("Invalid bytes len"))?;
                Ok(AnimationFrame::new(image, duration))
            })
            .collect::<EncodeResult<Vec<_>>>()?;
        Ok(Self(AnimationModel::from(frames).with_repeat(repeat)))
    }
}

impl AnimationFileLoadSave for Gif {}

#[cfg(feature = "serde")]
impl Serialize for Gif {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use hexga_encoding::UrlSerializer;
        serializer.serialize_with_encoding(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Gif {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use hexga_encoding::{BytesVisitor, FromUrl};
        use serde::de::Error;

        if deserializer.is_human_readable() {
            let url = String::deserialize(deserializer)?;
            Self::from_url(&url).map_err(D::Error::custom)
        } else {
            let bytes = deserializer.deserialize_byte_buf(BytesVisitor)?;
            Self::from_bin_url(&bytes)
                // The bytes of a gif file
                .or_else(|_| Self::load_from_bytes_with_extension(&bytes, Some(GIF)))
                .map_err(D::Error::custom)
        }
    }
}
