use super::*;

/// How the texels of a [`GpuTexture`] are stored: the formats of the gpu library (wgpu) that hexga uses, wrapped.
///
/// The name says the channels and their type: `U8` is an unsigned 8 bits integer read as `0..=1`, `F32` a 32 bits float.
/// `Srgb` is for the colors that are blended in the sRGB space ([`RgbaU8`] for example), without it the channels are linear.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum TextureFormat {
    /// 8 bits for red, green, blue and alpha, sRGB.
    RgbaU8Srgb,
    /// 8 bits for red, green, blue and alpha, linear.
    RgbaU8,
    /// 8 bits for blue, green, red and alpha, sRGB: the order of most of the surfaces.
    BgraU8Srgb,
    /// 8 bits for blue, green, red and alpha, linear.
    BgraU8,
    /// 32 bits float for red, green, blue and alpha. It can't be filtered by default (see [`Sampler::NEAREST`]).
    RgbaF32,
}

impl From<TextureFormat> for wgpu::TextureFormat {
    fn from(format: TextureFormat) -> Self {
        match format {
            TextureFormat::RgbaU8Srgb => Self::Rgba8UnormSrgb,
            TextureFormat::RgbaU8 => Self::Rgba8Unorm,
            TextureFormat::BgraU8Srgb => Self::Bgra8UnormSrgb,
            TextureFormat::BgraU8 => Self::Bgra8Unorm,
            TextureFormat::RgbaF32 => Self::Rgba32Float,
        }
    }
}

/// Fails, with the format, when hexga doesn't know it.
impl TryFrom<wgpu::TextureFormat> for TextureFormat {
    type Error = wgpu::TextureFormat;

    fn try_from(format: wgpu::TextureFormat) -> Result<Self, Self::Error> {
        Ok(match format {
            wgpu::TextureFormat::Rgba8UnormSrgb => Self::RgbaU8Srgb,
            wgpu::TextureFormat::Rgba8Unorm => Self::RgbaU8,
            wgpu::TextureFormat::Bgra8UnormSrgb => Self::BgraU8Srgb,
            wgpu::TextureFormat::Bgra8Unorm => Self::BgraU8,
            wgpu::TextureFormat::Rgba32Float => Self::RgbaF32,
            unknown => return Err(unknown),
        })
    }
}
