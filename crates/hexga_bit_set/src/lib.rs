#![doc = include_str!("../README.md")]
use core::cell::Cell;
use core::iter::FusedIterator;
use core::mem::size_of;
use core::ops::{Index, Range};
use hexga_core::prelude::*;
use hexga_number::{BitArithmetic, BitManip, One, Zero};
use std::ops::{Add, Sub};
use std::slice::GetDisjointMutError;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{
        Bit,
        BitIndex,
        //BitMut, BitRef, BitValueAndIndex,
        //IterOnes, IterZeros,
        BitSet,
    };
}

pub mod traits {
    pub use super::{BitSetStorage, BitSetStorageMut, BitSetType};
}

trait_marker!(pub trait BitSetType : One + Zero + BitArithmetic + BitManip + PartialEq + Add<Output=Self> + Sub<Output=Self>);

/// The index of a bit in a [`BitSet`].
pub type BitIndex = usize;
pub type Bit = bool;
pub type BitRef = Identity<Bit>;

/// Where the bits of a [`BitSet`] are stored: words (integers), one after the other.
///
/// | Storage | Bits |
/// |---|---|
/// | An integer: `u8`, `u32`, `u64`... | As many as the integer: 32 for a `u32`. |
/// | An array of integers: `[u64; 4]` | A fixed number, without allocation: 256 here. |
/// | A vector of integers: `Vec<u64>` | Chosen at runtime (see [`WithCapacity`]). |
/// | A slice `&[u64]`, or a mutable slice `&mut [u64]` | The bits of something else, borrowed. |
/// | A slice `[u64]`, behind a reference: `&BitSet<[u64]>` | The bits of any bit set (see [`AsRef`] and [`AsMut`]). |
///
/// The bit `i` is the bit `i % W` of the word `i / W`, where `W` is the number of bits of a word,
/// starting from the least significant bit.
pub trait BitSetStorage {
    type Word: BitSetType;
    /// The words, in order.
    fn words(&self) -> &[Self::Word];
}

/// A [`BitSetStorage`] whose bits can be changed.
pub trait BitSetStorageMut: BitSetStorage {
    /// The words, in order.
    fn words_mut(&mut self) -> &mut [Self::Word];
}

map_on_integer!(
    ($word:ident) => {
        impl BitSetStorage for $word {
            type Word = $word;
            fn words(&self) -> &[$word] {
                core::slice::from_ref(self)
            }
        }
        impl BitSetStorageMut for $word {
            fn words_mut(&mut self) -> &mut [$word] {
                core::slice::from_mut(self)
            }
        }
    }
);

impl<W: BitSetType, const N: usize> BitSetStorage for [W; N] {
    type Word = W;
    fn words(&self) -> &[W] {
        self
    }
}
impl<W: BitSetType, const N: usize> BitSetStorageMut for [W; N] {
    fn words_mut(&mut self) -> &mut [W] {
        self
    }
}

impl<W: BitSetType> BitSetStorage for [W] {
    type Word = W;
    fn words(&self) -> &[W] {
        self
    }
}
impl<W: BitSetType> BitSetStorageMut for [W] {
    fn words_mut(&mut self) -> &mut [W] {
        self
    }
}

impl<W: BitSetType, A: Allocator> BitSetStorage for Vec<W, A> {
    type Word = W;
    fn words(&self) -> &[W] {
        self
    }
}
impl<W: BitSetType, A: Allocator> BitSetStorageMut for Vec<W, A> {
    fn words_mut(&mut self) -> &mut [W] {
        self
    }
}

impl<S: BitSetStorage + ?Sized> BitSetStorage for &S {
    type Word = S::Word;
    fn words(&self) -> &[S::Word] {
        (**self).words()
    }
}
impl<S: BitSetStorage + ?Sized> BitSetStorage for &mut S {
    type Word = S::Word;
    fn words(&self) -> &[S::Word] {
        (**self).words()
    }
}
impl<S: BitSetStorageMut + ?Sized> BitSetStorageMut for &mut S {
    fn words_mut(&mut self) -> &mut [S::Word] {
        (**self).words_mut()
    }
}

/// The number of bits of a word.
const fn word_bits<W>() -> usize {
    size_of::<W>() * u8::BITS as usize
}

/// The word of the bit `index`, and the position of the bit in this word.
const fn locate<W>(index: BitIndex) -> (usize, usize) {
    (index / word_bits::<W>(), index % word_bits::<W>())
}

/// The bit at the position `bit` of `word`.
fn bit_of<W: BitSetType>(word: W, bit: usize) -> Bit {
    ((word >> bit) & W::ONE) != W::ZERO
}

/// A mutable bit reference that writes the edited value back when dropped.
pub struct BitMut<'a, T: BitSetType> {
    value: Bit,
    mask: T,
    storage: &'a Cell<T>,
    dirty: bool,
}

impl<'a, T: BitSetType> BitMut<'a, T> {
    /// The bit at the position `bit` of the word `storage`.
    fn new(storage: &'a Cell<T>, bit: usize) -> Self {
        let mask = T::ONE << bit;
        let value = (storage.get() & mask) != T::ZERO;
        Self {
            value,
            mask,
            storage,
            dirty: false,
        }
    }
}

impl<T: BitSetType> Deref for BitMut<'_, T> {
    type Target = Bit;

    fn deref(&self) -> &Bit {
        &self.value
    }
}

impl<T: BitSetType> DerefMut for BitMut<'_, T> {
    fn deref_mut(&mut self) -> &mut Bit {
        self.dirty = true;
        &mut self.value
    }
}

impl<T: BitSetType> Drop for BitMut<'_, T> {
    fn drop(&mut self) {
        if !self.dirty {
            return;
        }
        let current = self.storage.get();
        if self.value {
            self.storage.set(current | self.mask);
        } else {
            self.storage.set(current & !self.mask);
        }
    }
}

/// A collection of bits, stored in an integer, an array, a vector, or a slice of integers (see [`BitSetStorage`]).
///
/// The bit `0` is the least significant bit of the first word.
/// The length counts the number of bits with value 1 ([`BitManip::count_ones`]),
/// and the capacity is the number of bits of the storage.
///
/// ```
/// use hexga_bit_set::prelude::*;
/// use hexga_core::prelude::*;
///
/// let mut visited = BitSet::<Vec<u64>>::with_capacity(100); // all 0
/// visited.set(70, true);
/// assert!(visited[70]);
/// assert_eq!(visited.len(), 1);
/// assert_eq!(visited.capacity(), 128); // whole words of 64 bits
/// assert_eq!(visited.iter_ones().collect::<Vec<_>>(), [70]);
/// ```
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct BitSet<T: ?Sized>(pub T);

impl<T: Zero> Zero for BitSet<T> {
    const ZERO: Self = Self(T::ZERO);
}

impl<T: One> One for BitSet<T> {
    const ONE: Self = Self(T::ONE);
}

impl<T: Zero> Default for BitSet<T> {
    fn default() -> Self {
        Self::ZERO
    }
}

impl<T> From<T> for BitSet<T> {
    fn from(value: T) -> Self {
        Self(value)
    }
}

/// The bits of a slice of words, behind a reference: `&BitSet<[W]>` or `&mut BitSet<[W]>`.
///
/// Every bit set can be borrowed as one, like a `PathBuf` as a `Path` (see [`AsRef`] and [`AsMut`]):
/// a function taking an `impl AsRef<BitSet<[u64]>>` accepts the bit sets of every storage of `u64`.
///
/// ```
/// use hexga_bit_set::prelude::*;
/// use hexga_core::prelude::*;
///
/// fn count(bits: &impl AsRef<BitSet<[u64]>>) -> usize {
///     bits.as_ref().len()
/// }
/// assert_eq!(count(&BitSet(0b11u64)), 2);
/// assert_eq!(count(&BitSet([0b1u64, 0b1])), 2);
/// assert_eq!(count(&BitSet(vec![u64::MAX])), 64);
/// ```
impl<W: BitSetType> BitSet<[W]> {
    /// The bits of the words, without copying them.
    pub fn from_words(words: &[W]) -> &Self {
        // SAFETY: `BitSet` is `repr(transparent)`, so `BitSet<[W]>` and `[W]` have the same layout and the same metadata.
        unsafe { &*(words as *const [W] as *const Self) }
    }

    /// The bits of the words, without copying them.
    pub fn from_words_mut(words: &mut [W]) -> &mut Self {
        // SAFETY: see `from_words`.
        unsafe { &mut *(words as *mut [W] as *mut Self) }
    }
}

impl<S: BitSetStorage + ?Sized> AsRef<BitSet<[S::Word]>> for BitSet<S> {
    fn as_ref(&self) -> &BitSet<[S::Word]> {
        BitSet::from_words(self.0.words())
    }
}

impl<S: BitSetStorageMut + ?Sized> AsMut<BitSet<[S::Word]>> for BitSet<S> {
    fn as_mut(&mut self) -> &mut BitSet<[S::Word]> {
        BitSet::from_words_mut(self.0.words_mut())
    }
}

/// All the bits are 0, with room for at least `capacity` bits (rounded up to whole words).
impl<W: BitSetType, A: Allocator + Default> WithCapacity for BitSet<Vec<W, A>> {
    type Param = ();
    fn with_capacity_and_param(capacity: usize, _: Self::Param) -> Self {
        let mut words = Vec::new_in(A::default());
        words.resize(capacity.div_ceil(word_bits::<W>()), W::ZERO);
        Self(words)
    }
}

impl<S: BitSetStorage + ?Sized> Length for BitSet<S> {
    fn len(&self) -> usize {
        self.0.words().iter().map(|word| word.count_ones() as usize).sum()
    }
}

impl<S: BitSetStorage + ?Sized> Capacity<Bit> for BitSet<S> {
    fn capacity(&self) -> usize {
        self.0.words().len() * word_bits::<S::Word>()
    }
}

/// Sets all the bits to 0. The capacity doesn't change.
impl<S: BitSetStorageMut + ?Sized> Clear for BitSet<S> {
    fn clear(&mut self) {
        self.0.words_mut().fill(S::Word::ZERO);
    }
}

impl<S: BitSetStorage + ?Sized> CollectionBijective for BitSet<S> {}

impl<S: BitSetStorage + ?Sized> Collection<Bit> for BitSet<S> {
    type Ref<'a>
        = BitRef
    where
        Self: 'a,
        Bit: 'a;
}
impl<S: BitSetStorageMut + ?Sized> CollectionMut<Bit> for BitSet<S> {
    type RefMut<'a>
        = BitMut<'a, S::Word>
    where
        Self: 'a,
        Bit: 'a;
}

impl<S: BitSetStorage + ?Sized> CollectionIndex<BitIndex> for BitSet<S> {
    type Output = Bit;
    type Ref<'a>
        = BitRef
    where
        Self: 'a;
}

impl<S: BitSetStorageMut + ?Sized> CollectionIndexMut<BitIndex> for BitSet<S> {
    type OutputMut = Self::Output;
    type RefMut<'a>
        = BitMut<'a, S::Word>
    where
        Self: 'a;
}

/// For a bit set stored in an integer.
impl<T: BitSetType> BitSet<T> {
    /// The number of bits of the integer.
    pub const BITS: usize = word_bits::<T>();

    /// The indices of the bits of the integer.
    pub fn index_range() -> Range<BitIndex> {
        0..Self::BITS
    }
}

impl<S: BitSetStorage + ?Sized> BitSet<S> {
    /// The bit at `index`.
    ///
    /// Panics if `index` is outside of the bit set (see [`Get::get`]).
    #[track_caller]
    pub fn bit_at(&self, index: BitIndex) -> Bit {
        *self.get_or_panic(index)
    }

    /// Iterates over all the bits, from the bit 0.
    pub fn iter(&self) -> Iter<&S> {
        Iter::new(&self.0)
    }

    /// Iterates over the indices of the bits with value 1, in ascending order.
    pub fn iter_ones(&self) -> IterOnes<&S> {
        IterOnes { scan: Scan::new(&self.0, false) }
    }

    /// Iterates over the indices of the bits with value 0, in ascending order.
    pub fn iter_zeros(&self) -> IterZeros<&S> {
        IterZeros { scan: Scan::new(&self.0, true) }
    }
}

impl<S: BitSetStorageMut + ?Sized> BitSet<S> {
    /// Iterates over mutable references to all the bits, from the bit 0.
    ///
    /// Each reference writes its bit back when dropped.
    pub fn iter_mut(&mut self) -> IterMut<'_, S::Word> {
        let words = Cell::from_mut(self.0.words_mut()).as_slice_of_cells();
        IterMut {
            indices: 0..words.len() * word_bits::<S::Word>(),
            words,
        }
    }
}

impl<S: BitSetStorage + ?Sized> Get<BitIndex> for BitSet<S> {
    fn get<'a>(&'a self, index: BitIndex) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        let (word, bit) = locate::<S::Word>(index);
        let word = *self.0.words().get(word)?;
        Some(Identity(bit_of(word, bit)))
    }
}

impl<S: BitSetStorageMut + ?Sized> GetMut<BitIndex> for BitSet<S> {
    fn get_mut<'a>(&'a mut self, index: BitIndex) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        let (word, bit) = locate::<S::Word>(index);
        let word = self.0.words_mut().get_mut(word)?;
        Some(BitMut::new(Cell::from_mut(word), bit))
    }
}

impl<S: BitSetStorage + ?Sized> TryGet<BitIndex> for BitSet<S> {
    type Error = IndexOutOfBounds<BitIndex, Range<BitIndex>>;

    fn try_get<'a>(&'a self, index: BitIndex) -> Result<Self::Ref<'a>, Self::Error>
    where
        Self::Output: 'a,
    {
        self.get(index).ok_or_else(|| IndexOutOfBounds::new(index, 0..self.capacity()))
    }
}

impl<S: BitSetStorageMut + ?Sized> TryGetMut<BitIndex> for BitSet<S> {
    fn try_get_mut<'a>(&'a mut self, index: BitIndex) -> Result<Self::RefMut<'a>, Self::Error>
    where
        Self::OutputMut: 'a,
    {
        let bound = 0..self.capacity();
        self.get_mut(index).ok_or_else(|| IndexOutOfBounds::new(index, bound))
    }
}

impl<S: BitSetStorageMut + ?Sized> GetManyMut<BitIndex> for BitSet<S> {
    fn try_get_many_mut<'a, const N: usize>(&'a mut self, indices: [BitIndex; N]) -> Result<[Self::RefMut<'a>; N], ManyMutError>
    where
        Self::OutputMut: 'a,
    {
        let capacity = self.capacity();
        if indices.iter().any(|&index| index >= capacity) {
            return Err(GetDisjointMutError::IndexOutOfBounds);
        }

        for a in 0..N {
            for b in (a + 1)..N {
                if indices[a] == indices[b] {
                    return Err(GetDisjointMutError::OverlappingIndices);
                }
            }
        }

        // Several bits can be in the same word: they all write it through the same `Cell`.
        let words: &'a [Cell<S::Word>] = Cell::from_mut(self.0.words_mut()).as_slice_of_cells();
        Ok(core::array::from_fn(|k| {
            let (word, bit) = locate::<S::Word>(indices[k]);
            BitMut::new(&words[word], bit)
        }))
    }
}

impl<S: BitSetStorage + ?Sized> First<BitIndex> for BitSet<S> {
    fn first<'a>(&'a self) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.get(0)
    }
}

impl<S: BitSetStorage + ?Sized> Last<BitIndex> for BitSet<S> {
    fn last<'a>(&'a self) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.get(self.capacity().checked_sub(1)?)
    }
}

impl<S: BitSetStorageMut + ?Sized> FirstMut<BitIndex> for BitSet<S> {
    fn first_mut<'a>(&'a mut self) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        self.get_mut(0)
    }
}

impl<S: BitSetStorageMut + ?Sized> LastMut<BitIndex> for BitSet<S> {
    fn last_mut<'a>(&'a mut self) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        let last = self.capacity().checked_sub(1)?;
        self.get_mut(last)
    }
}

impl<S: BitSetStorage + ?Sized> Index<BitIndex> for BitSet<S> {
    type Output = Bit;

    #[track_caller]
    fn index(&self, index: BitIndex) -> &Self::Output {
        match self.bit_at(index) {
            true => &true,
            false => &false,
        }
    }
}

/// An iterator over all the bits of a [`BitSet`], from the bit 0.
#[derive(Clone, Debug)]
pub struct Iter<S> {
    storage: S,
    indices: Range<BitIndex>,
}

impl<S: BitSetStorage> Iter<S> {
    fn new(storage: S) -> Self {
        let indices = 0..storage.words().len() * word_bits::<S::Word>();
        Self { storage, indices }
    }

    fn bit(&self, index: BitIndex) -> Bit {
        let (word, bit) = locate::<S::Word>(index);
        bit_of(self.storage.words()[word], bit)
    }
}

impl<S: BitSetStorage> Iterator for Iter<S> {
    type Item = Bit;

    fn next(&mut self) -> Option<Bit> {
        let index = self.indices.next()?;
        Some(self.bit(index))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.indices.size_hint()
    }

    fn nth(&mut self, n: usize) -> Option<Bit> {
        let index = self.indices.nth(n)?;
        Some(self.bit(index))
    }
}

impl<S: BitSetStorage> DoubleEndedIterator for Iter<S> {
    fn next_back(&mut self) -> Option<Bit> {
        let index = self.indices.next_back()?;
        Some(self.bit(index))
    }
}

impl<S: BitSetStorage> ExactSizeIterator for Iter<S> {}
impl<S: BitSetStorage> FusedIterator for Iter<S> {}

impl<S: BitSetStorage> IntoIterator for BitSet<S> {
    type Item = Bit;
    type IntoIter = Iter<S>;

    fn into_iter(self) -> Self::IntoIter {
        Iter::new(self.0)
    }
}

impl<'a, S: BitSetStorage + ?Sized> IntoIterator for &'a BitSet<S> {
    type Item = Bit;
    type IntoIter = Iter<&'a S>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// An iterator over mutable references to all the bits of a [`BitSet`], from the bit 0.
pub struct IterMut<'a, W: BitSetType> {
    words: &'a [Cell<W>],
    indices: Range<BitIndex>,
}

impl<'a, W: BitSetType> IterMut<'a, W> {
    fn bit(&self, index: BitIndex) -> BitMut<'a, W> {
        let words = self.words;
        let (word, bit) = locate::<W>(index);
        BitMut::new(&words[word], bit)
    }
}

impl<'a, W: BitSetType> Iterator for IterMut<'a, W> {
    type Item = BitMut<'a, W>;

    fn next(&mut self) -> Option<Self::Item> {
        let index = self.indices.next()?;
        Some(self.bit(index))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.indices.size_hint()
    }

    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        let index = self.indices.nth(n)?;
        Some(self.bit(index))
    }
}

impl<W: BitSetType> DoubleEndedIterator for IterMut<'_, W> {
    fn next_back(&mut self) -> Option<Self::Item> {
        let index = self.indices.next_back()?;
        Some(self.bit(index))
    }
}

impl<W: BitSetType> ExactSizeIterator for IterMut<'_, W> {}
impl<W: BitSetType> FusedIterator for IterMut<'_, W> {}

impl<'a, S: BitSetStorageMut + ?Sized> IntoIterator for &'a mut BitSet<S> {
    type Item = BitMut<'a, S::Word>;
    type IntoIter = IterMut<'a, S::Word>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

/// The word, or its bits inverted.
fn read<W: BitSetType>(word: W, invert: bool) -> W {
    if invert { !word } else { word }
}

/// Finds the indices of the bits with value 1 (with value 0 when `invert`), in ascending order.
#[derive(Clone)]
struct Scan<S: BitSetStorage> {
    storage: S,
    invert: bool,
    /// The index of the word being scanned.
    word: usize,
    /// The bits of this word that are left (inverted when `invert`).
    bits: S::Word,
    /// The number of indices that are left, in all the words.
    left: usize,
}

impl<S: BitSetStorage> Scan<S> {
    fn new(storage: S, invert: bool) -> Self {
        let words = storage.words();
        let left = words.iter().map(|word| read(*word, invert).count_ones() as usize).sum();
        let bits = words.first().map(|word| read(*word, invert)).unwrap_or(S::Word::ZERO);
        Self {
            storage,
            invert,
            word: 0,
            bits,
            left,
        }
    }
}

impl<S: BitSetStorage> Iterator for Scan<S> {
    type Item = BitIndex;

    fn next(&mut self) -> Option<BitIndex> {
        if self.left == 0 {
            return None;
        }
        // An index is left, so a next word has one when this one is done.
        while self.bits == S::Word::ZERO {
            self.word += 1;
            self.bits = read(self.storage.words()[self.word], self.invert);
        }
        let bit = self.bits.trailing_zeros() as usize;
        // Without `bits & (bits - 1)`: it overflows for the sign bit of a signed integer.
        self.bits = self.bits & !(S::Word::ONE << bit);
        self.left -= 1;
        Some(self.word * word_bits::<S::Word>() + bit)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left, Some(self.left))
    }
}

/// An iterator over the indices of the bits with value 1, in ascending order.
#[derive(Clone)]
pub struct IterOnes<S: BitSetStorage> {
    scan: Scan<S>,
}

impl<S: BitSetStorage> Debug for IterOnes<S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("IterOnes").field("left", &self.scan.left).finish_non_exhaustive()
    }
}

impl<S: BitSetStorage> Iterator for IterOnes<S> {
    type Item = BitIndex;

    fn next(&mut self) -> Option<Self::Item> {
        self.scan.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.scan.size_hint()
    }
}

impl<S: BitSetStorage> ExactSizeIterator for IterOnes<S> {}
impl<S: BitSetStorage> FusedIterator for IterOnes<S> {}

/// An iterator over the indices of the bits with value 0, in ascending order.
#[derive(Clone)]
pub struct IterZeros<S: BitSetStorage> {
    scan: Scan<S>,
}

impl<S: BitSetStorage> Debug for IterZeros<S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("IterZeros").field("left", &self.scan.left).finish_non_exhaustive()
    }
}

impl<S: BitSetStorage> Iterator for IterZeros<S> {
    type Item = BitIndex;

    fn next(&mut self) -> Option<Self::Item> {
        self.scan.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.scan.size_hint()
    }
}

impl<S: BitSetStorage> ExactSizeIterator for IterZeros<S> {}
impl<S: BitSetStorage> FusedIterator for IterZeros<S> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer() {
        let mut bits = BitSet(0b0101u8);
        assert!(bits[0] && !bits[1] && bits[2]);
        assert_eq!((bits.len(), bits.capacity()), (2, 8));
        assert!(bits.get(8).is_none());

        bits.set(7, true);
        assert_eq!(bits.0, 0b1000_0101);
        assert_eq!(bits.iter_ones().collect::<Vec<_>>(), [0, 2, 7]);
        assert_eq!(bits.iter_zeros().collect::<Vec<_>>(), [1, 3, 4, 5, 6]);
        assert_eq!(bits.iter().filter(|bit| *bit).count(), 3);
        assert_eq!(bits.iter().next_back(), Some(true));
        assert_eq!(BitSet::<u8>::index_range(), 0..8);
    }

    #[test]
    fn signed_integer() {
        // The highest bit is the sign: finding it must not overflow
        let bits = BitSet(i8::MIN);
        assert_eq!(bits.iter_ones().collect::<Vec<_>>(), [7]);
        assert_eq!(bits.iter_zeros().len(), 7);
    }

    #[test]
    fn array() {
        let mut bits = BitSet([0u64; 2]);
        assert_eq!(bits.capacity(), 128);

        bits.set(100, true);
        assert!(bits[100]);
        assert_eq!(bits.0, [0, 1 << 36]);
        assert_eq!(bits.iter_ones().collect::<Vec<_>>(), [100]);
        assert_eq!(bits.try_get(128), Err(IndexOutOfBounds::new(128, 0..128)));
        assert_eq!(bits.last().map(|bit| *bit), Some(false));
    }

    #[test]
    fn vector() {
        let mut bits = BitSet::<Vec<u8>>::with_capacity(10);
        assert_eq!((bits.len(), bits.capacity()), (0, 16));

        bits.set(9, true);
        {
            // Two bits of two different words
            let [mut a, mut b] = bits.try_get_many_mut([3, 9]).unwrap();
            *a = true;
            *b = false;
        }
        assert_eq!(bits.0, [0b1000, 0]);
        assert_eq!(bits.try_get_many_mut([3, 16]).err(), Some(ManyMutError::IndexOutOfBounds));

        bits.clear();
        assert_eq!((bits.len(), bits.capacity()), (0, 16));
    }

    #[test]
    fn slices() {
        let words = [0b101u8, 0b1];
        let bits = BitSet(&words[..]);
        assert_eq!(bits.iter_ones().collect::<Vec<_>>(), [0, 2, 8]);

        let mut words = [0u8; 2];
        BitSet(&mut words[..]).set(9, true);
        assert_eq!(words, [0, 0b10]);

        for mut bit in &mut BitSet(&mut words[..]) {
            *bit = !*bit;
        }
        assert_eq!(words, [0xFF, 0xFD]);
    }

    #[test]
    fn as_ref_and_as_mut() {
        /// One function for every storage of `u8`
        fn ones(bits: &impl AsRef<BitSet<[u8]>>) -> Vec<BitIndex> {
            bits.as_ref().iter_ones().collect()
        }
        let words = [0b11u8, 0b1];
        assert_eq!(ones(&BitSet(0b101u8)), [0, 2]);
        assert_eq!(ones(&BitSet(words)), [0, 1, 8]);
        assert_eq!(ones(&BitSet(words.to_vec())), [0, 1, 8]);
        assert_eq!(ones(&BitSet(&words[..])), [0, 1, 8]);

        let mut bits = BitSet(vec![0u8; 2]);
        let view: &mut BitSet<[u8]> = bits.as_mut();
        view.set(15, true);
        assert_eq!(bits.0, [0, 0b1000_0000]);
    }

    #[test]
    fn unsized_view() {
        let mut words = [0u16; 3];
        let bits = BitSet::from_words_mut(&mut words);
        assert_eq!(bits.capacity(), 48);
        bits.set(20, true);
        assert_eq!(bits.iter_ones().collect::<Vec<_>>(), [20]);
        assert_eq!(words, [0, 0b10000, 0]);
        assert_eq!(format!("{:?}", BitSet::from_words(&words)), "BitSet([0, 16, 0])");
    }

    #[test]
    fn vector_zero_and_default() {
        // An empty vector: no bit
        let zero = BitSet::<Vec<u64>>::ZERO;
        assert_eq!((zero.len(), zero.capacity()), (0, 0));
        assert_eq!(BitSet::<Vec<u64>>::default(), zero);
    }
}
