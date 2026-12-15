//! What the website shows. Edit this file to change it.
use std::time::Duration;

/// The crates shown on the website: the ones of the workspace named `hexga` or `hexga_...`.
///
/// The crates with `publish = false` are not shown (like this one). They are grouped by the folder they are in
/// (`crates`, `experimental`...).
pub const CRATE_PREFIX: &str = "hexga";

/// The folders of the workspace whose crates are not shown.
pub const IGNORED_FOLDERS: &[&str] = &["tmp"];

/// Where the website is written, from the root of the workspace.
///
/// `docs` can be served by GitHub Pages directly: Settings > Pages > Deploy from a branch > `/docs`.
pub const OUTPUT_DIR: &str = "docs";

/// The branch of the repository that the links to the source code point to.
pub const BRANCH: &str = "main";

/// Where the website is served, with a trailing `/`: the link previews need absolute urls. `None`: its GitHub Pages
/// url, from the `repository` of the workspace (`https://github.com/owner/repo` → `https://owner.github.io/repo/`).
pub const SITE_URL: Option<&str> = None;

/// `--publish` replaces this branch of [`PUBLISH_REMOTE`] with the website, as a single commit without history.
///
/// GitHub Pages serves it with Settings > Pages > Deploy from a branch > this branch, `/ (root)`.
pub const PUBLISH_BRANCH: &str = "gh-pages";

/// The git remote that `--publish` pushes to.
pub const PUBLISH_REMOTE: &str = "origin";

/// The title of the website.
pub const SITE_TITLE: &str = "Hexga";
/// Next to the title, in the header and on the home page (empty: none).
pub const SITE_STATUS: &str = "WIP BETA";

/// An example still running after this long is stopped: its output so far is shown.
pub const EXAMPLE_TIMEOUT: Duration = Duration::from_secs(20);

/// A visual example is captured this long after its first frame (see `HEXGA_SCREENSHOT_DELAY` in `hexga_engine`).
pub const SCREENSHOT_DELAY_SECS: f64 = 1.0;

/// The size of the window of a visual example while it is captured, in pixels: the size of its screenshot (the cover).
pub const SCREENSHOT_SIZE: (u32, u32) = (960, 540);

/// The console output of an example is cut after this many lines.
pub const MAX_OUTPUT_LINES: usize = 400;

/// How many examples run at the same time (and how many `wasm-bindgen`): `0` for one per core. Lower it if the
/// visual examples time out or their screenshots are wrong (too many windows at the same time).
pub const PARALLEL_EXAMPLES: usize = 0;
