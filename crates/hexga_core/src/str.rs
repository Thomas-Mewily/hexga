//! The `str` module of the std, and [`CharStr`].
use super::*;

re_export_items_from_std_or_core!(str);

pub mod prelude {
    pub use super::CharStr;
    pub use super::traits::*;
}
pub mod traits {
    pub use super::ToCharStr;
}

/// A [`char`] as a [`str`], without allocating: it stores its UTF-8 bytes.
///
/// ```
/// use hexga_core::prelude::*;
///
/// let text = 'é'.to_char_str();
/// assert_eq!(&*text, "é");
/// assert_eq!(text.as_char(), 'é');
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CharStr {
    /// The unused bytes are zeros.
    utf8: [u8; char::MAX_LEN_UTF8],
    len: u8,
}

impl CharStr {
    pub const fn new(char: char) -> Self {
        let mut utf8 = [0; char::MAX_LEN_UTF8];
        char.encode_utf8(&mut utf8);
        Self { utf8, len: char.len_utf8() as u8 }
    }
    pub fn as_str(&self) -> &str {
        // Safety: `utf8[..len]` was written by `char::encode_utf8`, and is never modified.
        unsafe { core::str::from_utf8_unchecked(&self.utf8[..self.len as usize]) }
    }
    pub fn as_char(&self) -> char {
        self.as_str().chars().next().expect("always one char")
    }
}

/// Converts to a [`CharStr`].
pub trait ToCharStr {
    /// The char as a [`str`], without allocating.
    fn to_char_str(&self) -> CharStr;
}
impl ToCharStr for char {
    fn to_char_str(&self) -> CharStr {
        CharStr::new(*self)
    }
}

impl From<char> for CharStr {
    fn from(value: char) -> Self {
        Self::new(value)
    }
}
impl From<CharStr> for char {
    fn from(value: CharStr) -> Self {
        value.as_char()
    }
}
impl Deref for CharStr {
    type Target = str;
    fn deref(&self) -> &Self::Target {
        self.as_str()
    }
}
impl AsRef<str> for CharStr {
    fn as_ref(&self) -> &str {
        self
    }
}
impl core::borrow::Borrow<str> for CharStr {
    fn borrow(&self) -> &str {
        self
    }
}
// The same hash as its `str`, needed by `Borrow<str>`.
impl Hash for CharStr {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state)
    }
}
impl core::fmt::Debug for CharStr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Debug::fmt(self.as_str(), f)
    }
}
impl core::fmt::Display for CharStr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(self.as_str(), f)
    }
}
