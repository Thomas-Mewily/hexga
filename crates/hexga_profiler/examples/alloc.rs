//! Tracks allocations and shows their size and stacktrace.
use hexga_core::allocation::{AllocDebug, AllocStacktrace, AllocTrackBytes, Memory};

#[global_allocator]
static ALLOCATOR: AllocDebug = AllocTrackBytes::new(AllocStacktrace::new(std::alloc::System));

fn main() {
    let values = vec![1_u8; 128];
    println!(
        "{} allocations, {} bytes requested, {} bytes live",
        Memory.allocation_count(),
        Memory.allocated_bytes(),
        Memory.live_bytes()
    );
    for allocation in Memory.allocations().into_iter().filter(|allocation| allocation.size == values.len()).take(1) {
        println!("{} bytes at {:#x}\n{}", allocation.size, allocation.address, allocation.stacktrace);
    }
}
