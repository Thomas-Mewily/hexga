#![doc = include_str!("../README.md")]
use hexga_bit_flags::bit_index;
use hexga_core::{collections::*, utils::singleton_zst};
use hexga_encoding::prelude::*;
use hexga_number::{CastInto, Float};
use hexga_time::{SinceUnixEpoch, TimeOf, civil_from_days};
use std::{
    collections::BTreeMap,
    fmt::{Debug, Display, Formatter, Result as FmtResult},
    ops::{BitAnd, BitOr, Not, Range, RangeInclusive},
    str::FromStr,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer};

mod date;
pub use date::*;

mod period;
pub use period::*;

mod calendar;
pub use calendar::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{Calendar, Date, DateTime, MonthDay, Period, Periods, TimeOfDay, Weekday, WeekdayFlags};
}

pub mod traits {
    pub use super::{ToPeriod, ToUtcDateTime};
}
