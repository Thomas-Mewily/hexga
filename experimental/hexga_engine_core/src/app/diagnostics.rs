//! The data of the diagnostics of an app. They are measured by `hexga_engine`.
use hexga::allocation::AllocationStats;
use hexga::math::prelude::*;
use hexga::time::Time;
use hexga_graphics::gpu::GpuTransferStats;
use hexga_graphics::render::DrawStats;
use std::fmt;

/// Where the time of the frames goes, and what they allocate, over the last second: see `AppLoop.frame_stats()` in
/// `hexga_engine`.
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
    /// The time between two frames while the app keeps asking for them, waits included: the [`Self::budget`] when no frame
    /// is missed. `0` if the app only draws from time to time.
    pub interval: Duration,
    /// The time a frame can take to follow the refresh rate of the screen.
    pub budget: Duration,
    /// What the memory allocated during the second (see [`AllocationStats::since`]): only with a global allocator that
    /// tracks the allocations, like `AllocDebug` (else everything is `0`). Divided by [`Self::fps`]: per frame.
    pub memory: AllocationStats,
    /// What the gpu allocated during the second (see `GpuMemory` and [`AllocationStats::since`]).
    pub gpu: AllocationStats,
    /// What was sent to the gpu and read back from it during the second (see [`GpuTransferStats::since`]).
    pub gpu_transfers: GpuTransferStats,
    /// What the frames of the second drew: the most of each count, the busiest frame (see [`DrawStats::max`]).
    pub draw_stats: DrawStats,
}

impl FrameStats {
    /// If frames are missed: the frames come later than the [`Self::budget`].
    pub fn is_missing_frames(&self) -> bool {
        // A single late frame in a second is not a lasting drop.
        self.interval.secs() > self.budget.secs() * 1.05
    }

    /// The time really taken by a frame: [`Self::total`], or the whole [`Self::interval`] when frames are missed.
    ///
    /// The time of the gpu, of the system and of the browser can't be measured, so it is not in [`Self::total`]:
    /// it is only known once it makes the frames late.
    pub fn used(&self) -> Duration {
        if self.is_missing_frames() && self.interval > self.total { self.interval } else { self.total }
    }

    /// What is left of the [`Self::budget`]: negative if the frames take too long.
    pub fn remaining_budget(&self) -> Time {
        self.budget - self.used()
    }

    /// [`Self::used`] over [`Self::budget`]: more than `1` as soon as frames are missed (`2` at half the refresh rate).
    /// `0` without budget.
    pub fn used_coef(&self) -> Coef<float> {
        let budget = self.budget.secs();
        Coef::new(if budget > 0.0 { self.used().secs() / budget } else { 0.0 })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn used_is_full_once_frames_are_missed() {
        let ms = |ms: float| Duration::from_secs(ms / 1000.0);
        let stats = |total, interval| FrameStats { total: ms(total), interval: ms(interval), budget: ms(10.0), ..Default::default() };
        let used = |total, interval| (stats(total, interval).used_coef().value * 100.0).round() as i32;
        // On time: only the work counts.
        assert_eq!(used(7.0, 10.1), 70);
        // Half of the frames are missed, whatever took the time.
        assert_eq!(used(7.0, 20.0), 200);
        assert_eq!(used(25.0, 20.0), 250);
        // Draws from time to time.
        assert_eq!(used(1.0, 0.0), 10);
    }
}
