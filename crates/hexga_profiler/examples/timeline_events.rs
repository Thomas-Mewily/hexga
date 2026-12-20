//! Shows zones, frame separators, logs, and allocations on one timeline.
use hexga_core::allocation::{AllocTrackBytes, Memory};
use hexga_profiler::{ProfilerExport, prelude::*};

#[global_allocator]
static ALLOCATOR: AllocTrackBytes = AllocTrackBytes::new(std::alloc::System);

fn main() {
    Profiler.set_max_history(100);
    Memory.set_allocation_hook(|action, address, size| {
        Profiler.event("alloc", format!("{action} {address:#x} {size} bytes"));
    });
    Profiler.separator("frame");
    Profiler.scope_fn_with(ZoneName::Borrowed("update"), |_| {
        let _bytes = vec![0_u8; 128];
    });
    Profiler.event("log", "update complete");
    Profiler.scope_fn_with(ZoneName::Borrowed("draw"), |_| {});
    let timeline = std::path::Path::new("_tmp/hexga_profiler_events.html");
    std::fs::create_dir_all("_tmp").expect("create the folder");
    std::fs::write(timeline, Profiler.to_timeline_html()).expect("write timeline");
    println!("timeline: {}", timeline.display());
}
