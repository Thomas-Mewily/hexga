use super::*;

/// Number of update or draw steps since the start.
pub type Tick = u64;

/// Time of the app, passed by value.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct AppTime {
    /// Time elapsed since the previous frame.
    pub dt: Duration,
    /// Time of the last update, since launch.
    pub time_update: Time,
    /// Time of the last draw, since launch.
    pub time_draw: Time,
    /// Number of updates so far.
    pub tick_update: Tick,
    /// Number of draws so far.
    pub tick_draw: Tick,
}
