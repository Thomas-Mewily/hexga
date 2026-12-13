//! The clock of the system: the time since the launch and since the Unix epoch.
//! The dates are in `hexga_calendar`.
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

/// The year, the month (`1` to `12`) and the day (`1` to `31`) of a number of days since the 1970-01-01, by Howard
/// Hinnant (`civil_from_days`): years of 400 years from March 1st.
pub const fn civil_from_days(days: i64) -> (i32, u8, u8) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 { month_from_march + 3 } else { month_from_march - 9 };
    let year = year_of_era + era * 400 + (month <= 2) as i64;
    (year as i32, month as u8, day as u8)
}

/// The UTC date of a time since the Unix epoch (see [`SinceUnixEpoch`]), to name a file.
///
/// ```
/// use hexga_time::prelude::*;
///
/// let time = TimeOf::<f64>::from_secs(1_700_000_000.25);
/// assert_eq!(time.to_utc_path_name(), "2023-11-14_22-13-20");
/// ```
pub trait ToUtcName {
    /// Like `2026-12-12_14-03-22`, to the second: valid in a file name on every platform (no `:`), and sorted like the
    /// dates.
    fn to_utc_path_name(&self) -> String;
}

impl<F> ToUtcName for TimeOf<F>
where
    F: Float + CastInto<f64>,
{
    fn to_utc_path_name(&self) -> String {
        let secs: f64 = self.secs().cast_into();
        let secs = secs.floor() as i64;
        let (year, month, day) = civil_from_days(secs.div_euclid(86_400));
        let second_of_day = secs.rem_euclid(86_400);
        let (hour, minute, second) = (second_of_day / 3_600, second_of_day / 60 % 60, second_of_day % 60);
        format!("{year:04}-{month:02}-{day:02}_{hour:02}-{minute:02}-{second:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_names_of_known_times() {
        let name = |secs: f64| TimeOf::<f64>::from_secs(secs).to_utc_path_name();
        assert_eq!(name(0.0), "1970-01-01_00-00-00");
        assert_eq!(name(951_782_400.0), "2000-02-29_00-00-00");
        assert_eq!(name(-1.0), "1969-12-31_23-59-59");
        assert_eq!(name(4_107_542_399.0), "2100-02-28_23-59-59");
    }

    #[test]
    fn the_launch_is_before_now() {
        let launch = TimeOf::<f64>::launch_since_unix_epoch();
        assert!(launch <= TimeOf::<f64>::now_since_unix_epoch());
        // The same launch as `SinceLaunch`.
        let elapsed = TimeOf::<f64>::since_launch();
        let now = TimeOf::<f64>::now_since_unix_epoch();
        assert!(((now - launch) - elapsed).secs().abs() < 1.0);
    }
}
