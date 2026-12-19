//! Tracks allocations and shows how many there are and their size.
use hexga_core::allocation::{AllocDebug, AllocTrackBytes, AllocationTracker, Memory};

#[global_allocator]
static ALLOCATOR: AllocDebug = AllocTrackBytes::new(std::alloc::System);

fn main() {
    // Not optimized out, in release.
    let values = std::hint::black_box(vec![1_u8; 128]);
    println!(
        "{} allocations, {} bytes cumulative, {} allocations and {} bytes active ({} bytes in `values`)",
        Memory.cumulative_allocations(),
        Memory.cumulative_bytes(),
        Memory.active_allocations(),
        Memory.active_bytes(),
        values.len()
    );
}
