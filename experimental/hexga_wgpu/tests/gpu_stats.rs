//! What the gpu counts: its allocations ([`GpuMemory`]) and what is sent to it and read back from it
//! ([`Gpu::transfer_stats`]).
//!
//! In its own test binary, with a single test: the counts are global, another test would change them meanwhile.
#![cfg(feature = "gpu_backend_noop")]
use hexga::allocation::AllocationStats;
use hexga::prelude::*;
use hexga_wgpu::experimental::{GpuTexture, init_noop_gpu};
use hexga_wgpu::prelude::*;
use hexga_wgpu::{GpuMemory, GpuTransferStats};

#[test]
fn the_gpu_counts_its_allocations_and_transfers() {
    init_noop_gpu();
    assert_eq!(Gpu.allocation_stats(), AllocationStats::default());
    assert_eq!(Gpu.transfer_stats(), GpuTransferStats::default());

    // Allocated with its elements, which are sent.
    let mut vec = GVec::new(&[1u32, 2, 3, 4], GBufferUsageFlags::Copy);
    assert_eq!((Gpu.active_allocations(), Gpu.active_bytes()), (1, 16));
    // Updated in place: nothing is allocated.
    vec.update_part(0, &[5, 6, 7, 8]);
    assert_eq!(Gpu.cumulative_allocations(), 1);
    // Grows: a reallocation, like a `Vec`.
    vec.push(&[9u32, 10, 11, 12][..]);
    assert_eq!((Gpu.cumulative_allocations(), Gpu.cumulative_reallocations(), Gpu.active_bytes()), (1, 1, 32));
    // Shared: the one that changes gets its own allocation, the other one keeps the old one.
    let clone = vec.clone();
    vec.update_part(0, &[1, 1, 1, 1]);
    assert_eq!(Gpu.active_allocations(), 2);
    drop(clone);
    assert_eq!(
        GpuMemory::Buffers.allocation_stats(),
        AllocationStats {
            cumulative_allocations: 2,
            cumulative_reallocations: 1,
            // 16, grown by 16, then 32 for the copy.
            cumulative_bytes: 64,
            active_allocations: 1,
            active_bytes: 32,
            peak_active_allocations: 2,
            peak_active_bytes: 64,
        }
    );

    // 4 x 2 pixels of 4 bytes, shared by its clones.
    let texture = GpuTexture::new(vec2i(4, 2), TextureFormat::RgbaU8Srgb);
    let clone = texture.clone();
    assert_eq!(texture.gpu_bytes(), 32);
    assert_eq!((GpuMemory::Textures.active_allocations(), GpuMemory::Textures.active_bytes()), (1, 32));
    assert!(texture.write_pixels(rect2i(0, 0, 2, 2), &[RgbaU8::new(1, 2, 3, 4); 4]));
    // A row read back is padded to 256 bytes.
    assert_eq!(Image::try_from(&texture).unwrap().size(), vec2i(4, 2));
    // Its color and its depth: 2 x 2 pixels of 4 bytes each.
    let target = RenderTarget::new(vec2i(2, 2));
    assert_eq!((GpuMemory::Textures.active_allocations(), GpuMemory::Textures.active_bytes()), (3, 64));
    drop((texture, target));
    assert_eq!((GpuMemory::Textures.active_allocations(), GpuMemory::Textures.active_bytes()), (1, 32));
    drop(clone);
    assert_eq!(GpuMemory::Textures.active_bytes(), 0);

    // Everything: the buffers and the textures.
    assert_eq!((Gpu.cumulative_allocations(), Gpu.cumulative_bytes(), Gpu.active_bytes(), Gpu.peak_active_allocations()), (5, 128, 32, 4));
    assert_eq!(
        Gpu.transfer_stats(),
        GpuTransferStats { cumulative_uploads: 5, cumulative_uploaded_bytes: 80, cumulative_downloads: 1, cumulative_downloaded_bytes: 512 }
    );
    let before = Gpu.transfer_stats();
    vec.update_part(4, &[2, 2]);
    assert_eq!(Gpu.transfer_stats().since(before), GpuTransferStats { cumulative_uploads: 1, cumulative_uploaded_bytes: 8, ..Default::default() });
}
