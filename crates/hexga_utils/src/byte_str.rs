use super::*;
use std::{
    fmt::Display, io::Read, ops::{
        Index, IndexMut, Range, RangeFrom, RangeFull, RangeInclusive, RangeTo, RangeToInclusive,
    },
};

/// A byte slice that maybe an str. Try do Debug/Display it as str by default
#[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct ByteStr(pub [u8]);

impl From<&ByteStr> for Vec<u8>
{
    fn from(value: &ByteStr) -> Self {
        value.as_bytes().into()
    }
}

impl ByteStr {
    pub fn as_bytes(&self) -> &[u8] {
        &**self
    }
    pub fn as_mut_bytes(&mut self) -> &mut [u8] {
        &mut **self
    }
    pub fn as_str(&self) -> Option<&str> {
        str::from_utf8(self).ok()
    }
}

impl Default for &ByteStr {
    fn default() -> Self {
        ByteStr::from_ref(&[])
    }
}
impl Default for &mut ByteStr {
    fn default() -> Self {
        ByteStr::from_mut(&mut [])
    }
}

impl ByteStr {
    pub fn from_ref(slice: &[u8]) -> &Self {
        <&ByteStr>::from(slice)
    }
    pub fn from_mut(slice: &mut [u8]) -> &mut Self {
        <&mut ByteStr>::from(slice)
    }
}
impl From<&str> for &ByteStr {
    fn from(value: &str) -> Self {
        Self::from(value.as_bytes())
    }
}
impl From<&[u8]> for &ByteStr {
    fn from(value: &[u8]) -> Self {
        unsafe { std::mem::transmute(value) }
    }
}
impl From<&mut [u8]> for &mut ByteStr {
    fn from(value: &mut [u8]) -> Self {
        unsafe { std::mem::transmute(value) }
    }
}
impl<T: AsRef<[u8]>> PartialEq<T> for ByteStr {
    fn eq(&self, other: &T) -> bool {
        self.0 == *other.as_ref()
    }
}
// On `ByteStr` (not only `&ByteStr`), so wrappers like `Interned<ByteStr>` can use it.
// `&ByteStr` still get it with the blanket impl for references.
impl Debug for ByteStr {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        if self.len() == 0 {
            return Ok(());
        }
        match str::from_utf8(&self.0) {
            //Ok(str) => Display::fmt(&str.escape_default(), f),
            Ok(str) => Display::fmt(str, f),
            Err(_byte) => Debug::fmt(&self.0, f),
        }
    }
}
impl Display for ByteStr {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        Debug::fmt(self, f)
    }
}
impl Deref for ByteStr {
    type Target = [u8];
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for ByteStr {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<Idx> Index<Idx> for ByteStr where [u8]: Index<Idx> {
    type Output = <[u8] as Index<Idx>>::Output;

    fn index(&self, index: Idx) -> &Self::Output {
        self.0.index(index)
    }
}

impl<Idx> IndexMut<Idx> for ByteStr where [u8]: IndexMut<Idx> {
    fn index_mut(&mut self, index: Idx) -> &mut Self::Output {
        self.0.index_mut(index)
    }
}


// Allow comparing &[u8] with &ByteStr
impl PartialEq<ByteStr> for [u8] {
    fn eq(&self, other: &ByteStr) -> bool {
        self == &other.0
    }
}

impl PartialEq<[u8]> for ByteStr {
    fn eq(&self, other: &[u8]) -> bool {
        &self.0 == other
    }
}

// Also handle references
impl PartialEq<&ByteStr> for [u8] {
    fn eq(&self, other: &&ByteStr) -> bool {
        self == &other.0
    }
}

impl PartialEq<[u8]> for &ByteStr {
    fn eq(&self, other: &[u8]) -> bool {
        &self.0 == other
    }
}

impl PartialEq<&ByteStr> for ByteStr {
    fn eq(&self, other: &&ByteStr) -> bool {
        &self.0 == &other.0
    }
}

impl PartialEq<ByteStr> for &ByteStr {
    fn eq(&self, other: &ByteStr) -> bool {
        &self.0 == &other.0
    }
}

// Compare ByteStr with &str
impl PartialEq<str> for ByteStr {
    fn eq(&self, other: &str) -> bool {
        &self.0 == other.as_bytes()
    }
}

impl PartialEq<ByteStr> for str {
    fn eq(&self, other: &ByteStr) -> bool {
        self.as_bytes() == &other.0
    }
}

impl PartialEq<&ByteStr> for str {
    fn eq(&self, other: &&ByteStr) -> bool {
        self.as_bytes() == &other.0
    }
}

impl PartialEq<ByteStr> for String {
    fn eq(&self, other: &ByteStr) -> bool {
        self.as_bytes() == &other.0
    }
}
