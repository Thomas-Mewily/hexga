use super::*;

#[repr(transparent)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GpuSampler {
    pub lib_wgpu: wgpu::Sampler,
}
impl From<wgpu::Sampler> for GpuSampler {
    fn from(wgpu: wgpu::Sampler) -> Self {
        Self { lib_wgpu: wgpu }
    }
}
impl From<GpuSampler> for wgpu::Sampler {
    fn from(sampler: GpuSampler) -> Self {
        sampler.lib_wgpu
    }
}
impl Default for GpuSampler {
    fn default() -> Self {
        Self::linear()
    }
}
impl GpuSampler {
    /// alias for `Self::nearest()`, which is the default for pixel art.
    pub fn pixel_art() -> Self {
        Self::nearest()
    }
    /// Reuses the nearest sampler cached by the current GPU context.
    pub fn nearest() -> Self {
        let gpu = &*Gpu;
        gpu.nearest_sampler.get_or_init(|| Self::create(wgpu::FilterMode::Nearest)).clone().into()
    }

    /// Reuses the linear sampler cached by the current GPU context.
    pub fn linear() -> Self {
        let gpu = &*Gpu;
        gpu.linear_sampler.get_or_init(|| Self::create(wgpu::FilterMode::Linear)).clone().into()
    }

    fn create(filter: wgpu::FilterMode) -> wgpu::Sampler {
        Gpu.device().create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: filter,
            min_filter: filter,
            mipmap_filter: filter,
            ..Default::default()
        })
    }
}
