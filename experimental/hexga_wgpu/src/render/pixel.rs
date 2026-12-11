use super::*;
use std::borrow::Cow;

/// One texel as the gpu stores it: the type is copied as is, so it has to be the same bytes as one texel of [`Self::FORMAT`].
///
/// [`RgbaU8`], [`RgbaU16`] and [`RgbaF32`] are texels, and so are their own [`GpuPixel`]. Implement it for another type to
/// store it in a [`GpuTexture`] without a conversion.
pub trait GpuTexel: Copy + bit::BitAllUsed + 'static {
    /// The format of a texture of these texels.
    const FORMAT: TextureFormat;

    /// Fully transparent black.
    const TRANSPARENT: Self;
}

/// 8 bits for each channel, sRGB.
impl GpuTexel for RgbaU8 {
    const FORMAT: TextureFormat = TextureFormat::RgbaU8Srgb;
    const TRANSPARENT: Self = RgbaU8::new(0, 0, 0, 0);
}

/// 16 bits for each channel, linear. Needs [`wgpu::Features::TEXTURE_FORMAT_16BIT_NORM`], see [`TextureFormat::is_supported`].
impl GpuTexel for RgbaU16 {
    const FORMAT: TextureFormat = TextureFormat::RgbaU16;
    const TRANSPARENT: Self = RgbaU16::new(0, 0, 0, 0);
}

/// 32 bits float for each channel, linear. A texture of this format can't be filtered by default (see [`Sampler::NEAREST`]).
impl GpuTexel for RgbaF32 {
    const FORMAT: TextureFormat = TextureFormat::RgbaF32;
    const TRANSPARENT: Self = RgbaF32::new(0., 0., 0., 0.);
}

/// A pixel that can be written in a gpu texture: its color precision.
///
/// The gpu stores [`Self::Texel`]s: a pixel that is a [`GpuTexel`] is written as is, any other one is converted to its texel,
/// the closest one the gpu has, when it is written (so a texture can't give it back).
///
/// | pixel                     | stored as | gpu format                             |
/// |---------------------------|-----------|----------------------------------------|
/// | [`RgbaU8`]                | itself    | `Rgba8UnormSrgb`                       |
/// | [`RgbaU16`]               | itself    | `Rgba16Unorm` (needs a feature)        |
/// | [`RgbaF32`]               | itself    | `Rgba32Float`                          |
/// | [`RgbaF64`]               | [`RgbaF32`] | `Rgba32Float`                        |
/// | [`HslaF32`], [`HslaF64`]  | [`RgbaF32`] | `Rgba32Float`                        |
///
/// There is no gpu format with 64 bits channels. [`HslaF32`] and [`HslaF64`] are only a way to write an rgba color: the gpu
/// blends the channels of a texture linearly (to filter it) and samples them as red, green, blue and alpha, which would be wrong
/// for a hue (a color between a hue of `0.9` and of `0.1` is not the one of `0.5`), so they are converted to rgba, not stored.
/// To store a color with 8 bits, convert the image ([`ToColor::to_rgba_u8`]) before.
pub trait GpuPixel: Copy + 'static {
    /// What the gpu stores for this pixel.
    type Texel: GpuTexel;

    /// The texel of the pixel.
    fn to_texel(self) -> Self::Texel;

    /// The texels of `pixels`, in the same order: borrowed when the pixels are texels.
    fn to_texels(pixels: &[Self]) -> Cow<'_, [Self::Texel]> {
        Cow::Owned(pixels.iter().map(|pixel| pixel.to_texel()).collect())
    }
}

/// A texel is its own pixel: nothing to convert.
impl<T: GpuTexel> GpuPixel for T {
    type Texel = T;

    fn to_texel(self) -> T {
        self
    }

    fn to_texels(pixels: &[T]) -> Cow<'_, [T]> {
        Cow::Borrowed(pixels)
    }
}

/// Rounded to 32 bits floats.
impl GpuPixel for RgbaF64 {
    type Texel = RgbaF32;

    fn to_texel(self) -> RgbaF32 {
        self.to_rgba_f32()
    }
}

/// Converted to rgba, see [`GpuPixel`].
impl GpuPixel for HslaF32 {
    type Texel = RgbaF32;

    fn to_texel(self) -> RgbaF32 {
        self.to_rgba_f32()
    }
}

/// Converted to rgba, rounded to 32 bits floats, see [`GpuPixel`].
impl GpuPixel for HslaF64 {
    type Texel = RgbaF32;

    fn to_texel(self) -> RgbaF32 {
        self.to_rgba_f32()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: RgbaF32, b: RgbaF32) -> bool {
        [(a.r, b.r), (a.g, b.g), (a.b, b.b), (a.a, b.a)].iter().all(|(a, b)| (a - b).abs() < 1e-5)
    }

    #[test]
    fn a_texel_is_its_own_pixel_and_is_not_copied() {
        let pixels = [RgbaU16::new(1, 2, 3, 4), RgbaU16::new(5, 6, 7, 8)];
        assert!(matches!(<RgbaU16 as GpuPixel>::to_texels(&pixels), Cow::Borrowed(texels) if texels == pixels));
        assert_eq!(RgbaU16::new(9, 8, 7, 6).to_texel(), RgbaU16::new(9, 8, 7, 6));
    }

    #[test]
    fn the_formats_of_the_texels() {
        assert_eq!(<RgbaU8 as GpuTexel>::FORMAT, TextureFormat::RgbaU8Srgb);
        assert_eq!(<RgbaU16 as GpuTexel>::FORMAT, TextureFormat::RgbaU16);
        assert_eq!(<RgbaF32 as GpuTexel>::FORMAT, TextureFormat::RgbaF32);
        // A converted pixel is stored like its texel.
        assert_eq!(<<RgbaF64 as GpuPixel>::Texel as GpuTexel>::FORMAT, TextureFormat::RgbaF32);
        assert_eq!(<<HslaF32 as GpuPixel>::Texel as GpuTexel>::FORMAT, TextureFormat::RgbaF32);
        assert_eq!(<<HslaF64 as GpuPixel>::Texel as GpuTexel>::FORMAT, TextureFormat::RgbaF32);
    }

    #[test]
    fn a_wider_float_is_rounded() {
        let pixels = [RgbaF64::new(1., 0.5, 0.25, 0.), RgbaF64::new(0., 0., 0., 1.)];
        let texels = <RgbaF64 as GpuPixel>::to_texels(&pixels);
        assert!(matches!(texels, Cow::Owned(_)));
        assert_eq!(&*texels, [RgbaF32::new(1., 0.5, 0.25, 0.), RgbaF32::new(0., 0., 0., 1.)]);
    }

    #[test]
    fn a_hsla_color_is_stored_as_the_rgba_one() {
        assert!(close(HslaF32::RED.to_texel(), RgbaF32::new(1., 0., 0., 1.)));
        assert!(close(HslaF32::GREEN.to_texel(), RgbaF32::new(0., 1., 0., 1.)));
        assert!(close(HslaF64::BLUE.to_texel(), RgbaF32::new(0., 0., 1., 1.)));
        assert!(close(HslaF64::WHITE.to_texel(), RgbaF32::new(1., 1., 1., 1.)));
        // The alpha is kept, and the lightness gives a gray.
        assert!(close(HslaF32::hsla(0.3, 0., 0.5, 0.25).to_texel(), RgbaF32::new(0.5, 0.5, 0.5, 0.25)));
    }

    #[test]
    fn transparent_is_the_same_for_every_texel() {
        assert_eq!(<RgbaU8 as GpuTexel>::TRANSPARENT, RgbaU8::new(0, 0, 0, 0));
        assert_eq!(<RgbaU16 as GpuTexel>::TRANSPARENT, RgbaU16::new(0, 0, 0, 0));
        assert_eq!(<RgbaF32 as GpuTexel>::TRANSPARENT, RgbaF32::new(0., 0., 0., 0.));
    }
}
