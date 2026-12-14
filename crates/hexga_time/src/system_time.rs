//! [`SystemTime`]: a time of the clock of the system, on every platform (also on the web).
use super::*;
use std::time::Duration as StdDuration;

#[cfg(not(target_arch = "wasm32"))]
type Inner = std::time::SystemTime;
// `std::time::SystemTime::now` panics on the web
#[cfg(target_arch = "wasm32")]
type Inner = web_time::SystemTime;

/// A time of the clock of the system (ex: when a file was modified), like [`std::time::SystemTime`], that also works on
/// the web (`wasm32`), where the clock of `std` panics.
///
/// Converted from and to [`std::time::SystemTime`] (to use it with `std`, ex: the times of a file of the disk).
///
/// ```
/// use hexga_time::SystemTime;
/// use std::time::Duration;
///
/// let time = SystemTime::UNIX_EPOCH + Duration::from_secs(60);
/// assert_eq!(time.std_duration_since(SystemTime::UNIX_EPOCH), Some(Duration::from_secs(60)));
/// assert!(SystemTime::now() > time);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SystemTime(Inner);

impl SystemTime {
    /// The 1970-01-01 00:00:00 UTC.
    pub const UNIX_EPOCH: Self = Self(Inner::UNIX_EPOCH);

    /// Now, on the clock of the system.
    pub fn now() -> Self {
        Self(Inner::now())
    }

    /// The time since `earlier`. `None` if `earlier` is later (the clock of the system can go back).
    pub fn std_duration_since(&self, earlier: Self) -> Option<StdDuration> {
        self.0.duration_since(earlier.0).ok()
    }

    /// The time since it, until now. `None` if it is in the future.
    pub fn std_elapsed(&self) -> Option<StdDuration> {
        Self::now().std_duration_since(*self)
    }

    pub fn checked_add(&self, duration: StdDuration) -> Option<Self> {
        self.0.checked_add(duration).map(Self)
    }
    pub fn checked_sub(&self, duration: StdDuration) -> Option<Self> {
        self.0.checked_sub(duration).map(Self)
    }
}

/// Panics if it overflows (see [`SystemTime::checked_add`]).
impl Add<StdDuration> for SystemTime {
    type Output = Self;
    fn add(self, duration: StdDuration) -> Self {
        Self(self.0 + duration)
    }
}
impl AddAssign<StdDuration> for SystemTime {
    fn add_assign(&mut self, duration: StdDuration) {
        self.0 += duration;
    }
}
/// Panics if it overflows (see [`SystemTime::checked_sub`]).
impl Sub<StdDuration> for SystemTime {
    type Output = Self;
    fn sub(self, duration: StdDuration) -> Self {
        Self(self.0 - duration)
    }
}
impl SubAssign<StdDuration> for SystemTime {
    fn sub_assign(&mut self, duration: StdDuration) {
        self.0 -= duration;
    }
}

/// The same time (on the web, the clocks of `std` and of the browser count from the same epoch).
impl From<std::time::SystemTime> for SystemTime {
    #[cfg(not(target_arch = "wasm32"))]
    fn from(time: std::time::SystemTime) -> Self {
        Self(time)
    }
    #[cfg(target_arch = "wasm32")]
    fn from(time: std::time::SystemTime) -> Self {
        match time.duration_since(std::time::UNIX_EPOCH) {
            Ok(since) => Self::UNIX_EPOCH + since,
            Err(before) => Self::UNIX_EPOCH - before.duration(),
        }
    }
}
/// The same time (see [`From<std::time::SystemTime>`](SystemTime#impl-From<SystemTime>-for-SystemTime)).
impl From<SystemTime> for std::time::SystemTime {
    #[cfg(not(target_arch = "wasm32"))]
    fn from(time: SystemTime) -> Self {
        time.0
    }
    #[cfg(target_arch = "wasm32")]
    fn from(time: SystemTime) -> Self {
        match time.std_duration_since(SystemTime::UNIX_EPOCH) {
            Some(since) => std::time::UNIX_EPOCH + since,
            None => std::time::UNIX_EPOCH - SystemTime::UNIX_EPOCH.std_duration_since(time).unwrap_or_default(),
        }
    }
}

/// Like [`std::time::SystemTime`].
#[cfg(feature = "serde")]
impl Serialize for SystemTime {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for SystemTime {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Inner::deserialize(deserializer).map(Self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_time_as_std() {
        let time = SystemTime::UNIX_EPOCH + StdDuration::from_millis(1_700_000_000_250);
        let std: std::time::SystemTime = time.into();
        assert_eq!(std.duration_since(std::time::UNIX_EPOCH).unwrap(), StdDuration::from_millis(1_700_000_000_250));
        assert_eq!(SystemTime::from(std), time);
        assert_eq!(SystemTime::UNIX_EPOCH.std_duration_since(time), None);
        assert!(time.std_elapsed().is_some());
    }
}
