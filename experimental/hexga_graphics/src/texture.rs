//! Texture related types, re-exported from [`hexga_wgpu`].

pub use hexga_wgpu::{
    GetGpuTexture, GpuImage, RenderTarget, Sampled, Sampler, SamplerAddress, SamplerAddressExt, SamplerFilter, SamplerFilterExt, Texture,
};

pub mod prelude {
    pub use super::{GpuImage, RenderTarget, Sampled, Sampler, SamplerAddress, SamplerFilter, Texture};
}

pub mod traits {
    pub use super::{GetGpuTexture, SamplerAddressExt, SamplerFilterExt};
}
