//! [`Periods`]: named periods, and the [`Calendar`] singleton.
use super::*;
use hexga_core::singleton::SingletonLazyMutex;

// Todo I'm not sure about the design

/// Named periods (`"xmas"`, `"night"`...), so that a [`Period`] can refer to them by name.
///
/// [`Load`] and [`Save`] as a map from the names to the periods (as text):
///
/// ```ron
/// { "xmas": "12-20..12-26", "night": "21:00..06:00", "winter_night": "winter & night" }
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(transparent))]
pub struct Periods {
    pub(crate) periods: BTreeMap<String, Period>,
}

impl Periods {
    /// Empty.
    pub const fn new() -> Self {
        Self { periods: BTreeMap::new() }
    }

    /// The default periods of the [`Calendar`] (the seasons are the ones of the northern hemisphere):
    ///
    /// | Name | Period |
    /// |---|---|
    /// | `morning` | `06:00..12:00` |
    /// | `afternoon` | `12:00..18:00` |
    /// | `evening` | `18:00..21:00` |
    /// | `night` | `21:00..06:00` |
    /// | `day` | `06:00..21:00` |
    /// | `weekend` | `saturday \| sunday` |
    /// | `new_year` | `12-31..01-01` |
    /// | `valentine` | `02-14` |
    /// | `halloween` | `10-31 \| 11-01 & 00:00..06:00` |
    /// | `spooky` | `10-25..10-31 \| halloween` |
    /// | `xmas` | `12-20..12-26` |
    /// | `spring` | `03-20..06-20` |
    /// | `summer` | `06-21..09-22` |
    /// | `autumn` | `09-23..12-20` |
    /// | `winter` | `12-21..03-19` |
    pub fn standard() -> Self {
        [
            ("morning", "06:00..12:00"),
            ("afternoon", "12:00..18:00"),
            ("evening", "18:00..21:00"),
            ("night", "21:00..06:00"),
            ("day", "06:00..21:00"),
            ("weekend", "saturday | sunday"),
            ("new_year", "12-31..01-01"),
            ("valentine", "02-14"),
            ("halloween", "10-31 | 11-01 & 00:00..06:00"),
            ("spooky", "10-25..10-31 | halloween"),
            ("xmas", "12-20..12-26"),
            ("spring", "03-20..06-20"),
            ("summer", "06-21..09-22"),
            ("autumn", "09-23..12-20"),
            ("winter", "12-21..03-19"),
        ]
        .into_iter()
        .map(|(name, period)| (name.to_owned(), period.parse().expect("valid default period")))
        .collect()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &Period)> {
        self.periods.iter().map(|(name, period)| (name.as_str(), period))
    }
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.periods.keys().map(String::as_str)
    }
}

impl Load for Periods {}
impl Save for Periods {}

impl FromIterator<(String, Period)> for Periods {
    fn from_iter<I: IntoIterator<Item = (String, Period)>>(iter: I) -> Self {
        Self { periods: iter.into_iter().collect() }
    }
}
impl Extend<(String, Period)> for Periods {
    fn extend<I: IntoIterator<Item = (String, Period)>>(&mut self, iter: I) {
        self.periods.extend(iter);
    }
}
impl IntoIterator for Periods {
    type Item = (String, Period);
    type IntoIter = std::collections::btree_map::IntoIter<String, Period>;
    fn into_iter(self) -> Self::IntoIter {
        self.periods.into_iter()
    }
}

impl Length for Periods {
    fn len(&self) -> usize {
        self.periods.len()
    }
}
impl Clear for Periods {
    fn clear(&mut self) {
        self.periods.clear();
    }
}
impl<'k> CollectionIndex<&'k str> for Periods {
    type Output = Period;
    type Ref<'a>
        = &'a Period
    where
        Self: 'a;
}
impl<'k> CollectionIndexMut<&'k str> for Periods {
    type OutputMut = Period;
    type RefMut<'a>
        = &'a mut Period
    where
        Self: 'a;
}
impl<'k> Get<&'k str> for Periods {
    fn get<'a>(&'a self, name: &'k str) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.periods.get(name)
    }
}
impl<'k> GetMut<&'k str> for Periods {
    fn get_mut<'a>(&'a mut self, name: &'k str) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        self.periods.get_mut(name)
    }
}
impl<K: Into<String>> Insert<K, Period> for Periods {
    fn insert(&mut self, name: K, period: Period) -> Option<Period> {
        self.periods.insert(name.into(), period)
    }
}
impl<'k> Remove<&'k str> for Periods {
    type Output = Period;
    fn remove(&mut self, name: &'k str) -> Option<Period> {
        self.periods.remove(name)
    }
}

/// What can be checked by the [`Calendar`]: a [`Period`], or its text (it panics if the text is not a period).
pub trait ToPeriod {
    fn to_period(&self) -> std::borrow::Cow<'_, Period>;
}
impl ToPeriod for Period {
    fn to_period(&self) -> std::borrow::Cow<'_, Period> {
        std::borrow::Cow::Borrowed(self)
    }
}
impl ToPeriod for str {
    #[track_caller]
    fn to_period(&self) -> std::borrow::Cow<'_, Period> {
        std::borrow::Cow::Owned(self.parse().unwrap_or_else(|e| panic!("{e}")))
    }
}
impl ToPeriod for String {
    #[track_caller]
    fn to_period(&self) -> std::borrow::Cow<'_, Period> {
        self.as_str().to_period()
    }
}
impl<T: ToPeriod + ?Sized> ToPeriod for &T {
    #[track_caller]
    fn to_period(&self) -> std::borrow::Cow<'_, Period> {
        (**self).to_period()
    }
}

/// The state of the [`Calendar`] singleton.
#[derive(Clone, Debug, PartialEq, Eq)]
struct CalendarState {
    periods: Periods,
    /// `None`: the clock.
    now: Option<DateTime>,
}

impl Default for CalendarState {
    fn default() -> Self {
        Self { periods: Periods::standard(), now: None }
    }
}

static CALENDAR: SingletonLazyMutex<CalendarState> = SingletonLazyMutex::new(CalendarState::default);

singleton_zst!(
    /// The calendar of the whole program: the date (the local time, unless it was set), and the named periods
    /// ([`Periods::standard`] by default).
    ///
    /// Like [`Periods`]: [`Get`] (a copy of a period), [`Insert`], [`Remove`], [`Length`] and [`Clear`].
    ///
    /// ```
    /// use hexga_calendar::prelude::*;
    /// use hexga_core::prelude::*; // Insert
    ///
    /// Calendar.insert("lunch", "12:00..13:30".parse().unwrap());
    /// assert!(Calendar.contains("lunch & summer", "2026-07-01 12:30".parse().unwrap()));
    /// ```
    pub struct Calendar;
);

impl Calendar {
    /// The date of the calendar: the one that was set, else the local time of the system.
    pub fn now(self) -> DateTime {
        let now = CALENDAR.get_mut().now;
        now.unwrap_or_else(DateTime::local_now)
    }
    /// Freezes the date of the calendar (to test, to travel in time...). `None` follows the clock of the system again.
    pub fn set_now(self, now: Option<DateTime>) {
        CALENDAR.get_mut().now = now;
    }

    /// Is the date of the calendar in the period? Its names are the ones of the calendar.
    ///
    /// Panics if a text is not a period.
    #[track_caller]
    pub fn is_now(self, period: impl ToPeriod) -> bool {
        self.contains(period, self.now())
    }

    /// Is the date in the period? Its names are the ones of the calendar.
    ///
    /// Panics if a text is not a period.
    #[track_caller]
    pub fn contains(self, period: impl ToPeriod, date: DateTime) -> bool {
        let period = period.to_period();
        period.contains(date, &CALENDAR.get_mut().periods)
    }

    /// A copy of the named periods.
    pub fn periods(self) -> Periods {
        CALENDAR.get_mut().periods.clone()
    }
    /// Replaces all the named periods (ex: loaded from a file).
    pub fn set_periods(self, periods: Periods) {
        CALENDAR.get_mut().periods = periods;
    }
}

impl Length for Calendar {
    fn len(&self) -> usize {
        CALENDAR.get_mut().periods.len()
    }
}
impl Clear for Calendar {
    fn clear(&mut self) {
        CALENDAR.get_mut().periods.clear();
    }
}
impl<'k> CollectionIndex<&'k str> for Calendar {
    type Output = Period;
    type Ref<'a>
        = Box<Period>
    where
        Self: 'a;
}
/// A copy of the named period.
impl<'k> Get<&'k str> for Calendar {
    fn get<'a>(&'a self, name: &'k str) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        CALENDAR.get_mut().periods.get(name).cloned().map(Box::new)
    }
}
impl<K: Into<String>> Insert<K, Period> for Calendar {
    fn insert(&mut self, name: K, period: Period) -> Option<Period> {
        CALENDAR.get_mut().periods.insert(name, period)
    }
}
impl<'k> Remove<&'k str> for Calendar {
    type Output = Period;
    fn remove(&mut self, name: &'k str) -> Option<Period> {
        CALENDAR.get_mut().periods.remove(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_periods() {
        let periods = Periods::standard();
        let at = |text: &str| text.parse::<DateTime>().unwrap();
        let is = |period: &str, date: &str| period.parse::<Period>().unwrap().contains(at(date), &periods);
        assert!(is("xmas & night", "2026-12-24 23:00"));
        assert!(is("winter", "2027-01-15"));
        assert!(is("weekend", "2026-12-26"));
        assert!(!is("weekend", "2026-12-25"));
        assert!(is("morning", "2026-12-25 06:00"));
        assert!(!is("morning", "2026-12-25 12:00"));
        assert!(!is("halloween", "2026-10-30 23:59"));
        assert!(is("halloween", "2026-10-31 00:00"));
        assert!(is("halloween", "2026-11-01 05:59"));
        assert!(!is("halloween", "2026-11-01 06:00"));
        assert!(is("spooky", "2026-10-25"));
        assert!(is("spooky", "2026-11-01 05:59"));
        assert!(!is("spooky", "2026-10-24 23:59"));
        assert!(!is("spooky", "2026-11-01 06:00"));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn periods_are_saved_as_text() {
        let mut periods = Periods::new();
        periods.insert("xmas", "12-20..12-26".parse().unwrap());
        periods.insert("winter_night", "winter & night".parse().unwrap());
        let ron = periods.to_ron().unwrap();
        assert!(str::contains(&ron, "\"winter & night\""), "{ron}");
        assert_eq!(Periods::from_ron(&ron).unwrap(), periods);
    }
}
