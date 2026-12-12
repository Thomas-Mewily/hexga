//! The clock of the system: the dates of the launch and of now ([`SinceUnixEpoch`], [`DateTime`]).
use super::*;
use std::sync::OnceLock;

#[cfg(not(target_arch = "wasm32"))]
use std::time::{Instant, SystemTime, UNIX_EPOCH};
#[cfg(target_arch = "wasm32")]
use web_time::{Instant, SystemTime, UNIX_EPOCH};

/// The launch: the first time a time was measured ([`SinceLaunch`] or [`SinceUnixEpoch`]), on the monotonic clock and on
/// the clock of the system, read together.
pub(crate) fn launch() -> &'static (Instant, SystemTime) {
    static LAUNCH: OnceLock<(Instant, SystemTime)> = OnceLock::new();
    LAUNCH.get_or_init(|| (Instant::now(), SystemTime::now()))
}

/// Seconds since the Unix epoch (negative before it).
fn unix_secs(time: SystemTime) -> f64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(after) => after.as_secs_f64(),
        Err(before) => -before.duration().as_secs_f64(),
    }
}

/// A time since the Unix epoch (1970-01-01 00:00:00 UTC), read on the clock of the system: for dates (ex: to name a file).
///
/// Not to measure a duration: the clock of the system can jump (ex: synchronized). See [`SinceLaunch`] for that.
/// Use an `f64` time ([`TimeOf<f64>`]): in `f32`, a date today is only precise to about 2 minutes.
pub trait SinceUnixEpoch: Sized {
    /// When the app was launched: the first time a time was measured (see [`SinceLaunch`]).
    fn launch_since_unix_epoch() -> Self;
    /// Now.
    fn now_since_unix_epoch() -> Self;
}

impl<F> SinceUnixEpoch for TimeOf<F>
where
    F: Float + CastFrom<f64>,
{
    fn launch_since_unix_epoch() -> Self {
        TimeOf::from_secs(F::cast_from(unix_secs(launch().1)))
    }
    fn now_since_unix_epoch() -> Self {
        TimeOf::from_secs(F::cast_from(unix_secs(SystemTime::now())))
    }
}

/// A date and a time of the day in UTC, to the second.
///
/// In UTC: the local time would need the time zones of the system. Displayed like `2026-12-12 14:03:22 UTC`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime {
    pub year: i32,
    /// `1` to `12`.
    pub month: u8,
    /// `1` to `31`.
    pub day: u8,
    /// `0` to `23`.
    pub hour: u8,
    /// `0` to `59`.
    pub minute: u8,
    /// `0` to `59`.
    pub second: u8,
}

impl DateTime {
    /// The date of a time since the Unix epoch (see [`SinceUnixEpoch`]). The fraction of second is dropped.
    pub fn from_since_unix_epoch(time: TimeOf<f64>) -> Self {
        let secs = time.secs().floor() as i64;
        let (days, second_of_day) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
        // The civil date of a day number, by Howard Hinnant (`civil_from_days`): years of 400 years from March 1st.
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let day_of_era = z.rem_euclid(146_097);
        let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_from_march = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
        let month = if month_from_march < 10 { month_from_march + 3 } else { month_from_march - 9 };
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        Self {
            year: year as i32,
            month: month as u8,
            day: day as u8,
            hour: (second_of_day / 3_600) as u8,
            minute: (second_of_day / 60 % 60) as u8,
            second: (second_of_day % 60) as u8,
        }
    }

    /// When the app was launched (see [`SinceUnixEpoch::launch_since_unix_epoch`]).
    pub fn launch() -> Self {
        Self::from_since_unix_epoch(TimeOf::launch_since_unix_epoch())
    }

    /// Now (see [`SinceUnixEpoch::now_since_unix_epoch`]).
    pub fn now() -> Self {
        Self::from_since_unix_epoch(TimeOf::now_since_unix_epoch())
    }

    /// Like `2026-12-12_14-03-22`: valid in a file name on every platform (no `:`), and sorted like the dates.
    pub fn to_path_name(&self) -> String {
        format!("{:04}-{:02}-{:02}_{:02}-{:02}-{:02}", self.year, self.month, self.day, self.hour, self.minute, self.second)
    }
}

impl Display for DateTime {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC", self.year, self.month, self.day, self.hour, self.minute, self.second)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(secs: f64) -> DateTime {
        DateTime::from_since_unix_epoch(TimeOf::from_secs(secs))
    }

    #[test]
    fn dates_of_known_times() {
        assert_eq!(date(0.0).to_string(), "1970-01-01 00:00:00 UTC");
        assert_eq!(date(951_782_400.0).to_string(), "2000-02-29 00:00:00 UTC");
        assert_eq!(date(1_700_000_000.9).to_string(), "2023-11-14 22:13:20 UTC");
        assert_eq!(date(1_700_000_000.0).to_path_name(), "2023-11-14_22-13-20");
        assert_eq!(date(-1.0).to_string(), "1969-12-31 23:59:59 UTC");
        assert_eq!(date(4_107_542_399.0).to_string(), "2100-02-28 23:59:59 UTC");
    }

    #[test]
    fn the_launch_is_before_now() {
        let launch = TimeOf::<f64>::launch_since_unix_epoch();
        assert!(launch <= TimeOf::<f64>::now_since_unix_epoch());
        // The same launch as `SinceLaunch`.
        let elapsed = TimeOf::<f64>::since_launch();
        let now = TimeOf::<f64>::now_since_unix_epoch();
        assert!(((now - launch) - elapsed).secs().abs() < 1.0);
        assert!(DateTime::launch() <= DateTime::now());
    }
}
