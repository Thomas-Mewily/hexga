//! What the gpu allocates ([`GpuMemory`], an [`AllocationTracker`] like [`Memory`](hexga::allocation::Memory)), and
//! what is sent to it and read back from it ([`GpuTransferStats`]).
use super::*;
use hexga::allocation::{AllocationCounter, AllocationStats, AllocationTracker};
use std::sync::atomic::{AtomicUsize, Ordering};

static ALL: AllocationCounter = AllocationCounter::new();
static BUFFERS: AllocationCounter = AllocationCounter::new();
static TEXTURES: AllocationCounter = AllocationCounter::new();

/// The allocations of the gpu, as an [`AllocationTracker`]: the buffers ([`GBuffer`], [`GVec`]...) and the textures
/// ([`GpuTexture`], the colors and depths of a [`RenderTarget`]...) of this crate, from their creation to the drop of their
/// last clone. Not what is made with the device of wgpu directly, nor the textures of the window (the surface).
///
/// The bytes of a texture are estimated from its size, format, mip levels and samples (see [`GpuTexture::gpu_bytes`]): the
/// gpu can pad it. A [`GVec`] that grows makes a reallocation, like a [`Vec`].
///
/// ```ignore
/// println!("{} bytes on the gpu, {} in textures", Gpu.active_bytes(), GpuMemory::Textures.active_bytes());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GpuMemory {
    /// The buffers and the textures. Also the [`AllocationTracker`] of [`Gpu`].
    #[default]
    All,
    Buffers,
    Textures,
}

impl GpuMemory {
    fn counter(self) -> &'static AllocationCounter {
        match self {
            Self::All => &ALL,
            Self::Buffers => &BUFFERS,
            Self::Textures => &TEXTURES,
        }
    }
}

impl AllocationTracker for GpuMemory {
    fn allocation_stats(&self) -> AllocationStats {
        self.counter().allocation_stats()
    }
}

/// [`GpuMemory::All`]: works before the gpu is initialized (everything is `0`).
impl AllocationTracker for Gpu {
    fn allocation_stats(&self) -> AllocationStats {
        GpuMemory::All.allocation_stats()
    }
}

/// An allocation of the gpu ([`GpuMemory::Buffers`] or [`GpuMemory::Textures`]), counted until it is dropped.
#[derive(Debug)]
pub(crate) struct GpuAllocation {
    kind: GpuMemory,
    bytes: usize,
}

impl GpuAllocation {
    pub(crate) fn new(kind: GpuMemory, bytes: u64) -> Self {
        let bytes = usize::try_from(bytes).unwrap_or(usize::MAX);
        kind.counter().alloc(bytes);
        ALL.alloc(bytes);
        Self { kind, bytes }
    }

    pub(crate) fn bytes(&self) -> usize {
        self.bytes
    }

    /// The allocation now has `bytes`.
    pub(crate) fn realloc(&mut self, bytes: u64) {
        let bytes = usize::try_from(bytes).unwrap_or(usize::MAX);
        self.kind.counter().realloc(self.bytes, bytes);
        ALL.realloc(self.bytes, bytes);
        self.bytes = bytes;
    }
}

impl Drop for GpuAllocation {
    fn drop(&mut self) {
        self.kind.counter().dealloc(self.bytes);
        ALL.dealloc(self.bytes);
    }
}

static UPLOADS: AtomicUsize = AtomicUsize::new(0);
static UPLOADED_BYTES: AtomicUsize = AtomicUsize::new(0);
static DOWNLOADS: AtomicUsize = AtomicUsize::new(0);
static DOWNLOADED_BYTES: AtomicUsize = AtomicUsize::new(0);

/// Some bytes are sent to the gpu.
pub(crate) fn count_upload(bytes: usize) {
    UPLOADS.fetch_add(1, Ordering::Relaxed);
    UPLOADED_BYTES.fetch_add(bytes, Ordering::Relaxed);
}

/// Some bytes are read back from the gpu.
pub(crate) fn count_download(bytes: usize) {
    DOWNLOADS.fetch_add(1, Ordering::Relaxed);
    DOWNLOADED_BYTES.fetch_add(bytes, Ordering::Relaxed);
}

/// What was sent to the gpu and read back from it, since the program started: see [`Gpu::transfer_stats`].
///
/// Two of them give what was sent in between, ex: during the last second (see [`GpuTransferStats::since`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GpuTransferStats {
    /// The writes to the gpu: a buffer created with its elements ([`GBuffer`], [`GVec`]...), an update of a [`GVec`], a
    /// write in a texture ([`GpuTexture::write_texels`], a texture made from an image...). Only grows.
    pub cumulative_uploads: usize,
    /// The bytes of [`Self::cumulative_uploads`]. Only grows.
    pub cumulative_uploaded_bytes: usize,
    /// The reads back from the gpu: the pixels of a texture ([`Image::try_from`] a [`GpuTexture`]). Only grows.
    pub cumulative_downloads: usize,
    /// The bytes of [`Self::cumulative_downloads`], with the padding of the rows. Only grows.
    pub cumulative_downloaded_bytes: usize,
}

impl GpuTransferStats {
    /// What was transferred between `earlier` and `self`: like [`AllocationStats::since`]. `0` when `earlier` comes after.
    pub fn since(self, earlier: Self) -> Self {
        Self {
            cumulative_uploads: self.cumulative_uploads.saturating_sub(earlier.cumulative_uploads),
            cumulative_uploaded_bytes: self.cumulative_uploaded_bytes.saturating_sub(earlier.cumulative_uploaded_bytes),
            cumulative_downloads: self.cumulative_downloads.saturating_sub(earlier.cumulative_downloads),
            cumulative_downloaded_bytes: self.cumulative_downloaded_bytes.saturating_sub(earlier.cumulative_downloaded_bytes),
        }
    }
}

/// Like `12 uploads (4096 bytes) | 1 download (1024 bytes)`.
impl std::fmt::Display for GpuTransferStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let plural = |count: usize| if count == 1 { "" } else { "s" };
        write!(
            f,
            "{} upload{} ({} bytes) | {} download{} ({} bytes)",
            self.cumulative_uploads,
            plural(self.cumulative_uploads),
            self.cumulative_uploaded_bytes,
            self.cumulative_downloads,
            plural(self.cumulative_downloads),
            self.cumulative_downloaded_bytes
        )
    }
}

impl Gpu {
    /// What was sent to the gpu and read back from it: works before the gpu is initialized (everything is `0`). For its
    /// allocations, see [`GpuMemory`].
    pub fn transfer_stats(&self) -> GpuTransferStats {
        let load = |count: &AtomicUsize| count.load(Ordering::Relaxed);
        GpuTransferStats {
            cumulative_uploads: load(&UPLOADS),
            cumulative_uploaded_bytes: load(&UPLOADED_BYTES),
            cumulative_downloads: load(&DOWNLOADS),
            cumulative_downloaded_bytes: load(&DOWNLOADED_BYTES),
        }
    }
}

/// The bytes of a texture: see [`GpuTexture::gpu_bytes`].
pub(crate) fn texture_bytes(texture: &wgpu::Texture) -> u64 {
    let (size, dimension, format) = (texture.size(), texture.dimension(), texture.format());
    let levels: u64 = (0..texture.mip_level_count()).map(|level| format.theoretical_memory_footprint(size.mip_level_size(level, dimension))).sum();
    levels * texture.sample_count() as u64
}
