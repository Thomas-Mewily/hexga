use super::*;

mod surface;
pub use surface::*;

mod sampler;
pub use sampler::*;

// Todo: auto pack / atlas texture
mod texture;
pub use texture::*;

mod render_target;
pub use render_target::*;

pub mod prelude {
    pub use super::sampler::{Sampler, SamplerAddress, SamplerFilter};
    pub use super::render_target::RenderTarget;
    pub use super::texture::Texture;
    pub use super::surface::{GpuSurface, GpuSurfaceConfigured};
    pub use super::traits::*;
}

pub mod traits {
    pub use super::sampler::{SamplerAddressExt, SamplerFilterExt};
}
