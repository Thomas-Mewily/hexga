//! The data of the diagnostics of an app. They are measured by `hexga_engine`.
use hexga::math::prelude::*;
use hexga::time::Time;
use std::fmt;

/// Where the time of the frames goes, over the last second: see `Profiler.frame_stats()` in `hexga_engine`.
///
/// Displayed like `60 FPS (draw 1.20 ms) | 60 UPS (update 0.30 ms) | event 0.10 ms | engine 0.50 ms | used 13%`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameStats {
    /// Frames drawn per second.
    pub fps: usize,
    /// Updates per second.
    pub ups: usize,
    /// The average time of the app to draw, per call.
    pub draw: Duration,
    /// The average time of the app to update, per call.
    pub update: Duration,
    /// The time of the app to handle the other events (input, window, resume, pause...), per frame.
    pub event: Duration,
    /// The time of the engine itself (input, surface, sending the draw calls to the gpu...), per frame.
    /// Without the wait for the screen.
    pub engine: Duration,
    /// The time of the work of a frame: draw, updates, events and engine. Without the waits.
    pub total: Duration,
    /// The time a frame can take to follow the refresh rate of the screen.
    pub budget: Duration,
}

impl FrameStats {
    /// What is left of the [`Self::budget`]: negative if the frames take too long.
    pub fn remaining_budget(&self) -> Time {
        self.budget - self.total
    }

    /// [`Self::total`] over [`Self::budget`]: more than `1` if the frames take too long. `0` without budget.
    pub fn used_coef(&self) -> Coef<float> {
        let budget = self.budget.secs();
        Coef::new(if budget > 0.0 { self.total.secs() / budget } else { 0.0 })
    }
}

impl fmt::Display for FrameStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ms = |time: Time| time.secs() * 1000.0;
        write!(
            f,
            "{} FPS (draw {:.2} ms) | {} UPS (update {:.2} ms) | event {:.2} ms | engine {:.2} ms | used {:.0}%",
            self.fps,
            ms(self.draw),
            self.ups,
            ms(self.update),
            ms(self.event),
            ms(self.engine),
            self.used_coef().value * 100.0
        )
    }
}
