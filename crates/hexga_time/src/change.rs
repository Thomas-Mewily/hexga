use super::*;

/// A value that knows when it was changed for the last time.
pub trait TimeLastChange {
    /// When the value was initialized or mutated for the last time (see [`TimeNow::since_launch`]).
    fn last_change(&self) -> Time;

    /// The duration since the value was initialized or mutated for the last time.
    fn elapsed_since_change(&self) -> Duration {
        self.last_change().elapsed_since_launch()
    }
}
