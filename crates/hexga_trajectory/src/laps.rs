//! How many times a trajectory is gone along: [`Laps`].
use super::*;

/// How many times a trajectory is gone along. After the end of a lap, the next one starts from its start: in a closed
/// trajectory it goes on, else it jumps back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum Laps {
    /// That many times, then it stays at its end. `Times(1)`: once.
    Times(u32),
    /// Again and again: its length is infinite. A coef goes along one lap.
    Forever,
}

impl Laps {
    pub const ONCE: Self = Self::Times(1);
    pub const FOREVER: Self = Self::Forever;

    /// `None`: forever.
    pub const fn count(self) -> Option<u32> {
        match self {
            Self::Times(count) => Some(count),
            Self::Forever => None,
        }
    }
    /// More than one lap: forever, or several times.
    pub const fn is_repeated(self) -> bool {
        !matches!(self, Self::Times(0 | 1))
    }
}

impl Default for Laps {
    fn default() -> Self {
        Self::ONCE
    }
}
