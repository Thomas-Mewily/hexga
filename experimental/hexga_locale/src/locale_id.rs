//! [`LocaleID`]: a language and its region. [`Locales`]: the ones of the user, in order.
use super::*;

/// A language, and maybe its script and its region: `fr`, `fr-CH`, `zh-Hant-TW`.
///
/// It is read as the platforms write it: `fr_FR.UTF-8` is `fr-FR`. What isn't a locale (an empty text, `C`...) is
/// [`Self::DEFAULT`]: use [`FromStr`] to know.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocaleID {
    // Filled with 0.
    language: [u8; 3],
    script: [u8; 4],
    region: [u8; 3],
}

/// `text`, filled with 0.
const fn ascii<const N: usize>(text: &str) -> [u8; N] {
    let (bytes, mut out, mut i) = (text.as_bytes(), [0; N], 0);
    while i < bytes.len() && i < N {
        out[i] = bytes[i];
        i += 1;
    }
    out
}
fn text(ascii: &[u8]) -> &str {
    let len = ascii.iter().position(|byte| *byte == 0).unwrap_or(ascii.len());
    std::str::from_utf8(&ascii[..len]).unwrap_or_default()
}

impl LocaleID {
    /// `en-US`.
    pub const DEFAULT: Self = Self { language: ascii("en"), script: [0; 4], region: ascii("US") };
    /// Any language: with a region, for what is common to all its languages (ex: the keyboard of `und-CH`).
    const ANY: [u8; 3] = ascii("und");

    /// The language, in 2 or 3 letters: `fr`.
    pub fn language(&self) -> &str {
        text(&self.language)
    }
    /// How it is written, in 4 letters: `Hant`. Most languages have only one, and don't say it.
    pub fn script(&self) -> Option<&str> {
        Some(text(&self.script)).filter(|script| !script.is_empty())
    }
    /// The country, in 2 letters or 3 digits: `CH`.
    pub fn region(&self) -> Option<&str> {
        Some(text(&self.region)).filter(|region| !region.is_empty())
    }
    /// The locale of the system, [`Self::DEFAULT`] if it doesn't say.
    pub fn system() -> Self {
        Native.locale().as_deref().map_or(Self::DEFAULT, Self::from)
    }

    /// Where to look for it, the most precise first: `fr-CH`, `und-CH` (any language of the region), `fr`.
    pub(crate) fn fallbacks(self) -> impl Iterator<Item = Self> {
        let (script, region) = ([0; 4], [0; 3]);
        let mut all = [self, Self { script, ..self }, Self { language: Self::ANY, script, ..self }, Self { region, ..self }, Self { script, region, ..self }].map(Some);
        for i in 0..all.len() {
            // Not twice, and never any language of any region.
            if all[..i].contains(&all[i]) || all[i].is_some_and(|id| id.language == Self::ANY && id.region == region) {
                all[i] = None;
            }
        }
        all.into_iter().flatten()
    }
}
impl Default for LocaleID {
    fn default() -> Self {
        Self::DEFAULT
    }
}
impl Display for LocaleID {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str(self.language())?;
        for part in [self.script(), self.region()].into_iter().flatten() {
            write!(f, "-{part}")?;
        }
        Ok(())
    }
}
impl Debug for LocaleID {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{self}")
    }
}

/// The text isn't a locale: see [`LocaleID`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocaleParseError;
impl Display for LocaleParseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str("not a locale, like `fr` or `fr-CH`")
    }
}
impl std::error::Error for LocaleParseError {}

impl FromStr for LocaleID {
    type Err = LocaleParseError;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // `fr_FR.UTF-8@euro`
        let tag = text.trim().split(['.', '@']).next().unwrap_or_default();
        let mut parts = tag.split(['-', '_']);
        let is = |part: &str, len: std::ops::RangeInclusive<usize>| len.contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_alphabetic());
        let language = parts.next().filter(|part| is(part, 2..=3)).ok_or(LocaleParseError)?;
        let mut id = Self { language: ascii(&language.to_ascii_lowercase()), script: [0; 4], region: [0; 3] };
        // The other parts (a dialect...) are ignored.
        for part in parts {
            if is(part, 4..=4) && id.script().is_none() && id.region().is_none() {
                id.script = ascii(part);
                id.script.make_ascii_lowercase();
                id.script[0].make_ascii_uppercase();
            } else if (is(part, 2..=2) || (part.len() == 3 && part.bytes().all(|byte| byte.is_ascii_digit()))) && id.region().is_none() {
                id.region = ascii(&part.to_ascii_uppercase());
            }
        }
        Ok(id)
    }
}
impl From<&str> for LocaleID {
    fn from(text: &str) -> Self {
        text.parse().unwrap_or_default()
    }
}
impl From<String> for LocaleID {
    fn from(text: String) -> Self {
        text.as_str().into()
    }
}
impl Serialize for LocaleID {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}
impl<'de> Deserialize<'de> for LocaleID {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(Self::from)
    }
}
impl Load for LocaleID {}
impl Save for LocaleID {}

/// The locales of the user, the preferred one first: always between `1` and [`Self::MAX`], each one once.
///
/// Made from one or many of them: the ones after [`Self::MAX`] are dropped, and none is [`LocaleID::DEFAULT`]. To be kept in
/// the settings of the app, as a list (`["fr-FR", "ja"]`).
#[derive(Clone, PartialEq, Debug)]
pub struct Locales {
    ids: ArrayVec<LocaleID, { Self::MAX }>,
}
impl Locales {
    pub const MAX: usize = 4;

    /// The preferred one.
    pub fn primary(&self) -> LocaleID {
        self.ids[0]
    }
}
impl Default for Locales {
    fn default() -> Self {
        LocaleID::DEFAULT.into()
    }
}
impl<T: Into<LocaleID>> FromIterator<T> for Locales {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut ids: ArrayVec<LocaleID, { Self::MAX }> = ArrayVec::new();
        for id in iter.into_iter().map(Into::into) {
            if !ids.is_full() && !ids.iter().any(|other| *other == id) {
                ids.push(id);
            }
        }
        if ids.is_empty() {
            ids.push(LocaleID::DEFAULT);
        }
        Self { ids }
    }
}
impl Deref for Locales {
    type Target = [LocaleID];
    fn deref(&self) -> &Self::Target {
        &self.ids
    }
}
impl From<LocaleID> for Locales {
    fn from(id: LocaleID) -> Self {
        Self::from_iter([id])
    }
}
impl From<&str> for Locales {
    fn from(id: &str) -> Self {
        Self::from_iter([id])
    }
}
impl<T: Into<LocaleID>, const N: usize> From<[T; N]> for Locales {
    fn from(ids: [T; N]) -> Self {
        Self::from_iter(ids)
    }
}
impl<T: Into<LocaleID>> From<Vec<T>> for Locales {
    fn from(ids: Vec<T>) -> Self {
        Self::from_iter(ids)
    }
}
impl Serialize for Locales {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.iter())
    }
}
impl<'de> Deserialize<'de> for Locales {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Vec::<LocaleID>::deserialize(deserializer).map(Self::from)
    }
}
impl Load for Locales {}
impl Save for Locales {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_locale_is_read_as_the_platforms_write_it() {
        for (text, tag) in [("fr", "fr"), ("FR_fr", "fr-FR"), ("fr_BE.UTF-8", "fr-BE"), ("de_DE@euro", "de-DE"), ("ZH-hant-tw", "zh-Hant-TW"), ("es-419", "es-419"), ("ca-valencia", "ca")] {
            assert_eq!(LocaleID::from(text).to_string(), tag);
        }
        for text in ["", "C", "POSIX", "12", "é"] {
            assert_eq!(text.parse::<LocaleID>(), Err(LocaleParseError));
            assert_eq!(LocaleID::from(text), LocaleID::DEFAULT);
        }
    }

    #[test]
    fn there_are_1_to_4_locales() {
        assert_eq!(*Locales::from(Vec::<&str>::new()), [LocaleID::DEFAULT]);
        assert_eq!(*Locales::from(["fr", "ja", "fr"]), ["fr", "ja"].map(LocaleID::from));
        assert_eq!(Locales::from(["fr", "ja", "de", "es", "it"]).len(), 4);
    }

    #[test]
    fn the_most_precise_is_first() {
        let tags = |id: &str| LocaleID::from(id).fallbacks().map(|id| id.to_string()).collect::<Vec<_>>();
        assert_eq!(tags("sr-Latn-RS"), ["sr-Latn-RS", "sr-RS", "und-RS", "sr-Latn", "sr"]);
        assert_eq!(tags("fr-CH"), ["fr-CH", "und-CH", "fr"]);
        assert_eq!(tags("fr"), ["fr"]);
    }
}
