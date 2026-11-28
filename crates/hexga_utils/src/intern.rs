use super::*;
use std::ptr::NonNull;
use std::{
    collections::HashMap,
    sync::{
        LazyLock, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard,
        atomic::{AtomicUsize, Ordering as AtomicOrdering},
    },
};

pub mod prelude
{
    pub use super::traits::*;
    pub use super::{InternedBytes, InternedStr, InternedByteStr};
}

pub mod traits
{
    pub use super::Intern;
}

/// Intern a value: equal values share the same memory, and compare / hash in O(1).
///
/// ```
/// use hexga_utils::prelude::*;
///
/// let a = "hello".intern();
/// let b = String::from("hello").intern();
/// assert_eq!(a, b);
///
/// let bytes = b"hello".intern();
/// assert_eq!(&*bytes, b"hello");
/// ```
pub trait Intern
{
    type Interned;
    fn intern(&self) -> Self::Interned;
}
impl Intern for str
{
    type Interned = InternedStr;
    fn intern(&self) -> Self::Interned { InternedStr::from(self) }
}
impl Intern for [u8]
{
    type Interned = InternedBytes;
    fn intern(&self) -> Self::Interned { InternedBytes::from(self) }
}


/// The interned bytes (like [str] and [u8]), with their reference count.
///
/// Private: removing an entry while an [`InternedBytes`] still point to it would be a use after free.
static INTERNER: RwLock<LazyLock<Interner>> = RwLock::new(LazyLock::new(Interner::default));

#[derive(Debug, Default)]
struct Interner
{
    /// The keys are never mutated, so their heap buffer never move: [`InternedBytes`] can point to it.
    values: HashMap<Vec<u8>, AtomicUsize>
}

/// The counts are atomic, so the interner is always valid, even after a panic while it was locked.
fn read_interner() -> RwLockReadGuard<'static, LazyLock<Interner>> { INTERNER.read().unwrap_or_else(PoisonError::into_inner) }
fn write_interner() -> RwLockWriteGuard<'static, LazyLock<Interner>> { INTERNER.write().unwrap_or_else(PoisonError::into_inner) }

/// Equality and hash compare the pointer: the same bytes are always interned at the same place.
#[derive(PartialEq, Eq, Hash)]
pub struct InternedBytes
{
    id: NonNull<[u8]>,
}

// The bytes are immutable, and kept alive by the reference count as long as an `InternedBytes` point to them.
unsafe impl Send for InternedBytes {}
unsafe impl Sync for InternedBytes {}

#[derive(PartialEq, Eq, Hash, Clone, Default)]
pub struct InternedByteStr
{
    bytes: InternedBytes,
}

#[derive(PartialEq, Eq, Hash, Clone, Default)]
pub struct InternedStr
{
    bytes: InternedBytes,
}

impl Default for InternedBytes
{
    fn default() -> Self { Self::from(<&[u8]>::default()) }
}


impl From<char> for InternedStr
{
    fn from(value: char) -> Self {
        let mut buf = [0u8; char::MAX_LEN_UTF8];
        Self::from(&*value.encode_utf8(&mut buf))
    }
}
impl From<&str> for InternedStr
{
    fn from(value: &str) -> Self {
        Self { bytes: InternedBytes::from(value.as_bytes()) }
    }
}
impl From<String> for InternedStr
{
    fn from(value: String) -> Self {
        Self { bytes: InternedBytes::from(value.as_bytes()) }
    }
}

impl From<char> for InternedByteStr
{
    fn from(value: char) -> Self {
        Self::from(InternedStr::from(value))
    }
}
impl From<&str> for InternedByteStr
{
    fn from(value: &str) -> Self {
        Self { bytes: InternedBytes::from(value.as_bytes()) }
    }
}
impl From<String> for InternedByteStr
{
    fn from(value: String) -> Self {
        Self { bytes: InternedBytes::from(value.as_bytes()) }
    }
}
impl From<&[u8]> for InternedByteStr
{
    fn from(value: &[u8]) -> Self {
        Self { bytes: InternedBytes::from(value) }
    }
}
impl From<Vec<u8>> for InternedByteStr
{
    fn from(value: Vec<u8>) -> Self {
        Self { bytes: InternedBytes::from(value) }
    }
}
impl From<InternedBytes> for InternedByteStr
{
    fn from(value: InternedBytes) -> Self {
        Self { bytes: InternedBytes::from(value) }
    }
}
impl From<InternedStr> for InternedByteStr
{
    fn from(value: InternedStr) -> Self {
        Self { bytes: value.bytes }
    }
}

impl From<char> for InternedBytes
{
    fn from(value: char) -> Self {
        Self::from(InternedByteStr::from(value))
    }
}
impl From<String> for InternedBytes
{
    fn from(value: String) -> Self {
        Self::from(InternedByteStr::from(value))
    }
}
impl From<InternedByteStr> for InternedBytes
{
    fn from(value: InternedByteStr) -> Self {
        value.bytes
    }
}
impl From<InternedStr> for InternedBytes
{
    fn from(value: InternedStr) -> Self {
        value.bytes
    }
}

fn from_bytes<T>(k: T) -> InternedBytes where T: AsRef<[u8]> + Into<Vec<u8>>
{
    // Already interned: only increment the count, under the read lock
    if let Some((key, count)) = read_interner().values.get_key_value(k.as_ref())
    {
        count.fetch_add(1, AtomicOrdering::Relaxed);
        return InternedBytes { id: NonNull::from(key.as_slice()) };
    }

    let mut interner = write_interner();
    // Double-check in case another thread inserted it while we were waiting
    if let Some((key, count)) = interner.values.get_key_value(k.as_ref())
    {
        count.fetch_add(1, AtomicOrdering::Relaxed);
        return InternedBytes { id: NonNull::from(key.as_slice()) };
    }

    // Moving the key into the map don't move its heap buffer
    let key: Vec<u8> = k.into();
    let id = NonNull::from(key.as_slice());
    interner.values.insert(key, AtomicUsize::new(1));
    InternedBytes { id }
}

impl From<&[u8]> for InternedBytes
{
    fn from(k: &[u8]) -> Self {
        from_bytes(k)
    }
}
impl From<Vec<u8>> for InternedBytes
{
    fn from(k: Vec<u8>) -> Self {
        from_bytes(k)
    }
}

impl Deref for InternedBytes
{
    type Target=[u8];

    fn deref(&self) -> &Self::Target {
        unsafe { self.id.as_ref() }
    }
}
impl Deref for InternedStr
{
    type Target=str;

    fn deref(&self) -> &Self::Target {
        unsafe { std::str::from_utf8_unchecked(self.bytes.deref()) }
    }
}
impl Deref for InternedByteStr
{
    type Target=ByteStr;

    fn deref(&self) -> &Self::Target {
        ByteStr::from_ref(self.bytes.as_ref())
    }
}

impl PartialOrd for InternedBytes
{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { self.deref().partial_cmp(other.deref()) }
}
impl PartialOrd for InternedStr
{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { self.deref().partial_cmp(other.deref()) }
}
impl PartialOrd for InternedByteStr
{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { self.deref().partial_cmp(other.deref()) }
}

impl Ord for InternedBytes
{
    fn cmp(&self, other: &Self) -> Ordering { self.deref().cmp(other.deref()) }
}
impl Ord for InternedStr
{
    fn cmp(&self, other: &Self) -> Ordering { self.deref().cmp(other.deref()) }
}
impl Ord for InternedByteStr
{
    fn cmp(&self, other: &Self) -> Ordering { self.deref().cmp(other.deref()) }
}

impl<Idx> Index<Idx> for InternedBytes where [u8] : Index<Idx>
{
    type Output = <[u8] as Index<Idx>>::Output;
    fn index(&self, index: Idx) -> &Self::Output {
        self.deref().index(index)
    }
}
impl<Idx> Index<Idx> for InternedByteStr where [u8] : Index<Idx>
{
    type Output = <[u8] as Index<Idx>>::Output;
    fn index(&self, index: Idx) -> &Self::Output {
        self.deref().index(index)
    }
}
impl<Idx> Index<Idx> for InternedStr where str : Index<Idx>
{
    type Output = <str as Index<Idx>>::Output;
    fn index(&self, index: Idx) -> &Self::Output {
        self.deref().index(index)
    }
}

impl Debug for InternedBytes
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult { Debug::fmt(self.deref(), f) }
}
impl Display for InternedBytes
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult { Debug::fmt(self.deref(), f) }
}
impl Debug for InternedStr
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult { Debug::fmt(self.deref(), f) }
}
impl Display for InternedStr
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult { Display::fmt(self.deref(), f) }
}
impl Debug for InternedByteStr
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult { Debug::fmt(&self.deref(), f) }
}
impl Display for InternedByteStr
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult { Display::fmt(&self.deref(), f) }
}

impl Clone for InternedBytes
{
    fn clone(&self) -> Self
    {
        // The entry exist: `self` keep it alive
        read_interner().values[self.deref()].fetch_add(1, AtomicOrdering::Relaxed);
        InternedBytes { id: self.id }
    }
}

impl Drop for InternedBytes
{
    fn drop(&mut self)
    {
        // Not the last one: only decrement, under the read lock.
        // Never decrement to 0 here: another thread could intern it again before it is removed.
        {
            let interner = read_interner();
            let count = &interner.values[&**self];
            let mut current = count.load(AtomicOrdering::Relaxed);
            while current > 1
            {
                match count.compare_exchange_weak(current, current - 1, AtomicOrdering::Relaxed, AtomicOrdering::Relaxed)
                {
                    Ok(_) => return,
                    Err(actual) => current = actual,
                }
            }
        }

        // Maybe the last one: decrement and remove under the write lock,
        // so no other thread can intern or clone it in between.
        let mut interner = write_interner();
        let key: &[u8] = &**self;
        if interner.values[key].fetch_sub(1, AtomicOrdering::Relaxed) == 1
        {
            interner.values.remove(key);
        }
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    fn count(bytes: &[u8]) -> Option<usize> { read_interner().values.get(bytes).map(|count| count.load(AtomicOrdering::Relaxed)) }

    #[test]
    fn intern()
    {
        let a = InternedStr::from("hexga_intern_test");
        let b = InternedStr::from(String::from("hexga_intern_test"));
        assert_eq!(a, b);
        assert_eq!(&*a, "hexga_intern_test");
        assert_eq!(count(b"hexga_intern_test"), Some(2));

        let c = a.clone();
        assert_eq!(count(b"hexga_intern_test"), Some(3));

        drop((a, b, c));
        assert_eq!(count(b"hexga_intern_test"), None, "removed once not used anymore");
    }

    #[test]
    fn send_sync()
    {
        fn is_send_sync<T: Send + Sync>() {}
        is_send_sync::<InternedBytes>();
        is_send_sync::<InternedStr>();
        is_send_sync::<InternedByteStr>();

        let text = InternedStr::from("hexga_intern_send");
        assert_eq!(std::thread::spawn(move || text.len()).join().unwrap(), 17);
    }

    #[test]
    fn intern_and_drop_from_many_threads()
    {
        let threads: Vec<_> = (0..8)
            .map(|_| {
                std::thread::spawn(|| {
                    for _ in 0..10_000
                    {
                        let a = InternedBytes::from(b"hexga_intern_race".as_slice());
                        let b = a.clone();
                        drop(a);
                        drop(b);
                    }
                })
            })
            .collect();
        for thread in threads
        {
            thread.join().unwrap();
        }
        assert_eq!(count(b"hexga_intern_race"), None);
    }
}
