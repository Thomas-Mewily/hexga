use super::*;
use hexga::image::ImageBaseOf;

/// A texture ready to be drawn: a [`GpuTexture`], and the [`Sampler`] that reads it.
///
/// Cheap to clone: it only holds handles. Two textures are equal when they share the same gpu texture and sampler.
pub type Texture = Sampled<GpuTexture>;

impl From<Texture> for GpuTexture {
    fn from(texture: Texture) -> Self {
        texture.value
    }
}

/// Read with the default sampler ([`Sampler::default`]).
impl<Idx> From<&ImageBaseOf<RgbaU8, Idx>> for Texture
where
    Idx: Integer,
{
    fn from(image: &ImageBaseOf<RgbaU8, Idx>) -> Self {
        GpuTexture::from(image).into()
    }
}
/// Read with the default sampler ([`Sampler::default`]).
impl<C, Idx> From<ImageBaseOf<C, Idx>> for Texture
where
    C: IColor<ToRgba<u8> = RgbaU8>,
    Idx: Integer,
    u8: CastRangeFrom<C::Component>,
{
    fn from(image: ImageBaseOf<C, Idx>) -> Self {
        GpuTexture::from(image).into()
    }
}

/// Reads the pixels back from the gpu (blocking), see [`GpuTexture`].
impl TryFrom<&Texture> for Image {
    type Error = EncodeError;
    fn try_from(texture: &Texture) -> Result<Self, Self::Error> {
        Self::try_from(&texture.value)
    }
}
impl TryFrom<Texture> for Image {
    type Error = EncodeError;
    fn try_from(texture: Texture) -> Result<Self, Self::Error> {
        Self::try_from(&texture.value)
    }
}
