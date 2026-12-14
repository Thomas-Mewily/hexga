//! What the website shows. Edit this file to change it.
use std::time::Duration;

/// The crates shown on the website, in this order. Comment a line to hide a crate.
///
/// They are grouped by the folder they are in (`crates`, `experimental`...), in the order of their first crate.
pub const CRATES: &[&str] = &[
    // crates/
    "hexga",
    "hexga_ansi_color",
    "hexga_array",
    "hexga_array_vec",
    "hexga_async",
    "hexga_bit",
    "hexga_bit_derive",
    "hexga_bit_flags",
    "hexga_bit_set",
    "hexga_compress",
    "hexga_core",
    "hexga_core_utils",
    "hexga_easing",
    "hexga_event",
    "hexga_generational",
    "hexga_guard",
    "hexga_log",
    "hexga_map_on",
    "hexga_math",
    "hexga_math_derive",
    "hexga_number",
    "hexga_packing",
    "hexga_profiler",
    "hexga_random",
    "hexga_singleton",
    "hexga_spatial",
    "hexga_time",
    "hexga_typedef",
    "hexga_utils",
    // experimental/
    "hexga_engine",
    "hexga_engine_core",
    "hexga_engine_macro",
    "hexga_event_loop",
    "hexga_graphics",
    "hexga_wgpu",
    "hexga_image",
    "hexga_animation",
    "hexga_animation_core",
    "hexga_arena",
    "hexga_asset",
    "hexga_io",
    "hexga_calendar",
    "hexga_encoding",
    "hexga_encoding_derive",
];

/// Where the website is written, from the root of the workspace.
///
/// `docs` can be served by GitHub Pages directly: Settings > Pages > Deploy from a branch > `/docs`.
pub const OUTPUT_DIR: &str = "docs";

/// The branch of the repository that the links to the source code point to.
pub const BRANCH: &str = "main";

/// The title of the website.
pub const SITE_TITLE: &str = "Hexga";

/// An example still running after this long is stopped: its output so far is shown.
pub const EXAMPLE_TIMEOUT: Duration = Duration::from_secs(20);

/// A visual example is captured this long after its first frame (see `HEXGA_SCREENSHOT_DELAY` in `hexga_engine`).
pub const SCREENSHOT_DELAY_SECS: f64 = 1.0;

/// The size of the window of a visual example while it is captured, in pixels: the size of its screenshot (the cover).
pub const SCREENSHOT_SIZE: (u32, u32) = (960, 540);

/// The console output of an example is cut after this many lines.
pub const MAX_OUTPUT_LINES: usize = 400;
