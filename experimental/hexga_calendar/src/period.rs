//! [`Period`]: when something happens (a day, some hours, a named period...), written as text.
use super::*;

/// When something happens: some days, some hours, a day of the week, a named period... or a mix of them.
///
/// Written as text, the same in the code and in the files (it is serialized as its text): see the crate documentation.
///
/// ```
/// use hexga_calendar::prelude::*;
///
/// let period: Period = "xmas & (night | weekend)".parse().unwrap();
/// assert_eq!(period.to_string(), "xmas & (night | weekend)");
///
/// let night: Period = "20:00..06:00".parse().unwrap();
/// let date: DateTime = "2026-01-01 23:00".parse().unwrap();
/// assert!(night.contains(date, &Periods::new()));
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Period {
    Always,
    /// A day of the year, every year: `12-25`.
    Day(MonthDay),
    /// The days between, both included, every year: `12-20..01-05`. Goes over the new year if the end is before the start.
    Days(MonthDay, MonthDay),
    /// A day of a year: `2026-12-25`.
    Date(Date),
    /// The days between, both included: `2026-12-20..2027-01-05`.
    Dates(Date, Date),
    /// The times of the day between, the end excluded: `20:00..06:00`. Goes over midnight if the end is before the start.
    Hours(TimeOfDay, TimeOfDay),
    /// A day of the week: `monday`.
    Weekday(Weekday),
    /// The period of this name in the [`Periods`] (ex: of the [`Calendar`]): `xmas`.
    ///
    /// A name starts with a letter or `_`, followed by letters, digits and `_`.
    Named(String),
    /// When they all are: `a & b`.
    All(Vec<Period>),
    /// When one of them is: `a | b`.
    Any(Vec<Period>),
    /// When it is not: `!a`.
    Not(Box<Period>),
}

impl Default for Period {
    fn default() -> Self {
        Self::Always
    }
}

impl Period {
    pub fn named(name: impl Into<String>) -> Self {
        Self::Named(name.into())
    }

    /// Both.
    pub fn and(self, other: Period) -> Self {
        match self {
            Self::All(mut all) => {
                all.push(other);
                Self::All(all)
            }
            period => Self::All(vec![period, other]),
        }
    }
    /// Either.
    pub fn or(self, other: Period) -> Self {
        match self {
            Self::Any(mut any) => {
                any.push(other);
                Self::Any(any)
            }
            period => Self::Any(vec![period, other]),
        }
    }

    /// Is the date in the period? The named periods are looked up in `periods` (an unknown one is never).
    pub fn contains(&self, date: DateTime, periods: &Periods) -> bool {
        self.contains_at_depth(date, periods, 0)
    }

    /// A name can refer to another one: limited, to stop on a cycle (`a` is `b`, `b` is `a`).
    const MAX_DEPTH: usize = 32;

    pub(crate) fn contains_at_depth(&self, date: DateTime, periods: &Periods, depth: usize) -> bool {
        match self {
            Self::Always => true,
            Self::Day(day) => date.month_day() == *day,
            Self::Days(from, to) => {
                let day = date.month_day();
                if from <= to { (*from..=*to).contains(&day) } else { day >= *from || day <= *to }
            }
            Self::Date(day) => date.date == *day,
            Self::Dates(from, to) => (*from..=*to).contains(&date.date),
            Self::Hours(from, to) => {
                let time = date.time;
                if from <= to { (*from..*to).contains(&time) } else { time >= *from || time < *to }
            }
            Self::Weekday(day) => date.weekday() == *day,
            Self::Named(name) => {
                depth < Self::MAX_DEPTH && periods.periods.get(name).is_some_and(|period| period.contains_at_depth(date, periods, depth + 1))
            }
            Self::All(all) => all.iter().all(|period| period.contains_at_depth(date, periods, depth)),
            Self::Any(any) => any.iter().any(|period| period.contains_at_depth(date, periods, depth)),
            Self::Not(period) => !period.contains_at_depth(date, periods, depth),
        }
    }

    /// The names it refers to, directly.
    pub fn names(&self) -> Vec<&str> {
        let mut names = Vec::new();
        self.collect_names(&mut names);
        names
    }
    fn collect_names<'a>(&'a self, names: &mut Vec<&'a str>) {
        match self {
            Self::Named(name) => names.push(name),
            Self::All(periods) | Self::Any(periods) => periods.iter().for_each(|period| period.collect_names(names)),
            Self::Not(period) => period.collect_names(names),
            _ => {}
        }
    }

    /// Binds less than `&`, which binds less than `!`.
    fn precedence(&self) -> u8 {
        match self {
            Self::Any(_) => 0,
            Self::All(_) => 1,
            _ => 2,
        }
    }
}

impl From<Weekday> for Period {
    fn from(day: Weekday) -> Self {
        Self::Weekday(day)
    }
}
impl From<MonthDay> for Period {
    fn from(day: MonthDay) -> Self {
        Self::Day(day)
    }
}
impl From<Date> for Period {
    fn from(day: Date) -> Self {
        Self::Date(day)
    }
}
impl From<Range<TimeOfDay>> for Period {
    fn from(hours: Range<TimeOfDay>) -> Self {
        Self::Hours(hours.start, hours.end)
    }
}
impl From<RangeInclusive<MonthDay>> for Period {
    fn from(days: RangeInclusive<MonthDay>) -> Self {
        Self::Days(*days.start(), *days.end())
    }
}
impl From<RangeInclusive<Date>> for Period {
    fn from(days: RangeInclusive<Date>) -> Self {
        Self::Dates(*days.start(), *days.end())
    }
}

impl Not for Period {
    type Output = Period;
    fn not(self) -> Self::Output {
        match self {
            Self::Not(period) => *period,
            period => Self::Not(Box::new(period)),
        }
    }
}
impl BitAnd for Period {
    type Output = Period;
    fn bitand(self, rhs: Self) -> Self::Output {
        self.and(rhs)
    }
}
impl BitOr for Period {
    type Output = Period;
    fn bitor(self, rhs: Self) -> Self::Output {
        self.or(rhs)
    }
}

impl Display for Period {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        // A child that binds less than its parent is grouped.
        let child = |f: &mut Formatter<'_>, period: &Period, parent: u8| {
            if period.precedence() < parent { write!(f, "({period})") } else { write!(f, "{period}") }
        };
        let list = |f: &mut Formatter<'_>, periods: &[Period], separator: &str, parent: u8| {
            for (i, period) in periods.iter().enumerate() {
                if i > 0 {
                    f.write_str(separator)?;
                }
                child(f, period, parent)?;
            }
            Ok(())
        };
        match self {
            Self::Always => f.write_str("always"),
            Self::Day(day) => write!(f, "{day}"),
            Self::Days(from, to) => write!(f, "{from}..{to}"),
            Self::Date(day) => write!(f, "{day}"),
            Self::Dates(from, to) => write!(f, "{from}..{to}"),
            Self::Hours(from, to) => write!(f, "{from}..{to}"),
            Self::Weekday(day) => write!(f, "{day}"),
            Self::Named(name) => f.write_str(name),
            Self::All(all) if all.is_empty() => f.write_str("always"),
            Self::All(all) => list(f, all, " & ", 2),
            Self::Any(any) if any.is_empty() => f.write_str("!always"),
            Self::Any(any) => list(f, any, " | ", 1),
            Self::Not(period) => {
                f.write_str("!")?;
                child(f, period, 2)
            }
        }
    }
}

impl FromStr for Period {
    type Err = ParseError;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let tokens = tokenize(text);
        let mut parser = Parser { text, tokens: &tokens, pos: 0 };
        let period = parser.any()?;
        match parser.tokens.get(parser.pos) {
            None => Ok(period),
            Some(_) => Err(parse_error(text, "a period (unexpected text at the end)")),
        }
    }
}

serde_as_text!(Period);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Token<'a> {
    And,
    Or,
    Not,
    Open,
    Close,
    Atom(&'a str),
}

fn tokenize(text: &str) -> Vec<Token<'_>> {
    let mut tokens = Vec::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let token = match c {
            '&' => Some(Token::And),
            '|' => Some(Token::Or),
            '!' => Some(Token::Not),
            '(' => Some(Token::Open),
            ')' => Some(Token::Close),
            c if c.is_whitespace() => None,
            _ => {
                let end = rest.find(|c: char| c.is_whitespace() || "&|!()".contains(c)).unwrap_or(rest.len());
                tokens.push(Token::Atom(&rest[..end]));
                rest = &rest[end..];
                continue;
            }
        };
        tokens.extend(token);
        rest = &rest[c.len_utf8()..];
    }
    tokens
}

/// `any := all ('|' all)*`, `all := not ('&' not)*`, `not := '!' not | '(' any ')' | atom`.
struct Parser<'a, 't> {
    text: &'a str,
    tokens: &'t [Token<'a>],
    pos: usize,
}

impl<'a, 't> Parser<'a, 't> {
    fn next_is(&mut self, token: Token<'_>) -> bool {
        let found = self.tokens.get(self.pos) == Some(&token);
        if found {
            self.pos += 1;
        }
        found
    }

    fn any(&mut self) -> Result<Period, ParseError> {
        let mut periods = vec![self.all()?];
        while self.next_is(Token::Or) {
            periods.push(self.all()?);
        }
        Ok(if periods.len() == 1 { periods.pop().unwrap() } else { Period::Any(periods) })
    }

    fn all(&mut self) -> Result<Period, ParseError> {
        let mut periods = vec![self.not()?];
        while self.next_is(Token::And) {
            periods.push(self.not()?);
        }
        Ok(if periods.len() == 1 { periods.pop().unwrap() } else { Period::All(periods) })
    }

    fn not(&mut self) -> Result<Period, ParseError> {
        if self.next_is(Token::Not) {
            return Ok(Period::Not(Box::new(self.not()?)));
        }
        if self.next_is(Token::Open) {
            let period = self.any()?;
            if !self.next_is(Token::Close) {
                return Err(parse_error(self.text, "a period (a `)` is missing)"));
            }
            return Ok(period);
        }
        match self.tokens.get(self.pos) {
            Some(Token::Atom(atom)) => {
                self.pos += 1;
                parse_atom(atom)
            }
            _ => Err(parse_error(self.text, "a period (a day, some hours, a name... is missing)")),
        }
    }
}

fn parse_atom(atom: &str) -> Result<Period, ParseError> {
    if atom == "always" {
        return Ok(Period::Always);
    }
    if let Ok(day) = atom.parse::<Weekday>() {
        return Ok(Period::Weekday(day));
    }
    if let Some((from, to)) = atom.split_once("..") {
        if let (Ok(from), Ok(to)) = (from.parse(), to.parse()) {
            return Ok(Period::Hours(from, to));
        }
        if let (Ok(from), Ok(to)) = (from.parse(), to.parse()) {
            return Ok(Period::Days(from, to));
        }
        if let (Ok(from), Ok(to)) = (from.parse(), to.parse()) {
            return Ok(Period::Dates(from, to));
        }
        return Err(parse_error(atom, "a range of days (`12-20..01-05`, `2026-12-20..2027-01-05`) or hours (`20:00..06:00`)"));
    }
    if let Ok(day) = atom.parse() {
        return Ok(Period::Day(day));
    }
    if let Ok(day) = atom.parse() {
        return Ok(Period::Date(day));
    }
    let mut chars = atom.chars();
    let is_name = chars.next().is_some_and(|c| c.is_alphabetic() || c == '_') && chars.all(|c| c.is_alphanumeric() || c == '_');
    if is_name {
        return Ok(Period::Named(atom.to_owned()));
    }
    Err(parse_error(atom, "a period (a day `12-25`, a date `2026-12-25`, hours `20:00..06:00`, a day of the week, or a name)"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn period(text: &str) -> Period {
        text.parse().unwrap()
    }
    fn at(text: &str) -> DateTime {
        text.parse().unwrap()
    }

    #[test]
    fn parse_and_display() {
        for text in ["always", "12-25", "12-20..01-05", "2026-12-25", "2026-12-20..2027-01-05", "20:00..06:00", "monday", "xmas", "a & b", "a | b & c", "(a | b) & c", "!a", "!(a & b)"] {
            assert_eq!(period(text).to_string(), text, "{text}");
        }
        assert_eq!(period("a&b|c"), period("(a & b) | c"));
        assert_eq!(period(" !! a "), Period::Not(Box::new(Period::Not(Box::new(period("a"))))));
        assert!("".parse::<Period>().is_err());
        assert!("(a".parse::<Period>().is_err());
        assert!("a b".parse::<Period>().is_err());
        assert!("12-40".parse::<Period>().is_err());
        assert!("20:00..12-25".parse::<Period>().is_err());
    }

    #[test]
    fn ranges_wrap() {
        let none = Periods::new();
        let night = period("20:00..06:00");
        assert!(night.contains(at("2026-03-01 23:59"), &none));
        assert!(night.contains(at("2026-03-01 05:59:59"), &none));
        assert!(!night.contains(at("2026-03-01 06:00"), &none));
        assert!(!night.contains(at("2026-03-01 12:00"), &none));

        let holidays = period("12-20..01-05");
        assert!(holidays.contains(at("2026-12-31"), &none));
        assert!(holidays.contains(at("2027-01-05 23:00"), &none));
        assert!(!holidays.contains(at("2027-01-06"), &none));
        assert!(!holidays.contains(at("2026-07-01"), &none));
    }

    #[test]
    fn names_are_looked_up_and_cycles_stop() {
        let mut periods = Periods::new();
        periods.insert("xmas".to_owned(), period("12-24..12-25"));
        periods.insert("night".to_owned(), period("20:00..06:00"));
        periods.insert("loop".to_owned(), period("loop"));
        assert!(period("xmas & night").contains(at("2026-12-24 21:00"), &periods));
        assert!(!period("xmas & !night").contains(at("2026-12-24 21:00"), &periods));
        assert!(!period("unknown").contains(at("2026-12-24 21:00"), &periods));
        assert!(!period("loop").contains(at("2026-12-24 21:00"), &periods));
        assert_eq!(period("a & !(b | c)").names(), ["a", "b", "c"]);
    }
}
