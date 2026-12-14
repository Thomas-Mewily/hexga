use super::*;

/// How the texels of a [`GpuTexture`] are stored: the formats of the gpu library (wgpu) that hexga uses, wrapped.
///
/// The name says the channels and their type: `U8` and `U16` are unsigned integers read as `0..=1`, `F16` and `F32` are
/// 16 and 32 bits floats (they can go over `1`: HDR).
/// `Srgb` is for the colors that are blended in the sRGB space ([`RgbaU8`] for example), without it the channels are linear
/// (there is no sRGB format for 16 bits and floats).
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
    /// 16 bits for red, green, blue and alpha, linear. The gpu device needs [`wgpu::Features::TEXTURE_FORMAT_16BIT_NORM`]
    /// (native only), see [`Self::is_supported`].
    RgbaU16,
    /// 16 bits float (half) for red, green, blue and alpha, linear: HDR colors, filtered like the 8 bits ones.
    RgbaF16,
    /// 32 bits float for red, green, blue and alpha. It can't be filtered by default (see [`Sampler::NEAREST`]).
    RgbaF32,
}

impl TextureFormat {
    /// Every format.
    pub const ALL: [Self; 7] = [Self::RgbaU8Srgb, Self::RgbaU8, Self::BgraU8Srgb, Self::BgraU8, Self::RgbaU16, Self::RgbaF16, Self::RgbaF32];

    /// The colors are stored in the sRGB space: the gpu converts them from and to linear when they are written and read.
    pub fn is_srgb(self) -> bool {
        wgpu::TextureFormat::from(self).is_srgb()
    }

    /// The same format in the sRGB space, if there is one (only for 8 bits): itself otherwise.
    pub fn to_srgb(self) -> Self {
        Self::try_from(wgpu::TextureFormat::from(self).add_srgb_suffix()).unwrap_or(self)
    }

    /// The same format, linear: itself if it is already.
    pub fn to_linear(self) -> Self {
        Self::try_from(wgpu::TextureFormat::from(self).remove_srgb_suffix()).unwrap_or(self)
    }

    /// The gpu features that a device needs to create a texture of this format: none for most of them.
    pub fn required_features(self) -> wgpu::Features {
        wgpu::TextureFormat::from(self).required_features()
    }

    /// The gpu device (see [`Gpu`]) has what it takes to create a texture of this format.
    pub fn is_supported(self) -> bool {
        Gpu.device().features().contains(self.required_features())
    }

    /// Panics, with what to do about it, unless [`Self::is_supported`]: asked before using a lock for a texture of this format,
    /// a panic with a lock held would poison it.
    #[track_caller]
    pub fn assert_supported(self) {
        assert!(
            self.is_supported(),
            "the gpu device can't create a texture of format {self:?}: it needs {:?}, to ask for when the device is created (see `TextureFormat::optional_features`)",
            self.required_features()
        );
    }

    /// The features, needed by some formats, that `adapter` has: to ask for when the device is created
    /// (`required_features`), to be able to use every format that the adapter can handle.
    pub fn optional_features(adapter: &wgpu::Adapter) -> wgpu::Features {
        Self::ALL.iter().fold(wgpu::Features::empty(), |features, format| features | format.required_features()) & adapter.features()
    }
}

impl From<TextureFormat> for wgpu::TextureFormat {
    fn from(format: TextureFormat) -> Self {
        match format {
            TextureFormat::RgbaU8Srgb => Self::Rgba8UnormSrgb,
            TextureFormat::RgbaU8 => Self::Rgba8Unorm,
            TextureFormat::BgraU8Srgb => Self::Bgra8UnormSrgb,
            TextureFormat::BgraU8 => Self::Bgra8Unorm,
            TextureFormat::RgbaU16 => Self::Rgba16Unorm,
            TextureFormat::RgbaF16 => Self::Rgba16Float,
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
            wgpu::TextureFormat::Rgba16Unorm => Self::RgbaU16,
            wgpu::TextureFormat::Rgba16Float => Self::RgbaF16,
            wgpu::TextureFormat::Rgba32Float => Self::RgbaF32,
            unknown => return Err(unknown),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_format_goes_to_the_gpu_library_and_back() {
        for format in TextureFormat::ALL {
            assert_eq!(TextureFormat::try_from(wgpu::TextureFormat::from(format)), Ok(format));
        }
        let unknown = wgpu::TextureFormat::R8Unorm;
        assert_eq!(TextureFormat::try_from(unknown), Err(unknown));
    }

    #[test]
    fn only_the_16_bits_format_needs_a_feature() {
        for format in TextureFormat::ALL {
            let needs = if format == TextureFormat::RgbaU16 { wgpu::Features::TEXTURE_FORMAT_16BIT_NORM } else { wgpu::Features::empty() };
            assert_eq!(format.required_features(), needs, "{format:?}");
        }
    }

    #[test]
    fn srgb_twins() {
        assert_eq!(TextureFormat::BgraU8.to_srgb(), TextureFormat::BgraU8Srgb);
        assert_eq!(TextureFormat::RgbaU8Srgb.to_linear(), TextureFormat::RgbaU8);
        assert_eq!(TextureFormat::RgbaF16.to_srgb(), TextureFormat::RgbaF16);
        assert!(TextureFormat::BgraU8Srgb.is_srgb() && !TextureFormat::RgbaF16.is_srgb());
    }

    #[test]
    fn a_texel_has_the_size_of_its_format() {
        // The pixel types are copied as is: their size has to be the one of a texel.
        for (format, bytes) in [(TextureFormat::RgbaU8Srgb, 4), (TextureFormat::RgbaU16, 8), (TextureFormat::RgbaF16, 8), (TextureFormat::RgbaF32, 16)] {
            assert_eq!(wgpu::TextureFormat::from(format).block_copy_size(None), Some(bytes));
        }
    }
}
