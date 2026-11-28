use super::*;

/// A value that knows when it was changed for the last time.
pub trait TimeLastChange {
    /// When the value was initialized or mutated for the last time (see [`TimeNow::since_launch`]).
    fn last_time_change(&self) -> Time;

    /// The duration since the value was initialized or mutated for the last time.
    fn unchanged_duration(&self) -> Duration {
        Time::since_launch() - self.last_time_change()
    }
}
