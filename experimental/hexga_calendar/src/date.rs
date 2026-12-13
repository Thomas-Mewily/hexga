//! Dates and times of the day: [`DateTime`], and its parts [`Date`], [`MonthDay`], [`TimeOfDay`] and [`Weekday`].
//! The clock of the system gives the ones of now, in local time ([`DateTime::local_now`]) or in UTC ([`ToUtcDateTime`]).
//!
//! They are written as text (`2026-12-25 20:30:00`, `2026-12-25`, `12-25`, `20:30`, `friday`), also when serialized.
use super::*;

/// The date of a time since the Unix epoch (see [`SinceUnixEpoch`]), in UTC.
///
/// ```
/// use hexga_calendar::prelude::*;
/// use hexga_time::prelude::*;
///
/// let time = TimeOf::<f64>::from_secs(1_700_000_000.25);
/// assert_eq!(time.to_utc_date_time().to_string(), "2023-11-14 22:13:20.250");
/// ```
pub trait ToUtcDateTime {
    /// To the millisecond: the rest is dropped.
    fn to_utc_date_time(&self) -> DateTime;
}

impl<F> ToUtcDateTime for TimeOf<F>
where
    F: Float + CastInto<f64>,
{
    fn to_utc_date_time(&self) -> DateTime {
        let secs: f64 = self.secs().cast_into();
        DateTime::from_unix_millis((secs * 1_000.0).floor() as i64)
    }
}

/// Why a text is not a date, a time...
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub text: String,
    pub expected: &'static str,
}

impl Display for ParseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "`{}` is not {}", self.text, self.expected)
    }
}
impl std::error::Error for ParseError {}

pub(crate) fn parse_error(text: &str, expected: &'static str) -> ParseError {
    ParseError { text: text.to_owned(), expected }
}

/// The number of days in a month, `0` for an invalid month.
pub const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => 0,
    }
}

/// A day of the week. A set of days is a [`WeekdayFlags`].
#[bit_index(u8)]
#[serde(rename_all = "snake_case")]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl Weekday {
    /// Like `monday`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Monday => "monday",
            Self::Tuesday => "tuesday",
            Self::Wednesday => "wednesday",
            Self::Thursday => "thursday",
            Self::Friday => "friday",
            Self::Saturday => "saturday",
            Self::Sunday => "sunday",
        }
    }
}

impl Display for Weekday {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str(self.name())
    }
}

impl FromStr for Weekday {
    type Err = ParseError;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL.into_iter().find(|day| day.name() == text).ok_or_else(|| parse_error(text, "a day of the week (`monday`...)"))
    }
}

/// A day of the year, the same every year: `12-25`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonthDay {
    /// `1` to `12`.
    pub month: u8,
    /// `1` to `31`.
    pub day: u8,
}

impl MonthDay {
    /// `None` if the day is not in the month (the 29th of February is valid).
    pub const fn new(month: u8, day: u8) -> Option<Self> {
        if day >= 1 && day <= days_in_month(2000, month) { Some(Self { month, day }) } else { None }
    }
}

impl Display for MonthDay {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{:02}-{:02}", self.month, self.day)
    }
}

impl FromStr for MonthDay {
    type Err = ParseError;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let error = || parse_error(text, "a day of the year (`12-25`)");
        let (month, day) = text.split_once('-').ok_or_else(error)?;
        let (month, day) = (parse_digits(month, 1, 2).ok_or_else(error)?, parse_digits(day, 1, 2).ok_or_else(error)?);
        Self::new(month as u8, day as u8).ok_or_else(error)
    }
}

/// A day of a year: `2026-12-25`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    /// `1` to `12`.
    pub month: u8,
    /// `1` to `31`.
    pub day: u8,
}

impl Date {
    /// `None` if the day is not in the month.
    pub const fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        if day >= 1 && day <= days_in_month(year, month) { Some(Self { year, month, day }) } else { None }
    }

    pub const fn month_day(self) -> MonthDay {
        MonthDay { month: self.month, day: self.day }
    }

    /// The days since the 1970-01-01 (negative before), by Howard Hinnant (`days_from_civil`).
    pub const fn days_since_unix_epoch(self) -> i64 {
        let year = self.year as i64 - (self.month <= 2) as i64;
        let era = year.div_euclid(400);
        let year_of_era = year - era * 400;
        let month = self.month as i64;
        let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + self.day as i64 - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era - 719_468
    }

    /// The date of a number of days since the 1970-01-01, see [`civil_from_days`].
    const fn from_days_since_unix_epoch(days: i64) -> Self {
        let (year, month, day) = civil_from_days(days);
        Self { year, month, day }
    }

    pub const fn weekday(self) -> Weekday {
        // The 1970-01-01 was a Thursday.
        Weekday::ALL[(self.days_since_unix_epoch() + 3).rem_euclid(7) as usize]
    }
}

impl Display for Date {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for Date {
    type Err = ParseError;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let error = || parse_error(text, "a date (`2026-12-25`)");
        let (year, month_day) = text.split_once('-').ok_or_else(error)?;
        let year = parse_digits(year, 4, 4).ok_or_else(error)?;
        let month_day: MonthDay = month_day.parse().map_err(|_| error())?;
        Self::new(year as i32, month_day.month, month_day.day).ok_or_else(error)
    }
}

/// A time of the day, to the millisecond: `20:30`, `20:30:15`, `20:30:15.250`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimeOfDay {
    /// `0` to `23`.
    pub hour: u8,
    /// `0` to `59`.
    pub minute: u8,
    /// `0` to `59`.
    pub second: u8,
    /// `0` to `999`.
    pub millisecond: u16,
}

impl TimeOfDay {
    pub const MIDNIGHT: Self = Self { hour: 0, minute: 0, second: 0, millisecond: 0 };

    /// `None` if out of range. `24:00` is the end of the day: the same as midnight.
    pub const fn new(hour: u8, minute: u8, second: u8) -> Option<Self> {
        match (hour, minute, second) {
            (24, 0, 0) => Some(Self::MIDNIGHT),
            (0..24, 0..60, 0..60) => Some(Self { hour, minute, second, millisecond: 0 }),
            _ => None,
        }
    }

    /// The same time, at this millisecond (`0` to `999`).
    pub const fn with_millisecond(mut self, millisecond: u16) -> Self {
        self.millisecond = millisecond;
        self
    }

    /// The milliseconds are dropped.
    pub const fn seconds_since_midnight(self) -> u32 {
        self.hour as u32 * 3600 + self.minute as u32 * 60 + self.second as u32
    }
}

/// The seconds and the milliseconds are only written if they are not zero.
impl Display for TimeOfDay {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{:02}:{:02}", self.hour, self.minute)?;
        if self.second != 0 || self.millisecond != 0 {
            write!(f, ":{:02}", self.second)?;
        }
        if self.millisecond != 0 {
            write!(f, ".{:03}", self.millisecond)?;
        }
        Ok(())
    }
}

impl FromStr for TimeOfDay {
    type Err = ParseError;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let error = || parse_error(text, "a time of the day (`20:30`, `20:30:15`, `20:30:15.250`)");
        let (clock, millisecond) = match text.split_once('.') {
            Some((clock, millisecond)) => (clock, Some(parse_digits(millisecond, 3, 3).ok_or_else(error)? as u16)),
            None => (text, None),
        };
        let mut parts = clock.split(':');
        let mut next = |required: bool| match parts.next() {
            Some(part) => parse_digits(part, 2, 2).map(|v| v as u8),
            None if required => None,
            None => Some(0),
        };
        // The milliseconds need the seconds.
        let (hour, minute, second) = (next(true).ok_or_else(error)?, next(true).ok_or_else(error)?, next(millisecond.is_some()).ok_or_else(error)?);
        if parts.next().is_some() {
            return Err(error());
        }
        let millisecond = millisecond.unwrap_or(0);
        // Nothing is after the end of the day.
        if hour == 24 && millisecond != 0 {
            return Err(error());
        }
        Self::new(hour, minute, second).map(|time| time.with_millisecond(millisecond)).ok_or_else(error)
    }
}

/// A date and a time of the day, on a wall clock: `2026-12-25 20:30:00`.
///
/// It doesn't know its time zone: [`Self::utc_now`] is in UTC, [`Self::local_now`] and the [`Calendar`] in local time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime {
    pub date: Date,
    pub time: TimeOfDay,
}

impl DateTime {
    pub const fn new(date: Date, time: TimeOfDay) -> Self {
        Self { date, time }
    }

    /// The date of a number of milliseconds since the Unix epoch.
    const fn from_unix_millis(millis: i64) -> Self {
        let (days, millis_of_day) = (millis.div_euclid(86_400_000), millis.rem_euclid(86_400_000));
        let second_of_day = millis_of_day / 1_000;
        let time = TimeOfDay {
            hour: (second_of_day / 3_600) as u8,
            minute: (second_of_day / 60 % 60) as u8,
            second: (second_of_day % 60) as u8,
            millisecond: (millis_of_day % 1_000) as u16,
        };
        Self::new(Date::from_days_since_unix_epoch(days), time)
    }

    /// When the app was launched, in UTC (see [`SinceUnixEpoch::launch_since_unix_epoch`]).
    pub fn utc_launch() -> Self {
        TimeOf::<f64>::launch_since_unix_epoch().to_utc_date_time()
    }

    /// Now, in the time zone of the system, to the second.
    pub fn local_now() -> Self {
        use chrono::{Datelike, Timelike};
        let now = chrono::Local::now();
        Self::new(
            Date { year: now.year(), month: now.month() as u8, day: now.day() as u8 },
            TimeOfDay { hour: now.hour() as u8, minute: now.minute() as u8, second: Ord::min(now.second(), 59) as u8, millisecond: 0 },
        )
    }

    /// Now, in UTC (see [`SinceUnixEpoch::now_since_unix_epoch`]).
    pub fn utc_now() -> Self {
        TimeOf::<f64>::now_since_unix_epoch().to_utc_date_time()
    }

    pub const fn month_day(self) -> MonthDay {
        self.date.month_day()
    }
    pub const fn weekday(self) -> Weekday {
        self.date.weekday()
    }

    /// Like `2026-12-12_14-03-22`: valid in a file name on every platform (no `:`), and sorted like the dates.
    /// To the second, see [`Self::to_path_name_millis`].
    pub fn to_path_name(&self) -> String {
        let TimeOfDay { hour, minute, second, millisecond: _ } = self.time;
        format!("{}_{hour:02}-{minute:02}-{second:02}", self.date)
    }

    /// Like `2026-12-12_14-03-22-123` (no `.`, taken for an extension), see [`Self::to_path_name`].
    pub fn to_path_name_millis(&self) -> String {
        format!("{}-{:03}", self.to_path_name(), self.time.millisecond)
    }
}

/// The seconds are always written, the milliseconds only if they are not zero.
impl Display for DateTime {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let TimeOfDay { hour, minute, second, millisecond } = self.time;
        write!(f, "{} {hour:02}:{minute:02}:{second:02}", self.date)?;
        if millisecond != 0 {
            write!(f, ".{millisecond:03}")?;
        }
        Ok(())
    }
}

impl FromStr for DateTime {
    type Err = ParseError;
    /// `2026-12-25 20:30:00`, `2026-12-25 20:30`, or `2026-12-25` (at midnight). A `T` can separate the date and the time.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let error = || parse_error(text, "a date and a time (`2026-12-25 20:30:00`)");
        let (date, time) = match text.split_once([' ', 'T']) {
            Some((date, time)) => (date, Some(time)),
            None => (text, None),
        };
        let date = date.parse().map_err(|_| error())?;
        let time = match time {
            Some(time) => time.parse().map_err(|_| error())?,
            None => TimeOfDay::MIDNIGHT,
        };
        Ok(Self { date, time })
    }
}

impl From<Date> for DateTime {
    /// At midnight.
    fn from(date: Date) -> Self {
        Self::new(date, TimeOfDay::MIDNIGHT)
    }
}

/// `min..=max` ASCII digits.
fn parse_digits(text: &str, min: usize, max: usize) -> Option<u32> {
    if text.len() < min || text.len() > max || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// Serialized as their text.
macro_rules! serde_as_text {
    ($($name:ident),*) => {
        $(
            #[cfg(feature = "serde")]
            impl Serialize for $name {
                fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                    serializer.collect_str(self)
                }
            }
            #[cfg(feature = "serde")]
            impl<'de> Deserialize<'de> for $name {
                fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    let text = <std::borrow::Cow<'de, str>>::deserialize(deserializer)?;
                    text.parse().map_err(serde::de::Error::custom)
                }
            }
        )*
    };
}
pub(crate) use serde_as_text;
serde_as_text!(MonthDay, Date, TimeOfDay, DateTime);

#[cfg(test)]
mod tests {
    use super::*;
    use hexga_time::ToUtcName;

    fn time(secs: f64) -> TimeOf<f64> { TimeOf::from_secs(secs) }

    #[test]
    fn dates_of_known_times() {
        let date = |secs: f64| time(secs).to_utc_date_time().to_string();
        assert_eq!(date(0.0), "1970-01-01 00:00:00");
        assert_eq!(date(951_782_400.0), "2000-02-29 00:00:00");
        assert_eq!(date(1_700_000_000.25), "2023-11-14 22:13:20.250");
        // Before the epoch: the millisecond still counts forward from the second.
        assert_eq!(date(-1.0), "1969-12-31 23:59:59");
        assert_eq!(date(-0.25), "1969-12-31 23:59:59.750");
        assert_eq!(date(4_107_542_399.0), "2100-02-28 23:59:59");
    }

    #[test]
    fn path_names() {
        let time = time(1_700_000_000.007);
        let date = time.to_utc_date_time();
        // The same names as the ones of `hexga_time`.
        assert_eq!(date.to_path_name(), time.to_utc_path_name());
        assert_eq!(date.to_path_name_millis(), "2023-11-14_22-13-20-007");
    }

    #[test]
    fn now_is_valid() {
        assert!(DateTime::utc_launch() <= DateTime::utc_now());
        let now = DateTime::local_now();
        assert!(Date::new(now.date.year, now.date.month, now.date.day).is_some());
    }

    #[test]
    fn weekdays_of_known_dates() {
        assert_eq!(Date::new(1970, 1, 1).unwrap().weekday(), Weekday::Thursday);
        assert_eq!(Date::new(2026, 12, 25).unwrap().weekday(), Weekday::Friday);
        assert_eq!(Date::new(2000, 2, 29).unwrap().weekday(), Weekday::Tuesday);
        assert_eq!(Date::new(1969, 12, 31).unwrap().weekday(), Weekday::Wednesday);
    }

    #[test]
    fn parse_and_display_round_trip() {
        for text in ["2026-12-25 20:30:00", "1999-01-01 00:00:59", "1999-01-01 00:00:00.005"] {
            assert_eq!(text.parse::<DateTime>().unwrap().to_string(), text);
        }
        assert_eq!("2026-12-25".parse::<DateTime>().unwrap().time, TimeOfDay::MIDNIGHT);
        assert_eq!("20:30".parse::<TimeOfDay>().unwrap().to_string(), "20:30");
        assert_eq!("20:30:00.250".parse::<TimeOfDay>().unwrap().to_string(), "20:30:00.250");
        assert_eq!("20:30:15".parse::<TimeOfDay>().unwrap().seconds_since_midnight(), 20 * 3600 + 30 * 60 + 15);
        assert_eq!("24:00".parse::<TimeOfDay>(), Ok(TimeOfDay::MIDNIGHT));
        assert_eq!("2-9".parse::<MonthDay>().unwrap().to_string(), "02-09");
        assert!("02-30".parse::<MonthDay>().is_err());
        assert!("2027-02-29".parse::<Date>().is_err());
        assert!("2028-02-29".parse::<Date>().is_ok());
        assert!("25:00".parse::<TimeOfDay>().is_err());
        assert!("20:30.250".parse::<TimeOfDay>().is_err());
        assert!("24:00:00.001".parse::<TimeOfDay>().is_err());
        assert_eq!("sunday".parse(), Ok(Weekday::Sunday));
    }
}
