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

mod clock;
pub use clock::*;

mod system_time;
pub use system_time::*;

mod update;
pub use update::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{Duration, DurationOf, Time, TimeOf};
}

pub mod traits {
    pub use super::{SinceLaunch, SinceUnixEpoch, ToUtcName, AdvanceTick, ThreadTimeSleep, ToTime, ToTimeComposite, TimeLastChange, Update, UpdateDt, Finishable};
}
