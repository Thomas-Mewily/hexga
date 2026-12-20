use crate::experimental::GPU;

use super::*;

singleton_zst!(
    /// The GPU, once initialized: dereferences to its [`GpuContext`].
    pub struct Gpu;
);

impl SingletonIsInit for Gpu {
    fn is_init() -> bool {
        GPU.try_get().is_ok()
    }
}

// Maybe to much
impl Deref for Gpu {
    type Target = GpuContext;
    #[track_caller]
    #[inline]
    fn deref(&self) -> &Self::Target {
        GPU.get()
    }
}
