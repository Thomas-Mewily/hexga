use super::*;

/// A pixel that can be stored in a gpu texture: its color precision.
///
/// Implement it for another pixel type to store it in a [`GpuTexture`]: the type is copied as is, so it has to be the
/// same bytes as one texel of [`Self::FORMAT`].
pub trait GpuPixel: Copy + bit::BitAllUsed + 'static {
    /// The format of a texture of this pixel.
    const FORMAT: TextureFormat;

    /// Fully transparent black.
    const TRANSPARENT: Self;
}

/// 8 bits for each channel, sRGB.
impl GpuPixel for RgbaU8 {
    const FORMAT: TextureFormat = TextureFormat::RgbaU8Srgb;
    const TRANSPARENT: Self = RgbaU8::new(0, 0, 0, 0);
}

/// 32 bits float for each channel. A texture of this format can't be filtered by default (see [`Sampler::NEAREST`]).
impl GpuPixel for RgbaF32 {
    const FORMAT: TextureFormat = TextureFormat::RgbaF32;
    const TRANSPARENT: Self = RgbaF32::new(0., 0., 0., 0.);
}
