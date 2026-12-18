use super::*;
use std::marker::PhantomData;
use std::ptr::NonNull;
use crate::singleton::SingletonLazyRw;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::{
    collections::HashMap,
    sync::atomic::{AtomicUsize, Ordering as AtomicOrdering},
};

pub mod prelude
{
    pub use super::traits::*;
    pub use super::{Interned, InternedByteStr, InternedBytes, InternedOsStr, InternedPath, InternedStr};
}

pub mod traits
{
    pub use super::Intern;
}

pub type InternedBytes = Interned<[u8]>;
pub type InternedStr = Interned<str>;
pub type InternedByteStr = Interned<ByteStr>;
pub type InternedOsStr = Interned<OsStr>;
/// The order compare the components of the paths: it is consistent with the equality only for normalized paths.
pub type InternedPath = Interned<Path>;

/// A type that can be interned: its bytes are interned.
///
/// # Safety
///
/// [`Internable::from_interned_bytes`] must return a valid value for any bytes returned by [`Internable::as_interned_bytes`].
pub unsafe trait Internable
{
    fn as_interned_bytes(&self) -> &[u8];

    /// # Safety
    ///
    /// `bytes` must come from [`Internable::as_interned_bytes`] of a value of the same type.
    unsafe fn from_interned_bytes(bytes: &[u8]) -> &Self;
}
unsafe impl Internable for [u8]
{
    fn as_interned_bytes(&self) -> &[u8] { self }
    unsafe fn from_interned_bytes(bytes: &[u8]) -> &Self { bytes }
}
unsafe impl Internable for str
{
    fn as_interned_bytes(&self) -> &[u8] { self.as_bytes() }
    unsafe fn from_interned_bytes(bytes: &[u8]) -> &Self { unsafe { std::str::from_utf8_unchecked(bytes) } }
}
unsafe impl Internable for ByteStr
{
    fn as_interned_bytes(&self) -> &[u8] { self.as_bytes() }
    unsafe fn from_interned_bytes(bytes: &[u8]) -> &Self { ByteStr::from_ref(bytes) }
}
// The interned bytes never leave the process, as required by `OsStr::from_encoded_bytes_unchecked`.
unsafe impl Internable for OsStr
{
    fn as_interned_bytes(&self) -> &[u8] { self.as_encoded_bytes() }
    unsafe fn from_interned_bytes(bytes: &[u8]) -> &Self { unsafe { OsStr::from_encoded_bytes_unchecked(bytes) } }
}
unsafe impl Internable for Path
{
    fn as_interned_bytes(&self) -> &[u8] { self.as_os_str().as_encoded_bytes() }
    unsafe fn from_interned_bytes(bytes: &[u8]) -> &Self { Path::new(unsafe { OsStr::from_interned_bytes(bytes) }) }
}

/// Intern a value: equal values share the same memory, and compare / hash in O(1).
///
/// ```
/// use hexga_core::intern::prelude::*;
///
/// let a = "hello".intern();
/// let b = String::from("hello").intern();
/// assert_eq!(a, b);
///
/// let bytes = b"hello".intern();
/// assert_eq!(&*bytes, b"hello");
/// ```
pub trait Intern: Internable
{
    fn intern(&self) -> Interned<Self>;
}
impl<T> Intern for T
where
    T: ?Sized + Internable,
{
    fn intern(&self) -> Interned<Self> { Interned::from(self) }
}


/// The interned bytes, with their reference count.
///
/// Private: removing an entry while an [`Interned`] still point to it would be a use after free.
///
/// An entry is only removed under the write lock, when its count goes from 1 to 0: an [`Interned`] keeps its count above 0, so
/// it can change it without the lock.
static INTERNER: SingletonLazyRw<Interner> = SingletonLazyRw::default();

#[derive(Debug, Default)]
struct Interner
{
    /// The keys are never mutated, so their heap buffer never move: [`Interned`] can point to it. The same for the boxed count.
    values: HashMap<Vec<u8>, Box<AtomicUsize>>,
}

/// The counts are atomic: the interner is never left in an invalid state while it is locked.
fn read_interner() -> impl Deref<Target = Interner> { INTERNER.get() }
fn write_interner() -> impl DerefMut<Target = Interner> { INTERNER.get_mut() }

/// An interned value (see [`Intern::intern`]): equal values share the same memory.
///
/// Equality and hash compare the pointer (the same bytes are always interned at the same place),
/// order compare the values.
///
/// The interning is done on the bytes: the [`InternedStr`], [`InternedBytes`] and [`InternedByteStr`]
/// of the same bytes share the same memory, and can be converted into each other for free.
pub struct Interned<T: ?Sized>
{
    /// Point to the key of the interner.
    id: NonNull<[u8]>,
    /// Point to the reference count of the key: cloning and dropping it don't need to look for it in the interner.
    count: NonNull<AtomicUsize>,
    phantom: PhantomData<T>,
}

// The bytes are immutable, and kept alive by the reference count as long as an `Interned` point to them.
unsafe impl<T: ?Sized + Sync> Send for Interned<T> {}
unsafe impl<T: ?Sized + Sync> Sync for Interned<T> {}

impl<T: ?Sized> Interned<T>
{
    /// The interned bytes.
    pub fn as_bytes(&self) -> &[u8] { unsafe { self.id.as_ref() } }

    /// # Safety
    ///
    /// `bytes` must be a valid `T` (see [`Internable::from_interned_bytes`]).
    unsafe fn from_bytes<B>(bytes: B) -> Self
    where
        B: AsRef<[u8]> + Into<Vec<u8>>,
    {
        // Already interned: only increment the count, under the read lock
        if let Some((key, count)) = read_interner().values.get_key_value(bytes.as_ref())
        {
            count.fetch_add(1, AtomicOrdering::Relaxed);
            return Self::new(NonNull::from(key.as_slice()), NonNull::from(&**count));
        }

        let mut interner = write_interner();
        // Double-check in case another thread inserted it while we were waiting
        if let Some((key, count)) = interner.values.get_key_value(bytes.as_ref())
        {
            count.fetch_add(1, AtomicOrdering::Relaxed);
            return Self::new(NonNull::from(key.as_slice()), NonNull::from(&**count));
        }

        // Moving the key and the box into the map don't move their heap buffer
        let key: Vec<u8> = bytes.into();
        let count = Box::new(AtomicUsize::new(1));
        let this = Self::new(NonNull::from(key.as_slice()), NonNull::from(&*count));
        interner.values.insert(key, count);
        this
    }

    /// `id` must point to a key of the interner and `count` to its count, which was already incremented.
    fn new(id: NonNull<[u8]>, count: NonNull<AtomicUsize>) -> Self { Self { id, count, phantom: PhantomData } }

    /// The reference count: alive as long as `self` is.
    fn count(&self) -> &AtomicUsize { unsafe { self.count.as_ref() } }

    /// Change the type, without changing the bytes or the reference count.
    ///
    /// # Safety
    ///
    /// The bytes must be a valid `U` (see [`Internable::from_interned_bytes`]).
    unsafe fn cast<U: ?Sized>(self) -> Interned<U>
    {
        let (id, count) = (self.id, self.count);
        std::mem::forget(self);
        Interned::new(id, count)
    }
}

impl<T> From<&T> for Interned<T>
where
    T: ?Sized + Internable,
{
    fn from(value: &T) -> Self { unsafe { Self::from_bytes(value.as_interned_bytes()) } }
}

impl From<char> for Interned<str>
{
    fn from(value: char) -> Self
    {
        let mut buf = [0u8; char::MAX_LEN_UTF8];
        Self::from(&*value.encode_utf8(&mut buf))
    }
}
impl From<String> for Interned<str>
{
    fn from(value: String) -> Self { unsafe { Self::from_bytes(value.into_bytes()) } }
}

impl From<char> for Interned<[u8]>
{
    fn from(value: char) -> Self { Interned::<str>::from(value).into() }
}
impl From<String> for Interned<[u8]>
{
    fn from(value: String) -> Self { unsafe { Self::from_bytes(value.into_bytes()) } }
}
impl From<Vec<u8>> for Interned<[u8]>
{
    fn from(value: Vec<u8>) -> Self { unsafe { Self::from_bytes(value) } }
}

impl From<char> for Interned<ByteStr>
{
    fn from(value: char) -> Self { Interned::<str>::from(value).into() }
}
impl From<&str> for Interned<ByteStr>
{
    fn from(value: &str) -> Self { unsafe { Self::from_bytes(value.as_bytes()) } }
}
impl From<String> for Interned<ByteStr>
{
    fn from(value: String) -> Self { unsafe { Self::from_bytes(value.into_bytes()) } }
}
impl From<&[u8]> for Interned<ByteStr>
{
    fn from(value: &[u8]) -> Self { unsafe { Self::from_bytes(value) } }
}
impl From<Vec<u8>> for Interned<ByteStr>
{
    fn from(value: Vec<u8>) -> Self { unsafe { Self::from_bytes(value) } }
}

// Other views of the same interned bytes: free (same memory, same reference count)
impl From<Interned<str>> for Interned<[u8]>
{
    fn from(value: Interned<str>) -> Self { unsafe { value.cast() } }
}
impl From<Interned<str>> for Interned<ByteStr>
{
    fn from(value: Interned<str>) -> Self { unsafe { value.cast() } }
}
impl From<Interned<[u8]>> for Interned<ByteStr>
{
    fn from(value: Interned<[u8]>) -> Self { unsafe { value.cast() } }
}
impl From<Interned<ByteStr>> for Interned<[u8]>
{
    fn from(value: Interned<ByteStr>) -> Self { unsafe { value.cast() } }
}

impl From<OsString> for Interned<OsStr>
{
    fn from(value: OsString) -> Self { unsafe { Self::from_bytes(value.into_encoded_bytes()) } }
}
impl From<PathBuf> for Interned<Path>
{
    fn from(value: PathBuf) -> Self { unsafe { Self::from_bytes(value.into_os_string().into_encoded_bytes()) } }
}
// UTF-8 is a valid encoding of `OsStr` / `Path`
impl From<Interned<str>> for Interned<OsStr>
{
    fn from(value: Interned<str>) -> Self { unsafe { value.cast() } }
}
impl From<Interned<str>> for Interned<Path>
{
    fn from(value: Interned<str>) -> Self { unsafe { value.cast() } }
}
impl From<Interned<OsStr>> for Interned<Path>
{
    fn from(value: Interned<OsStr>) -> Self { unsafe { value.cast() } }
}
impl From<Interned<Path>> for Interned<OsStr>
{
    fn from(value: Interned<Path>) -> Self { unsafe { value.cast() } }
}

impl Default for Interned<[u8]>
{
    fn default() -> Self { Self::from(<&[u8]>::default()) }
}
impl Default for Interned<str>
{
    fn default() -> Self { Self::from("") }
}
impl Default for Interned<ByteStr>
{
    fn default() -> Self { Self::from(<&ByteStr>::default()) }
}
impl Default for Interned<OsStr>
{
    fn default() -> Self { Self::from(OsStr::new("")) }
}
impl Default for Interned<Path>
{
    fn default() -> Self { Self::from(Path::new("")) }
}

impl<T> Deref for Interned<T>
where
    T: ?Sized + Internable,
{
    type Target = T;

    fn deref(&self) -> &Self::Target { unsafe { T::from_interned_bytes(self.as_bytes()) } }
}
impl<T> AsRef<T> for Interned<T>
where
    T: ?Sized + Internable,
{
    fn as_ref(&self) -> &T { self.deref() }
}

impl<T: ?Sized> PartialEq for Interned<T>
{
    fn eq(&self, other: &Self) -> bool { std::ptr::eq(self.id.as_ptr(), other.id.as_ptr()) }
}
impl<T: ?Sized> Eq for Interned<T> {}
impl<T: ?Sized> Hash for Interned<T>
{
    fn hash<H: Hasher>(&self, state: &mut H) { self.id.hash(state); }
}

impl<T> PartialOrd for Interned<T>
where
    T: ?Sized + Internable + PartialOrd,
{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { self.deref().partial_cmp(other.deref()) }
}
impl<T> Ord for Interned<T>
where
    T: ?Sized + Internable + Ord,
{
    fn cmp(&self, other: &Self) -> Ordering { self.deref().cmp(other.deref()) }
}

impl<T, Idx> Index<Idx> for Interned<T>
where
    T: ?Sized + Internable + Index<Idx>,
{
    type Output = T::Output;
    fn index(&self, index: Idx) -> &Self::Output { self.deref().index(index) }
}

impl<T> Debug for Interned<T>
where
    T: ?Sized + Internable + Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult { Debug::fmt(self.deref(), f) }
}
impl<T> Display for Interned<T>
where
    T: ?Sized + Internable + Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult { Display::fmt(self.deref(), f) }
}

impl<T: ?Sized> Clone for Interned<T>
{
    fn clone(&self) -> Self
    {
        // The entry exist: `self` keep it alive. No lock: only a count going from 1 to 0 removes it.
        self.count().fetch_add(1, AtomicOrdering::Relaxed);
        Self::new(self.id, self.count)
    }
}

/// Cloning it only increment its reference count, without lock.
impl<T: ?Sized> CloneHandle for Interned<T> {}

impl<T: ?Sized> Drop for Interned<T>
{
    fn drop(&mut self)
    {
        // Not the last one: only decrement, without lock.
        // Never decrement to 0 here: another thread could intern it again before it is removed.
        // Release: what this thread did with the bytes happens before their removal (the acquire below).
        let count = self.count();
        let mut current = count.load(AtomicOrdering::Relaxed);
        while current > 1
        {
            match count.compare_exchange_weak(current, current - 1, AtomicOrdering::Release, AtomicOrdering::Relaxed)
            {
                Ok(_) => return,
                Err(actual) => current = actual,
            }
        }

        // Maybe the last one: decrement and remove under the write lock,
        // so no other thread can intern it in between (cloning it needs another `Interned`: the count would be above 1).
        let mut interner = write_interner();
        let key: &[u8] = self.as_bytes();
        if self.count().fetch_sub(1, AtomicOrdering::AcqRel) == 1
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

        let c = a.clone_handle();
        assert_eq!(count(b"hexga_intern_test"), Some(3));

        drop((a, b, c));
        assert_eq!(count(b"hexga_intern_test"), None, "removed once not used anymore");
    }

    #[test]
    fn views_share_the_same_bytes()
    {
        let text = "hexga_intern_views".intern();
        let bytes: InternedBytes = text.clone_handle().into();
        let byte_str: InternedByteStr = bytes.clone_handle().into();
        assert_eq!(text.as_bytes().as_ptr(), bytes.as_ptr());
        assert_eq!(bytes.as_ptr(), byte_str.as_ptr());
        assert_eq!(&*byte_str, "hexga_intern_views");
        assert_eq!(count(b"hexga_intern_views"), Some(3));

        // Interning the bytes directly give the same memory
        assert_eq!(b"hexga_intern_views".intern(), bytes);

        drop((text, bytes, byte_str));
        assert_eq!(count(b"hexga_intern_views"), None);
    }

    #[test]
    fn order_and_default()
    {
        let a = "hexga_intern_a".intern();
        let b = "hexga_intern_b".intern();
        assert!(a < b);
        assert_eq!(&*InternedStr::default(), "");
        assert_eq!(InternedBytes::default().len(), 0);
    }

    #[test]
    fn path()
    {
        let a = Path::new("hexga_intern_path/a").intern();
        let b = InternedPath::from(PathBuf::from("hexga_intern_path/a"));
        assert_eq!(a, b);
        assert_eq!(&*a, Path::new("hexga_intern_path/a"));

        // Same bytes as the str
        let text: InternedPath = "hexga_intern_path/a".intern().into();
        assert_eq!(text, a);
        let os: InternedOsStr = a.clone_handle().into();
        assert_eq!(&*os, OsStr::new("hexga_intern_path/a"));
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
                        let b = a.clone_handle();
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
