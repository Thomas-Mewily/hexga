//! [`SerdeImageAnimation`]: an animation of images saved and loaded as a gif.
use super::*;
use ::image::{
    AnimationDecoder, Delay, Frame, RgbaImage,
    codecs::gif::{GifDecoder, GifEncoder, Repeat},
};
use hexga_encoding::{DeducedExtension, LoadAs, SaveAs};
use std::io::{Read, Write};

/// The encoding of an animation of images: saved and loaded as a gif file, serialized as a data URL of the gif
/// (like an [`Image`] is serialized as a data URL of a png).
///
/// The gif loops forever. Every frame should have the same size.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[doc(hidden)]
pub struct SerdeImageAnimation;

fn gif_extensions() -> impl Iterator<Item = &'static extension> {
    ["gif"].into_iter()
}

fn gif_error(action: &str, e: impl Display) -> EncodeError {
    EncodeError::custom(format!("Failed to {action} the .gif animation: {e}"))
}

impl<Idx, A> SaveAs<AnimationOf<ImageBaseOf<ColorU8, Idx, A>, SerdeImageAnimation>> for SerdeImageAnimation
where
    Idx: Integer,
    A: Allocator + Clone,
{
    fn media_type() -> &'static str {
        "image"
    }
    fn save_custom_extensions() -> impl Iterator<Item = &'static extension> {
        gif_extensions()
    }

    fn save_to_writer_with_custom_extension<'ext, W>(
        animation: &AnimationOf<ImageBaseOf<ColorU8, Idx, A>, SerdeImageAnimation>, writer: W, extension: Option<&'ext extension>,
    ) -> EncodeResult<DeducedExtension<'ext>>
    where
        W: Write,
    {
        let deduced_extension = extension.unwrap_or("gif");
        if deduced_extension != "gif" {
            return Err(EncodeError::save_unsupported_extension::<Image>(extension.map(|e| e.to_owned().into())));
        }

        let mut encoder = GifEncoder::new(writer);
        encoder.set_repeat(Repeat::Infinite).map_err(|e| gif_error("save", e))?;

        for frame in animation {
            let image = &frame.value;
            let bytes: &[u8] = hexga_core::bit::transmute_slice(image.pixels());
            let buffer = RgbaImage::from_raw(image.width().to_u32(), image.height().to_u32(), bytes.to_vec())
                .ok_or_else(|| EncodeError::custom("Invalid image size"))?;
            let delay = Delay::from_saturating_duration(std::time::Duration::from_secs_f64(frame.duration.secs() as f64));
            encoder.encode_frame(Frame::from_parts(buffer, 0, 0, delay)).map_err(|e| gif_error("save", e))?;
        }
        Ok(deduced_extension.into())
    }
}

impl<Idx, A> LoadAs<AnimationOf<ImageBaseOf<ColorU8, Idx, A>, SerdeImageAnimation>> for SerdeImageAnimation
where
    Idx: Integer,
    A: Allocator + Clone + Default,
{
    fn load_custom_extensions() -> impl Iterator<Item = &'static extension> {
        gif_extensions()
    }

    fn load_from_reader_with_custom_extension<R>(mut reader: R, extension: Option<&extension>) -> EncodeResult<AnimationOf<ImageBaseOf<ColorU8, Idx, A>, SerdeImageAnimation>>
    where
        R: Read,
    {
        if extension.is_some_and(|e| e != "gif") {
            return Err(EncodeError::load_unsupported_extension::<Image>(extension.map(|e| e.to_owned().into())));
        }

        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes)?;

        let decoder = GifDecoder::new(std::io::Cursor::new(bytes)).map_err(|e| gif_error("load", e))?;
        // The decoder composes each frame on the whole canvas: every frame has the size of the gif.
        let frames = decoder.into_frames().collect_frames().map_err(|e| gif_error("load", e))?;

        frames
            .into_iter()
            .map(|frame| {
                let (numerator, denominator) = frame.delay().numer_denom_ms();
                let duration = Duration::from_millis(numerator as float / Ord::max(denominator, 1) as float);

                let buffer = frame.into_buffer();
                let (width, height) = buffer.dimensions();
                let size = vector2(Idx::cast_from(width), Idx::cast_from(height));
                if size.x.to_u32() != width || size.y.to_u32() != height {
                    return Err(EncodeError::custom(format!("Image is too big: {}", vector2(width, height))));
                }

                let mut pixels = Vec::with_capacity_in(size.area_usize(), A::default());
                pixels.extend(buffer.into_raw().as_chunks::<4>().0.iter().map(|c| ColorU8::rgba(c[0], c[1], c[2], c[3])));
                let image = ImageBaseOf::from_vec(size, pixels).ok_or_else(|| EncodeError::custom("Invalid bytes len"))?;
                Ok(AnimationFrame::new(image, duration))
            })
            .collect::<EncodeResult<Vec<_>>>()
            .map(AnimationOf::from)
    }
}

/// The view serialized by `SerdeImageAnimation`: a data URL of the gif.
#[doc(hidden)]
pub struct ImageAnimationSerializeView<'a, G>(pub &'a G);

impl<'a, Idx, A> SerializeAs<&'a AnimationOf<ImageBaseOf<ColorU8, Idx, A>, SerdeImageAnimation>> for SerdeImageAnimation
where
    Idx: Integer,
    A: Allocator,
{
    type View = ImageAnimationSerializeView<'a, AnimationOf<ImageBaseOf<ColorU8, Idx, A>, SerdeImageAnimation>>;
    fn view(animation: &'a AnimationOf<ImageBaseOf<ColorU8, Idx, A>, SerdeImageAnimation>) -> Self::View {
        ImageAnimationSerializeView(animation)
    }
}

#[cfg(feature = "serde")]
impl<'a, Idx, A> Serialize for ImageAnimationSerializeView<'a, AnimationOf<ImageBaseOf<ColorU8, Idx, A>, SerdeImageAnimation>>
where
    Idx: Integer,
    A: Allocator,
    SerdeImageAnimation: SaveAs<AnimationOf<ImageBaseOf<ColorU8, Idx, A>, SerdeImageAnimation>>,
{
    fn serialize<Ser>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error>
    where
        Ser: Serializer,
    {
        use serde::ser::Error;

        if serializer.is_human_readable() {
            serializer.serialize_str(&self.0.to_url("gif").map_err(Ser::Error::custom)?)
        } else {
            serializer.serialize_bytes(&self.0.to_url_bin("gif").map_err(Ser::Error::custom)?)
        }
    }
}

#[cfg(feature = "serde")]
impl<'de, Idx, A> DeserializeAs<'de, AnimationOf<ImageBaseOf<ColorU8, Idx, A>, SerdeImageAnimation>> for SerdeImageAnimation
where
    Idx: Integer,
    A: Allocator,
    SerdeImageAnimation: LoadAs<AnimationOf<ImageBaseOf<ColorU8, Idx, A>, SerdeImageAnimation>>,
{
    fn deserialize<De>(deserializer: De) -> Result<AnimationOf<ImageBaseOf<ColorU8, Idx, A>, SerdeImageAnimation>, De::Error>
    where
        De: Deserializer<'de>,
    {
        use hexga_encoding::BytesVisitor;
        use serde::de::Error;

        type Anim<Idx, A> = AnimationOf<ImageBaseOf<ColorU8, Idx, A>, SerdeImageAnimation>;
        if deserializer.is_human_readable() {
            let url = String::deserialize(deserializer)?;
            Anim::<Idx, A>::from_url(&url).map_err(De::Error::custom)
        } else {
            let bytes = deserializer.deserialize_byte_buf(BytesVisitor)?;
            Anim::<Idx, A>::from_bin_url(&bytes)
                // Raw bytes of a gif file
                .or_else(|_| Anim::<Idx, A>::load_from_bytes_with_extension(&bytes, None))
                .map_err(De::Error::custom)
        }
    }
}
