use super::*;

mod surface;
pub use surface::*;

mod sampler;
pub use sampler::*;

// Todo: auto pack / atlas texture
mod texture;
pub use texture::*;

mod sampled;
pub use sampled::*;

mod render_target;
pub use render_target::*;

mod gpu_image;
pub use gpu_image::*;

pub mod prelude {
    pub use super::sampler::{Sampler, SamplerAddress, SamplerFilter};
    pub use super::gpu_image::{DirtyRegion, GpuImage, GpuPixel};
    pub use super::render_target::RenderTarget;
    pub use super::sampled::Sampled;
    pub use super::texture::Texture;
    pub use super::surface::{GpuSurface, GpuSurfaceConfigured};
    pub use super::traits::*;
}

pub mod traits {
    pub use super::gpu_image::GetGpuTexture;
    pub use super::sampler::{SamplerAddressExt, SamplerFilterExt};
}
