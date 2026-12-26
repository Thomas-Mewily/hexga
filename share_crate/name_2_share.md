// Crates published by `cargo run -p share_crate`, one per line, in this order.
// Sorted by order of dependency: each name can only depend on the names above it.
// Lines starting with `//` or `#`, and empty lines, are ignored.
// Already published versions are skipped, and on a crates.io rate limit (429) it waits then retries.
//
// Same crates as:
// cargo publish --workspace  --exclude engine_test  --exclude hexga_event_loop_test  --exclude math_test  --exclude math_tmp  --exclude some_test  --exclude io_test  --exclude hexga_website_generator  --exclude hexga_animation2

hexga_action
hexga_ansi_color
hexga_bit_derive
hexga_core_utils
hexga_encoding_derive
hexga_engine_macro
hexga_event
hexga_graphics_macro
hexga_io_macro
hexga_map_on
hexga_math_derive
hexga_typedef

hexga_array
hexga_bit
hexga_guard

hexga_singleton
hexga_log
hexga_core

hexga_arena
hexga_array_vec
hexga_async
hexga_number
hexga_random

hexga_bit_set
hexga_generational
hexga_time

hexga_bit_flags
hexga_io
hexga_math
hexga_profiler

hexga_encoding
hexga_packing

hexga_calendar
hexga_compress
hexga_native
hexga_utils

hexga_asset
hexga_easing
hexga_spatial

hexga_animation_core
hexga_image

hexga_animation
hexga_event_loop
hexga_locale

hexga
hexga_draw
hexga_ui
hexga_wgpu
hexga_graphics
hexga_engine_core
hexga_engine
