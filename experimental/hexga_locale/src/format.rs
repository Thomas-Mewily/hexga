//! [`LocaleFormat`]: how a locale writes the dates and the numbers, its direction and its keyboard.
use super::*;

/// Where a text starts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextDirection {
    /// `ltr`: most of the languages.
    #[default]
    LeftToRight,
    /// `rtl`: Arabic, Hebrew...
    RightToLeft,
}

/// The order of the letters of a keyboard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyboardLayout {
    /// `qwertyuiop`: English, and most of the languages.
    #[default]
    Qwerty,
    /// `azertyuiop`: France and Belgium.
    Azerty,
    /// `qwertzuiop`: Germany, Austria, Switzerland, and Central Europe.
    Qwertz,
}

/// A part of the pattern of a date. The numbers are the least number of digits.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Part {
    Text(String),
    Year,
    /// Its last 2 digits.
    YearShort,
    Month(usize),
    MonthName { short: bool },
    Day(usize),
    WeekdayName { short: bool },
    Hour(usize),
    /// `1` to `12`.
    Hour12(usize),
    Minute(usize),
    Second(usize),
    AmPm,
}

/// A pattern of a date or of a time, read once: see [`LocaleFormat`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Pattern {
    parts: Vec<Part>,
}
impl Pattern {
    fn new(pattern: &str) -> Self {
        let mut parts = Vec::new();
        let mut text = String::new();
        let mut chars = pattern.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\'' {
                // `''` is a quote, else what is between two of them is a text.
                if chars.next_if_eq(&'\'').is_some() {
                    text.push('\'');
                } else {
                    text.extend(chars.by_ref().take_while(|c| *c != '\''));
                }
                continue;
            }
            let mut len = 1;
            while c.is_ascii_alphabetic() && chars.next_if_eq(&c).is_some() {
                len += 1;
            }
            let part = match (c, len) {
                ('y', 2) => Part::YearShort,
                ('y', _) => Part::Year,
                ('M', 1..=2) => Part::Month(len),
                ('M', _) => Part::MonthName { short: len == 3 },
                ('d', _) => Part::Day(len),
                ('E', _) => Part::WeekdayName { short: len <= 3 },
                ('H', _) => Part::Hour(len),
                ('h', _) => Part::Hour12(len),
                ('m', _) => Part::Minute(len),
                ('s', _) => Part::Second(len),
                ('a', _) => Part::AmPm,
                _ => {
                    text.extend(std::iter::repeat_n(c, len));
                    continue;
                }
            };
            if !text.is_empty() {
                parts.push(Part::Text(std::mem::take(&mut text)));
            }
            parts.push(part);
        }
        if !text.is_empty() {
            parts.push(Part::Text(text));
        }
        Self { parts }
    }
    fn write(&self, names: &LocaleFormat, DateTime { date, time }: DateTime) -> String {
        let mut out = String::new();
        let name = |names: &[String], index: usize| names.iter().nth(index).cloned().unwrap_or_default();
        for part in &self.parts {
            let (value, digits) = match part {
                Part::Text(text) => {
                    out.push_str(text);
                    continue;
                }
                Part::MonthName { short } => {
                    out.push_str(&name(if *short { &names.months_short } else { &names.months }, date.month as usize - 1));
                    continue;
                }
                Part::WeekdayName { short } => {
                    out.push_str(&name(if *short { &names.weekdays_short } else { &names.weekdays }, date.weekday() as usize));
                    continue;
                }
                Part::AmPm => {
                    out.push_str(&name(&names.am_pm, (time.hour >= 12) as usize));
                    continue;
                }
                Part::Year => (date.year, 1),
                Part::YearShort => (date.year.rem_euclid(100), 2),
                Part::Month(digits) => (date.month as i32, *digits),
                Part::Day(digits) => (date.day as i32, *digits),
                Part::Hour(digits) => (time.hour as i32, *digits),
                Part::Hour12(digits) => ((time.hour as i32 + 11) % 12 + 1, *digits),
                Part::Minute(digits) => (time.minute as i32, *digits),
                Part::Second(digits) => (time.second as i32, *digits),
            };
            let _ = write!(out, "{value:0digits$}");
        }
        out
    }
}

/// How a locale works, read from its keys `locale.*` when the locales change. An app can add a locale or change one: they are
/// ordinary keys of its [`Translations`]. What a locale doesn't say is as in English.
///
/// | Key | Value |
/// |---|---|
/// | `locale.name` | Its name, in its language: `Français` |
/// | `locale.direction` | `ltr`, `rtl` |
/// | `locale.keyboard` | `qwerty`, `azerty`, `qwertz` |
/// | `locale.date`, `locale.date.long` | A pattern: `dd/MM/yyyy`, `EEEE d MMMM y` |
/// | `locale.time`, `locale.time.long` | A pattern: `HH:mm`, `h:mm:ss a` |
/// | `locale.date_time` | `{date} {time}` |
/// | `locale.months`, `locale.months.short` | 12 names, with <code>\|</code> between them |
/// | `locale.weekdays`, `locale.weekdays.short` | 7 names, from Monday |
/// | `locale.am_pm` | 2 names |
/// | `locale.number.decimal`, `locale.number.group` | Before the decimals, and between the thousands |
///
/// The patterns are the ones of the Unicode CLDR: `y` `yy` the year, `M` `MM` the month (`MMM` `MMMM` its name), `d` `dd` the
/// day (`EEE` `EEEE` its name), `H` `HH` the hour (`h` `hh` until `12`, with `a` for AM or PM), `m` `mm` the minutes, `s` `ss`
/// the seconds. The other letters go between two `'`: `d 'de' MMMM`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LocaleFormat {
    pub id: LocaleID,
    /// In its language: `Français`.
    pub name: String,
    pub direction: TextDirection,
    pub keyboard: KeyboardLayout,
    /// The 12 months, as they are in a date.
    pub months: Vec<String>,
    pub months_short: Vec<String>,
    /// From Monday.
    pub weekdays: Vec<String>,
    pub weekdays_short: Vec<String>,
    am_pm: Vec<String>,
    /// Before the decimals.
    pub decimal: String,
    /// Between the thousands. Can be empty.
    pub group: String,
    date: Pattern,
    date_long: Pattern,
    time: Pattern,
    time_long: Pattern,
    date_time: String,
}
impl LocaleFormat {
    /// `get`: the values of the keys `locale.*`, the most precise first. A value that isn't valid is skipped.
    pub(crate) fn new<'a, I: Iterator<Item = Arc<str>>>(id: LocaleID, get: impl Fn(&'a str) -> I) -> Self {
        let text = |key: &'a str| get(key).next().map(|text| text.to_string()).unwrap_or_default();
        let names = |key: &'a str, count: usize| {
            let names = |text: Arc<str>| text.split('|').map(|name| name.trim().to_owned()).collect::<Vec<_>>();
            get(key).map(names).find(|names| names.len() == count).unwrap_or_default()
        };
        let pattern = |key: &'a str| Pattern::new(&text(key));
        let direction = |text: Arc<str>| match &*text {
            "ltr" => Some(TextDirection::LeftToRight),
            "rtl" => Some(TextDirection::RightToLeft),
            _ => None,
        };
        let keyboard = |text: Arc<str>| match &*text {
            "qwerty" => Some(KeyboardLayout::Qwerty),
            "azerty" => Some(KeyboardLayout::Azerty),
            "qwertz" => Some(KeyboardLayout::Qwertz),
            _ => None,
        };
        Self {
            id,
            name: text("locale.name"),
            direction: get("locale.direction").find_map(direction).unwrap_or_default(),
            keyboard: get("locale.keyboard").find_map(keyboard).unwrap_or_default(),
            months: names("locale.months", 12),
            months_short: names("locale.months.short", 12),
            weekdays: names("locale.weekdays", 7),
            weekdays_short: names("locale.weekdays.short", 7),
            am_pm: names("locale.am_pm", 2),
            decimal: text("locale.number.decimal"),
            group: text("locale.number.group"),
            date: pattern("locale.date"),
            date_long: pattern("locale.date.long"),
            time: pattern("locale.time"),
            time_long: pattern("locale.time.long"),
            date_time: text("locale.date_time"),
        }
    }

    /// `25/12/2026`.
    pub fn date(&self, date: Date) -> String {
        self.date.write(self, DateTime::new(date, TimeOfDay::MIDNIGHT))
    }
    /// With names: `vendredi 25 décembre 2026`.
    pub fn date_long(&self, date: Date) -> String {
        self.date_long.write(self, DateTime::new(date, TimeOfDay::MIDNIGHT))
    }
    /// `20:30`, `8:30 PM`.
    pub fn time(&self, time: TimeOfDay) -> String {
        self.time.write(self, DateTime::new(Date { year: 1970, month: 1, day: 1 }, time))
    }
    /// With the seconds: `20:30:15`.
    pub fn time_long(&self, time: TimeOfDay) -> String {
        self.time_long.write(self, DateTime::new(Date { year: 1970, month: 1, day: 1 }, time))
    }
    /// [`Self::date`] and [`Self::time`].
    pub fn date_time(&self, date: DateTime) -> String {
        self.date_time.replace("{date}", &self.date(date.date)).replace("{time}", &self.time(date.time))
    }
    /// `1234567.5` is `1 234 567,5` in French. To choose the number of decimals: `format.number(format_args!("{price:.2}"))`.
    pub fn number(&self, number: impl Display) -> String {
        let number = number.to_string();
        let start = number.find(|c: char| c.is_ascii_digit()).unwrap_or(number.len());
        let (sign, digits) = number.split_at(start);
        let (whole, decimals) = digits.split_once('.').map_or((digits, None), |(whole, decimals)| (whole, Some(decimals)));
        // Not a number written with digits (`inf`, `1e30`...).
        if whole.is_empty() || !whole.bytes().chain(decimals.unwrap_or_default().bytes()).all(|byte| byte.is_ascii_digit()) {
            return number;
        }
        let mut out = String::from(sign);
        for (index, digit) in whole.chars().enumerate() {
            if index > 0 && (whole.len() - index) % 3 == 0 {
                out.push_str(&self.group);
            }
            out.push(digit);
        }
        if let Some(decimals) = decimals {
            out.push_str(&self.decimal);
            out.push_str(decimals);
        }
        out
    }
}
