use super::*;

#[repr(transparent)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GpuSampler {
    pub lib_wgpu: wgpu::Sampler,
}
impl CloneHandle for GpuSampler {}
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
/// The sampler of [`Sampler::default`]: created once, then cached by the current GPU context.
impl Default for GpuSampler {
    fn default() -> Self {
        Self::from(Sampler::default())
    }
}
/// How a [`GpuSampler`] reads between 2 pixels.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum SamplerFilter {
    /// The closest pixel: sharp, for pixel art.
    Nearest,
    /// Blends the closest pixels.
    #[default]
    Linear,
}
impl From<SamplerFilter> for wgpu::FilterMode {
    fn from(filter: SamplerFilter) -> Self {
        match filter {
            SamplerFilter::Nearest => Self::Nearest,
            SamplerFilter::Linear => Self::Linear,
        }
    }
}

/// What a [`GpuSampler`] reads for an uv outside of `0..=1`.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum SamplerAddress {
    /// The pixel of the border.
    #[default]
    ClampToEdge,
    /// The texture is repeated.
    Repeat,
    /// The texture is repeated, flipped one time out of two.
    MirrorRepeat,
}
impl From<SamplerAddress> for wgpu::AddressMode {
    fn from(address: SamplerAddress) -> Self {
        match address {
            SamplerAddress::ClampToEdge => Self::ClampToEdge,
            SamplerAddress::Repeat => Self::Repeat,
            SamplerAddress::MirrorRepeat => Self::MirrorRepeat,
        }
    }
}

/// How a texture is read: a filter and an address, that can be described, changed and serialized before the gpu exists.
///
/// The [`GpuSampler`] is only asked for (with [`From`]) when needed, every time: the gpu context caches one per
/// filter and address, and the gpu must be initialized.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Sampler {
    pub filter: SamplerFilter,
    pub address: SamplerAddress,
}

impl Sampler {
    pub const fn new(filter: SamplerFilter, address: SamplerAddress) -> Self {
        Self { filter, address }
    }
    /// Better for pixel art.
    pub const NEAREST: Self = Self::new(SamplerFilter::Nearest, SamplerAddress::ClampToEdge);
    pub const LINEAR: Self = Self::new(SamplerFilter::Linear, SamplerAddress::ClampToEdge);

    pub const fn filter(&self) -> SamplerFilter {
        self.filter
    }
    pub const fn address(&self) -> SamplerAddress {
        self.address
    }

    pub const fn set_filter(&mut self, filter: SamplerFilter) -> &mut Self {
        self.filter = filter;
        self
    }
    pub const fn set_address(&mut self, address: SamplerAddress) -> &mut Self {
        self.address = address;
        self
    }
    pub const fn with_filter(mut self, filter: SamplerFilter) -> Self {
        self.filter = filter;
        self
    }
    pub const fn with_address(mut self, address: SamplerAddress) -> Self {
        self.address = address;
        self
    }
}
impl Has<SamplerFilter> for Sampler {
    fn retrieve(&self) -> SamplerFilter {
        self.filter
    }
}
impl Has<SamplerAddress> for Sampler {
    fn retrieve(&self) -> SamplerAddress {
        self.address
    }
}

/// Questions on what has a [`SamplerFilter`]: the filter itself, a [`Sampler`]...
pub trait SamplerFilterExt: Has<SamplerFilter> {
    fn sampler_filter(&self) -> SamplerFilter {
        self.retrieve()
    }
    /// The closest pixel: sharp.
    fn is_nearest(&self) -> bool {
        self.sampler_filter() == SamplerFilter::Nearest
    }
    /// Blends the closest pixels.
    fn is_linear(&self) -> bool {
        self.sampler_filter() == SamplerFilter::Linear
    }
}
impl<T: Has<SamplerFilter> + ?Sized> SamplerFilterExt for T {}

/// Questions on what has a [`SamplerAddress`]: the address itself, a [`Sampler`]...
pub trait SamplerAddressExt: Has<SamplerAddress> {
    fn sampler_address(&self) -> SamplerAddress {
        self.retrieve()
    }
    fn is_clamp_to_edge(&self) -> bool {
        self.sampler_address() == SamplerAddress::ClampToEdge
    }
    fn is_repeat(&self) -> bool {
        self.sampler_address() == SamplerAddress::Repeat
    }
    fn is_mirror_repeat(&self) -> bool {
        self.sampler_address() == SamplerAddress::MirrorRepeat
    }
    /// The texture is repeated, flipped or not.
    fn is_repeating(&self) -> bool {
        self.is_repeat() || self.is_mirror_repeat()
    }
}
impl<T: Has<SamplerAddress> + ?Sized> SamplerAddressExt for T {}

/// The sampler of the filter and the address of `sampler`: created once, then cached by the current GPU context.
/// Asking again gives a clone of the same sampler.
impl From<Sampler> for GpuSampler {
    fn from(sampler: Sampler) -> Self {
        // A panic while creating a sampler doesn't leave the map in a wrong state: a poisoned lock is still used.
        if let Some(gpu) = Gpu.samplers.read().unwrap_or_else(|e| e.into_inner()).get(&sampler) {
            return gpu.clone_handle();
        }
        // Another thread may have created it since the read: `entry` keeps the first one.
        Gpu.samplers.write().unwrap_or_else(|e| e.into_inner()).entry(sampler).or_insert_with(|| Self::create(sampler)).clone_handle()
    }
}

impl GpuSampler {
    /// The sampler of this description. Created once, then cached by the current GPU context: asking again gives
    /// a clone of the same sampler.
    pub fn new(filter: SamplerFilter, address: SamplerAddress) -> Self {
        Self::from(Sampler::new(filter, address))
    }

    fn create(sampler: Sampler) -> Self {
        let (filter, address): (wgpu::FilterMode, wgpu::AddressMode) = (sampler.filter.into(), sampler.address.into());
        Gpu.device()
            .create_sampler(&wgpu::SamplerDescriptor {
                address_mode_u: address,
                address_mode_v: address,
                address_mode_w: address,
                mag_filter: filter,
                min_filter: filter,
                mipmap_filter: filter,
                ..Default::default()
            })
            .into()
    }
}

#[cfg(all(test, feature = "gpu_backend_noop"))]
mod tests {
    use super::*;
    use crate::buffer::buffer::tests::init_gpu;

    #[test]
    fn what_has_a_filter_or_an_address_can_be_asked() {
        assert!(SamplerFilter::Nearest.is_nearest() && !SamplerFilter::Nearest.is_linear());
        assert!(Sampler::NEAREST.is_nearest() && Sampler::NEAREST.is_clamp_to_edge());
        assert!(SamplerAddress::MirrorRepeat.is_repeating() && !SamplerAddress::MirrorRepeat.is_repeat());
        assert!(!Sampler::LINEAR.is_repeating());
    }
}
