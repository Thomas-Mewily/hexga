use super::*;

mod surface;
pub use surface::*;

mod sampler;
pub use sampler::*;

// Todo: auto pack / atlas texture
mod texture;
pub use texture::*;

pub mod prelude {
    pub use super::sampler::GpuSampler;
    pub use super::texture::{Texture, TextureSampled};
    pub use super::surface::{GpuSurface, GpuSurfaceConfigured};
    pub use super::traits::*;
}

pub mod traits {}
