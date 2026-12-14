//! Takes a screenshot of the app, then exits: to show what an example looks like (see `hexga_website_generator`).
//!
//! Enabled by environment variables:
//! - `HEXGA_SCREENSHOT`: the path of the png to write.
//! - `HEXGA_SCREENSHOT_DELAY`: how long to wait after the first frame, in seconds. Default: [`DEFAULT_DELAY_SECS`],
//!   to let the app settle (animations, textures loaded...).
//! - `HEXGA_SCREENSHOT_SIZE`: the size of the window (and of the screenshot) in pixels, like `960x540`.
//!   Default: the size chosen by the app.
use super::*;
use std::path::PathBuf;

/// The delay when `HEXGA_SCREENSHOT_DELAY` is not set.
const DEFAULT_DELAY_SECS: float = 1.;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Screenshot {
    path: PathBuf,
    /// Between the first frame and the one captured.
    delay: Time,
    /// When the first frame was drawn.
    first_frame: Option<Time>,
    /// The size of the window, in pixels.
    window_size: Option<Vec2i>,
}

impl Screenshot {
    /// `None` if `HEXGA_SCREENSHOT` is not set.
    pub(crate) fn from_env() -> Option<Self> {
        let path = std::env::var_os("HEXGA_SCREENSHOT").filter(|path| !path.is_empty())?;
        let delay = std::env::var("HEXGA_SCREENSHOT_DELAY").ok().and_then(|delay| delay.trim().parse().ok()).unwrap_or(DEFAULT_DELAY_SECS);
        let window_size = std::env::var("HEXGA_SCREENSHOT_SIZE").ok().and_then(|size| {
            let (x, y) = size.trim().split_once(['x', 'X'])?;
            let size = vec2i(x.trim().parse().ok()?, y.trim().parse().ok()?);
            (size.x > 0 && size.y > 0).then_some(size)
        });
        Some(Self {
            path: path.into(),
            delay: Time::from_secs(delay),
            first_frame: None,
            window_size,
        })
    }

    /// The size of the window asked for the screenshot, in pixels. `None` to keep the one of the app.
    pub(crate) fn window_size(&self) -> Option<Vec2i> {
        self.window_size
    }

    /// Called before each frame drawn: `true` for the one to capture.
    pub(crate) fn next_frame_is_captured(&mut self) -> bool {
        let now = Time::since_launch();
        let first_frame = *self.first_frame.get_or_insert(now);
        now - first_frame >= self.delay
    }

    /// Writes the captured frame.
    pub(crate) fn save(&self, frame: EncodeResult<Image>) {
        let saved = frame.and_then(|frame| frame.save_to_fs(&self.path).map_err(|error| EncodeError::custom(format!("{error:?}"))));
        match saved {
            Ok(_) => info!("screenshot saved to {}", self.path.display()),
            Err(error) => error!("can't take the screenshot {}: {error:?}", self.path.display()),
        }
    }
}
