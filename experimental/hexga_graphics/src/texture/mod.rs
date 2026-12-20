//! Texture related types: the ones of [`hexga_wgpu`], and the [`Texture`] packed in an atlas by the [`TexturePacker`].
use super::*;

pub use hexga_wgpu::experimental::GpuTexture;
pub use hexga_wgpu::{
    GetGpuTexture, GpuImage, GpuPixel, GpuTexel, RenderTarget, Sampled, Sampler, SamplerAddress, SamplerAddressExt, SamplerFilter, SamplerFilterExt, TextureFormat,
};

mod atlas;

mod packer;
pub use packer::*;

mod texture;
pub use texture::*;

mod region;
pub use region::*;

mod profile;
pub use profile::*;

/// A [`Texture`] ready to be drawn: with the [`Sampler`] that reads it.
///
/// What takes a `TextureSampled` takes a [`Texture`] too, read with the default sampler ([`Sampler::default`]): prefer it, and
/// use this to choose the sampler of one texture (ex: `Sampled::new(texture, Sampler::NEAREST)`), or [`Sampled::with_sampler`].
pub type TextureSampled = Sampled<Texture>;

impl From<&Texture> for TextureSampled {
    #[inline]
    fn from(texture: &Texture) -> Self {
        Self::from(texture.clone_handle())
    }
}
impl From<Texture> for Option<TextureSampled> {
    fn from(texture: Texture) -> Self {
        Some(TextureSampled::from(texture))
    }
}
impl From<&Texture> for Option<TextureSampled> {
    fn from(texture: &Texture) -> Self {
        Some(TextureSampled::from(texture))
    }
}

pub mod prelude {
    pub use super::{GpuImage, GpuTexture, Texture, TextureRegion, RenderTarget, Sampled, Sampler, SamplerAddress, SamplerFilter, TextureFormat, TextureSampled, TexturePacker};
}

pub mod traits {
    pub use super::{GetGpuTexture, GpuPixel, GpuTexel, ITexture, ITextureRect, SamplerAddressExt, SamplerFilterExt, TexturePackerExt};
    pub use hexga::packing::Pages;
}
