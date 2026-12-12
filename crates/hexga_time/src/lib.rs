#![doc = include_str!("../README.md")]

use hexga_number::*;
use hexga_typedef::float;
use std::fmt::{Debug, Display, Formatter, Result as FmtResult};
use std::ops::*;

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer};

mod time;
pub use time::*;

mod change;
pub use change::*;

mod date;
pub use date::{DateTime, SinceUnixEpoch};

mod update;
pub use update::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{DateTime, Duration, DurationOf, Time, TimeOf};
}

pub mod traits {
    pub use super::{SinceLaunch, SinceUnixEpoch, AdvanceTick, ThreadTimeSleep, ToTime, ToTimeComposite, TimeLastChange, Updatable};
}
