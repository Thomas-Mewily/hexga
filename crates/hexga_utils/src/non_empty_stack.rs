use super::*;
use crate::non_empty_policy::{Contiguous, Isolate};
use storage::{ApartStack, StackStorage};

pub mod prelude {
    pub use super::{NonEmptyStack, NonEmptyStackOf};
}

/// How a [`NonEmptyStackOf`] stores its elements: [`Isolate`] or [`Contiguous`].
pub trait NonEmptyStackPolicy {
    /// What the stack is made of.
    type Storage<T, A: Allocator>: StackStorage<T, A>;
}
impl NonEmptyStackPolicy for Isolate {
    type Storage<T, A: Allocator> = ApartStack<T, A>;
}
impl NonEmptyStackPolicy for Contiguous {
    type Storage<T, A: Allocator> = Vec<T, A>;
}

/// A stack that ALWAYS have at least one element, with its top stored apart ([`Isolate`]): see [`NonEmptyStackOf`].
pub type NonEmptyStack<T, A = AllocGlobal> = NonEmptyStackOf<T, Isolate, A>;

/// A stack that ALWAYS have at least one element, stored the way of the policy `S`:
///
/// - [`Isolate`] (the default, see [`NonEmptyStack`]): the top apart, and a `Vec` of the ones below.
/// - [`Contiguous`]: everything in a `Vec`, so it is a slice (bottom first) through [`AsRef`], and it always allocates.
///
/// [`Deref`] gives the top. [`Pop`] never removes the last element: it returns `None` instead.
///
/// ```
/// use hexga_utils::prelude::*;
/// use hexga_utils::non_empty_policy::Contiguous;
///
/// let mut stack = NonEmptyStackOf::<i32, Contiguous>::from(1);
/// stack.push(2);
/// assert_eq!(*stack, 2);
/// assert_eq!(stack.as_ref(), [1, 2]);
/// assert_eq!(stack.pop(), Some(2));
/// assert_eq!(stack.pop(), None);
/// ```
pub struct NonEmptyStackOf<T, S: NonEmptyStackPolicy = Isolate, A: Allocator = AllocGlobal> {
    storage: S::Storage<T, A>,
}

impl<T: Default, S: NonEmptyStackPolicy, A: Allocator + Default> Default for NonEmptyStackOf<T, S, A> {
    #[inline]
    fn default() -> Self {
        Self::new_in(T::default(), A::default())
    }
}
impl<T: Clone, S: NonEmptyStackPolicy, A: Allocator + Clone> Clone for NonEmptyStackOf<T, S, A> {
    #[inline]
    fn clone(&self) -> Self {
        Self { storage: self.storage.clone_storage() }
    }
}
/// Listed from the bottom to the top.
impl<T: std::fmt::Debug, S: NonEmptyStackPolicy, A: Allocator> std::fmt::Debug for NonEmptyStackOf<T, S, A> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
/// The same values, whatever the policies.
impl<T: PartialEq, S: NonEmptyStackPolicy, A: Allocator, S2: NonEmptyStackPolicy, A2: Allocator> PartialEq<NonEmptyStackOf<T, S2, A2>> for NonEmptyStackOf<T, S, A> {
    #[inline]
    fn eq(&self, other: &NonEmptyStackOf<T, S2, A2>) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter())
    }
}
impl<T: Eq, S: NonEmptyStackPolicy, A: Allocator> Eq for NonEmptyStackOf<T, S, A> {}
/// Compared from the bottom to the top, like a `Vec`.
impl<T: PartialOrd, S: NonEmptyStackPolicy, A: Allocator> PartialOrd for NonEmptyStackOf<T, S, A> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.iter().partial_cmp(other.iter())
    }
}
impl<T: Ord, S: NonEmptyStackPolicy, A: Allocator> Ord for NonEmptyStackOf<T, S, A> {
    #[inline]
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.iter().cmp(other.iter())
    }
}
impl<T: std::hash::Hash, S: NonEmptyStackPolicy, A: Allocator> std::hash::Hash for NonEmptyStackOf<T, S, A> {
    #[inline]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.len().hash(state);
        self.iter().for_each(|value| value.hash(state));
    }
}

/// The top.
impl<T, S: NonEmptyStackPolicy, A: Allocator> Deref for NonEmptyStackOf<T, S, A> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &Self::Target {
        self.storage.parts().1
    }
}
impl<T, S: NonEmptyStackPolicy, A: Allocator> DerefMut for NonEmptyStackOf<T, S, A> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.storage.parts_mut().1
    }
}

/// From the bottom to the top.
impl<T, A: Allocator> AsRef<[T]> for NonEmptyStackOf<T, Contiguous, A> {
    #[inline]
    fn as_ref(&self) -> &[T] {
        &self.storage
    }
}
/// From the bottom to the top.
impl<T, A: Allocator> AsMut<[T]> for NonEmptyStackOf<T, Contiguous, A> {
    #[inline]
    fn as_mut(&mut self) -> &mut [T] {
        &mut self.storage
    }
}

impl<T, S: NonEmptyStackPolicy, A: Allocator> TryFrom<Vec<T, A>> for NonEmptyStackOf<T, S, A> {
    type Error = ();
    #[inline]
    fn try_from(value: Vec<T, A>) -> std::result::Result<Self, Self::Error> {
        Self::from_vec(value).ok_or(())
    }
}
impl<T, S: NonEmptyStackPolicy> From<T> for NonEmptyStackOf<T, S> {
    #[inline]
    fn from(value: T) -> Self {
        Self::new_in(value, AllocGlobal::default())
    }
}

impl<T> NonEmptyStackOf<T, Isolate> {
    /// With [`Contiguous`], use [`From`].
    #[inline]
    pub const fn new(value: T) -> Self {
        Self { storage: ApartStack::new(value) }
    }
}
impl<T, S: NonEmptyStackPolicy> NonEmptyStackOf<T, S> {
    /// `capacity` counts the first value.
    #[inline]
    pub fn with_capacity(value: T, capacity: usize) -> Self {
        Self::with_capacity_in(value, capacity, AllocGlobal::default())
    }
}

#[allow(clippy::len_without_is_empty)]
impl<T, S: NonEmptyStackPolicy, A: Allocator> NonEmptyStackOf<T, S, A> {
    #[inline]
    pub fn new_in(value: T, allocator: A) -> Self {
        Self::with_capacity_in(value, 1, allocator)
    }

    #[inline]
    pub fn with_capacity_in(value: T, capacity: usize, allocator: A) -> Self {
        Self { storage: <S::Storage<T, A> as StackStorage<T, A>>::new_in(value, capacity, allocator) }
    }

    /// The top is the last value. `None` if it is empty.
    #[inline]
    pub fn from_vec(values: Vec<T, A>) -> Option<Self> {
        <S::Storage<T, A> as StackStorage<T, A>>::from_vec(values).map(|storage| Self { storage })
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.storage.parts().0.len() + 1
    }

    /// The top.
    #[inline]
    pub fn last(&self) -> &T {
        self
    }
    /// The top.
    #[inline]
    pub fn last_mut(&mut self) -> &mut T {
        self
    }

    /// Clear the stack and keep the last element
    /// ```
    /// use hexga_utils::prelude::*;
    ///
    /// let mut stack = NonEmptyStack::from_vec(vec![1,2,3,4]).unwrap();
    /// stack.clear_and_keep_last();
    /// assert_eq!(stack.len(), 1);
    /// assert_eq!(stack.last(), &4);
    /// ```
    #[inline]
    pub fn clear_and_keep_last(&mut self) {
        self.storage.keep_top();
    }

    /// Clear the stack and keep the first element
    /// ```
    /// use hexga_utils::prelude::*;
    ///
    /// let mut stack = NonEmptyStack::from_vec(vec![1,2,3,4]).unwrap();
    /// stack.clear_and_keep_first();
    /// assert_eq!(stack.len(), 1);
    /// assert_eq!(stack.last(), &1);
    /// ```
    #[inline]
    pub fn clear_and_keep_first(&mut self) {
        if self.len() > 1 {
            self.storage.truncate(1);
        }
    }

    /// Clear the stack and keep passed value
    #[inline]
    pub fn clear_and_keep(&mut self, value: T) {
        **self = value;
        self.storage.keep_top();
    }

    /// Clear the stack and keep defaut value
    #[inline]
    pub fn clear(&mut self)
    where
        T: Default,
    {
        self.clear_and_keep(___());
    }

    /// Replace the last value
    #[inline]
    pub fn replace(&mut self, value: T) -> T {
        std::mem::replace(&mut **self, value)
    }
    #[inline]
    pub fn push(&mut self, value: T) {
        self.storage.push(value);
    }

    /// Clone the last element and push it
    #[inline]
    pub fn duplicate(&mut self) -> &mut Self
    where
        T: Clone,
    {
        let top = (**self).clone();
        self.push(top);
        self
    }
    /// Removes the top. `None` when only one element is left: it is kept.
    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        self.storage.pop()
    }

    /// From the bottom to the top.
    #[inline]
    pub fn iter(&self) -> NonEmptyStackIter<'_, T> {
        let (below, top) = self.storage.parts();
        NonEmptyStackIter { stack: below.iter(), last: Some(top) }
    }
    /// From the bottom to the top.
    #[inline]
    pub fn iter_mut(&mut self) -> NonEmptyStackIterMut<'_, T> {
        let (below, top) = self.storage.parts_mut();
        NonEmptyStackIterMut { stack: below.iter_mut(), last: Some(top) }
    }

    /// From the bottom to the top.
    #[inline]
    pub fn into_values(self) -> Vec<T, A> {
        self.storage.into_vec()
    }
}

#[derive(Debug, Clone)]
pub struct NonEmptyStackIntoIter<T, A: Allocator = AllocGlobal> {
    stack: <Vec<T, A> as IntoIterator>::IntoIter,
    /// After the ones of `stack`.
    last: Option<T>,
}

impl<T, A: Allocator> Iterator for NonEmptyStackIntoIter<T, A> {
    type Item = T;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.stack.next().or_else(|| self.last.take())
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.stack.len() + self.last.is_some() as usize;
        (len, Some(len))
    }
}
impl<T, A: Allocator> DoubleEndedIterator for NonEmptyStackIntoIter<T, A> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        self.last.take().or_else(|| self.stack.next_back())
    }
}
impl<T, A: Allocator> std::iter::FusedIterator for NonEmptyStackIntoIter<T, A> {}
impl<T, A: Allocator> std::iter::ExactSizeIterator for NonEmptyStackIntoIter<T, A> {
    #[inline]
    fn len(&self) -> usize {
        self.stack.len() + self.last.is_some() as usize
    }
}

impl<T, S: NonEmptyStackPolicy, A: Allocator> IntoIterator for NonEmptyStackOf<T, S, A> {
    type Item = T;
    type IntoIter = NonEmptyStackIntoIter<T, A>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        let (values, last) = self.storage.into_parts();
        NonEmptyStackIntoIter { stack: values.into_iter(), last }
    }
}

#[derive(Debug, Clone)]
pub struct NonEmptyStackIter<'a, T> {
    stack: std::slice::Iter<'a, T>,
    /// After the ones of `stack`.
    last: Option<&'a T>,
}

impl<'a, T> Iterator for NonEmptyStackIter<'a, T> {
    type Item = &'a T;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.stack.next().or_else(|| self.last.take())
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.stack.len() + self.last.is_some() as usize;
        (len, Some(len))
    }
}
impl<'a, T> DoubleEndedIterator for NonEmptyStackIter<'a, T> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        self.last.take().or_else(|| self.stack.next_back())
    }
}
impl<'a, T> std::iter::FusedIterator for NonEmptyStackIter<'a, T> {}
impl<'a, T> std::iter::ExactSizeIterator for NonEmptyStackIter<'a, T> {
    #[inline]
    fn len(&self) -> usize {
        self.stack.len() + self.last.is_some() as usize
    }
}

impl<'a, T, S: NonEmptyStackPolicy, A: Allocator> IntoIterator for &'a NonEmptyStackOf<T, S, A> {
    type Item = &'a T;
    type IntoIter = NonEmptyStackIter<'a, T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[derive(Debug)]
pub struct NonEmptyStackIterMut<'a, T> {
    stack: std::slice::IterMut<'a, T>,
    /// After the ones of `stack`.
    last: Option<&'a mut T>,
}

impl<'a, T> Iterator for NonEmptyStackIterMut<'a, T> {
    type Item = &'a mut T;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.stack.next().or_else(|| self.last.take())
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.stack.len() + self.last.is_some() as usize;
        (len, Some(len))
    }
}
impl<'a, T> DoubleEndedIterator for NonEmptyStackIterMut<'a, T> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        self.last.take().or_else(|| self.stack.next_back())
    }
}
impl<'a, T> std::iter::FusedIterator for NonEmptyStackIterMut<'a, T> {}
impl<'a, T> std::iter::ExactSizeIterator for NonEmptyStackIterMut<'a, T> {
    #[inline]
    fn len(&self) -> usize {
        self.stack.len() + self.last.is_some() as usize
    }
}

impl<'a, T, S: NonEmptyStackPolicy, A: Allocator> IntoIterator for &'a mut NonEmptyStackOf<T, S, A> {
    type Item = &'a mut T;
    type IntoIter = NonEmptyStackIterMut<'a, T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl<T, S: NonEmptyStackPolicy, A: Allocator> CollectionBijective for NonEmptyStackOf<T, S, A> {}
impl<T, S: NonEmptyStackPolicy, A: Allocator> Last<usize> for NonEmptyStackOf<T, S, A> {
    #[inline]
    fn last<'a>(&'a self) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        Some(self)
    }
}
impl<T, S: NonEmptyStackPolicy, A: Allocator> Push<T> for NonEmptyStackOf<T, S, A> {
    type Output = ();
    #[inline]
    fn push(&mut self, value: T) {
        NonEmptyStackOf::push(self, value);
    }

    #[inline]
    fn push_or_replace(&mut self, value: T) -> Option<T> {
        Some(std::mem::replace(NonEmptyStackOf::last_mut(self), value))
    }
    #[inline]
    fn pop_or_restore(&mut self, replaced: Option<T>) {
        match replaced {
            Some(replaced) => *NonEmptyStackOf::last_mut(self) = replaced,
            None => drop(Pop::pop(self)),
        }
    }
}
impl<T, S: NonEmptyStackPolicy, A: Allocator> Pop<T> for NonEmptyStackOf<T, S, A> {
    #[inline]
    fn pop(&mut self) -> Option<T> {
        NonEmptyStackOf::pop(self)
    }
}
impl<T, S: NonEmptyStackPolicy, A: Allocator> First<usize> for NonEmptyStackOf<T, S, A> {
    #[inline]
    fn first<'a>(&'a self) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        Some(self)
    }
}
impl<T, S: NonEmptyStackPolicy, A: Allocator> FirstMut<usize> for NonEmptyStackOf<T, S, A> {
    #[inline]
    fn first_mut<'a>(&'a mut self) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        Some(self)
    }
}

impl<T, S: NonEmptyStackPolicy, A: Allocator> Collection<T> for NonEmptyStackOf<T, S, A> {
    type Ref<'a>
        = &'a T
    where
        Self: 'a,
        T: 'a;
}
impl<T, S: NonEmptyStackPolicy, A: Allocator> CollectionMut<T> for NonEmptyStackOf<T, S, A> {
    type RefMut<'a>
        = &'a mut T
    where
        Self: 'a,
        T: 'a;
}

impl<T, S: NonEmptyStackPolicy, A: Allocator> CollectionIndex<usize> for NonEmptyStackOf<T, S, A> {
    type Output = T;
    type Ref<'a>
        = &'a T
    where
        Self: 'a,
        Self::Output: 'a;
}
/// `0` is the bottom.
impl<T, S: NonEmptyStackPolicy, A: Allocator> Get<usize> for NonEmptyStackOf<T, S, A> {
    #[inline(always)]
    fn get<'a>(&'a self, index: usize) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        let (below, top) = self.storage.parts();
        if index == below.len() { Some(top) } else { below.get(index) }
    }
    #[inline(always)]
    unsafe fn get_unchecked<'a>(&'a self, index: usize) -> Self::Ref<'a>
    where
        Self::Output: 'a,
    {
        let (below, top) = self.storage.parts();
        if index == below.len() { top } else { unsafe { below.get_unchecked(index) } }
    }
}
impl<T, S: NonEmptyStackPolicy, A: Allocator> Index<usize> for NonEmptyStackOf<T, S, A> {
    type Output = T;

    #[inline(always)]
    #[track_caller]
    fn index(&self, index: usize) -> &Self::Output {
        self.get(index).unwrap()
    }
}
impl<T, S: NonEmptyStackPolicy, A: Allocator> CollectionIndexMut<usize> for NonEmptyStackOf<T, S, A> {
    type OutputMut = Self::Output;
    type RefMut<'a>
        = &'a mut T
    where
        Self: 'a,
        Self::OutputMut: 'a;
}
impl<T, S: NonEmptyStackPolicy, A: Allocator> GetMut<usize> for NonEmptyStackOf<T, S, A> {
    #[inline(always)]
    fn get_mut<'a>(&'a mut self, index: usize) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        let (below, top) = self.storage.parts_mut();
        if index == below.len() { Some(top) } else { below.get_mut(index) }
    }
    #[inline(always)]
    unsafe fn get_unchecked_mut<'a>(&'a mut self, index: usize) -> Self::RefMut<'a>
    where
        Self::OutputMut: 'a,
    {
        let (below, top) = self.storage.parts_mut();
        if index == below.len() { top } else { unsafe { below.get_unchecked_mut(index) } }
    }
}
impl<T, S: NonEmptyStackPolicy, A: Allocator> IndexMut<usize> for NonEmptyStackOf<T, S, A> {
    #[inline(always)]
    #[track_caller]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        self.get_mut(index).unwrap()
    }
}
impl<T, S: NonEmptyStackPolicy, A: Allocator> GetManyMut<usize> for NonEmptyStackOf<T, S, A> {
    #[inline]
    fn try_get_many_mut<'a, const N: usize>(&'a mut self, indices: [usize; N]) -> Result<[Self::RefMut<'a>; N], ManyMutError>
    where
        Self::OutputMut: 'a,
    {
        let len = self.len();
        if indices.iter().any(|&i| i >= len) {
            return Err(ManyMutError::IndexOutOfBounds);
        }

        for i in 0..N {
            for j in i + 1..N {
                if indices[i] == indices[j] {
                    return Err(ManyMutError::OverlappingIndices);
                }
            }
        }

        let (below, top) = self.storage.parts_mut();
        let (below_len, below) = (below.len(), below.as_mut_ptr());
        let top: *mut T = top;
        // SAFETY: the indices are in bounds and unique, and the top is not one of the values below it.
        Ok(indices.map(|i| unsafe { &mut *if i == below_len { top } else { below.add(i) } }))
    }
}

impl<T, S: NonEmptyStackPolicy, A: Allocator> Length for NonEmptyStackOf<T, S, A> {
    #[inline]
    fn len(&self) -> usize {
        self.len()
    }
    #[inline]
    fn is_empty(&self) -> bool {
        false
    }
    #[inline]
    fn is_not_empty(&self) -> bool {
        true
    }
}
impl<T, S: NonEmptyStackPolicy, A: Allocator> Capacity<T> for NonEmptyStackOf<T, S, A> {
    #[inline]
    fn capacity(&self) -> usize {
        let (values, apart) = self.storage.vec();
        values.capacity() + apart
    }
}
impl<T, S: NonEmptyStackPolicy> WithCapacity for NonEmptyStackOf<T, S> {
    type Param = T;
    #[inline]
    fn with_capacity_and_param(capacity: usize, value: Self::Param) -> Self {
        Self::with_capacity(value, capacity)
    }
}
impl<T, S: NonEmptyStackPolicy, A: Allocator> Reserve<T> for NonEmptyStackOf<T, S, A> {
    type Error = std::collections::TryReserveError;

    #[inline]
    fn reserve(&mut self, additional: usize) {
        self.storage.vec_mut().0.reserve(additional);
    }
    #[inline]
    fn reserve_exact(&mut self, additional: usize) {
        self.storage.vec_mut().0.reserve_exact(additional);
    }

    #[inline]
    fn try_reserve(&mut self, additional: usize) -> Result<(), std::collections::TryReserveError> {
        self.storage.vec_mut().0.try_reserve(additional)
    }
    #[inline]
    fn try_reserve_exact(&mut self, additional: usize) -> Result<(), std::collections::TryReserveError> {
        self.storage.vec_mut().0.try_reserve_exact(additional)
    }
}

impl<T, S: NonEmptyStackPolicy, A: Allocator> Truncate<T> for NonEmptyStackOf<T, S, A> {
    #[inline]
    fn truncate(&mut self, len: usize) {
        if len < self.len() {
            self.storage.truncate(Ord::max(len, 1));
        }
    }
}

impl<T, S: NonEmptyStackPolicy, A: Allocator> Shrink<T> for NonEmptyStackOf<T, S, A> {
    #[inline]
    fn shrink_to_fit(&mut self) {
        self.storage.vec_mut().0.shrink_to_fit();
    }

    #[inline]
    fn shrink_to(&mut self, min_capacity: usize) {
        let (values, apart) = self.storage.vec_mut();
        values.shrink_to(min_capacity.saturating_sub(apart));
    }
}

/// From the bottom to the top.
#[cfg(feature = "serde")]
impl<T: Serialize, S: NonEmptyStackPolicy, A: Allocator> Serialize for NonEmptyStackOf<T, S, A> {
    fn serialize<Se>(&self, serializer: Se) -> Result<Se::Ok, Se::Error>
    where
        Se: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for item in self.iter() {
            seq.serialize_element(item)?;
        }
        seq.end()
    }
}

#[cfg(feature = "serde")]
impl<'de, T: Deserialize<'de>, S: NonEmptyStackPolicy> Deserialize<'de> for NonEmptyStackOf<T, S> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let values = Vec::<T>::deserialize(deserializer)?;
        Self::from_vec(values).ok_or_else(|| serde::de::Error::custom("NonEmptyStack cannot be empty"))
    }
}

/// Not reachable from outside: the policies are only [`Isolate`] and [`Contiguous`].
mod storage {
    use super::*;

    /// What a stack is made of. It is never empty.
    pub trait StackStorage<T, A: Allocator>: Sized {
        fn clone_storage(&self) -> Self
        where
            T: Clone,
            A: Clone;
        fn new_in(value: T, capacity: usize, allocator: A) -> Self;
        fn from_vec(values: Vec<T, A>) -> Option<Self>;
        fn into_vec(self) -> Vec<T, A>;
        /// The values from the bottom: the ones of a vector, then maybe one more.
        fn into_parts(self) -> (Vec<T, A>, Option<T>);
        /// What is below the top, and the top.
        fn parts(&self) -> (&[T], &T);
        fn parts_mut(&mut self) -> (&mut [T], &mut T);
        fn push(&mut self, value: T);
        /// `None` when only one element is left: it is kept.
        fn pop(&mut self) -> Option<T>;
        /// `len` is at least 1, and less than the length.
        fn truncate(&mut self, len: usize);
        /// Removes everything but the top.
        fn keep_top(&mut self);
        /// The vector, and how many elements are not in it.
        fn vec(&self) -> (&Vec<T, A>, usize);
        /// Only to reserve and to shrink.
        fn vec_mut(&mut self) -> (&mut Vec<T, A>, usize);
    }

    /// The top apart from the ones below.
    pub struct ApartStack<T, A: Allocator> {
        top: T,
        below: Vec<T, A>,
    }
    impl<T> ApartStack<T, AllocGlobal> {
        #[inline]
        pub const fn new(top: T) -> Self {
            Self { top, below: Vec::new() }
        }
    }
    impl<T, A: Allocator> StackStorage<T, A> for ApartStack<T, A> {
        #[inline]
        fn clone_storage(&self) -> Self
        where
            T: Clone,
            A: Clone,
        {
            Self { top: self.top.clone(), below: self.below.clone() }
        }
        #[inline]
        fn new_in(top: T, capacity: usize, allocator: A) -> Self {
            Self { top, below: Vec::with_capacity_in(capacity.saturating_sub(1), allocator) }
        }
        #[inline]
        fn from_vec(mut below: Vec<T, A>) -> Option<Self> {
            below.pop().map(|top| Self { top, below })
        }
        #[inline]
        fn into_vec(mut self) -> Vec<T, A> {
            self.below.push(self.top);
            self.below
        }
        #[inline]
        fn into_parts(self) -> (Vec<T, A>, Option<T>) {
            (self.below, Some(self.top))
        }
        #[inline]
        fn parts(&self) -> (&[T], &T) {
            (&self.below, &self.top)
        }
        #[inline]
        fn parts_mut(&mut self) -> (&mut [T], &mut T) {
            (&mut self.below, &mut self.top)
        }
        #[inline]
        fn push(&mut self, value: T) {
            self.below.push(std::mem::replace(&mut self.top, value));
        }
        #[inline]
        fn pop(&mut self) -> Option<T> {
            self.below.pop().map(|below| std::mem::replace(&mut self.top, below))
        }
        #[inline]
        fn truncate(&mut self, len: usize) {
            self.below.truncate(len);
            self.top = self.below.pop().expect("len is at least 1");
        }
        #[inline]
        fn keep_top(&mut self) {
            self.below.clear();
        }
        #[inline]
        fn vec(&self) -> (&Vec<T, A>, usize) {
            (&self.below, 1)
        }
        #[inline]
        fn vec_mut(&mut self) -> (&mut Vec<T, A>, usize) {
            (&mut self.below, 1)
        }
    }

    /// Everything in the vector, the top at its end.
    impl<T, A: Allocator> StackStorage<T, A> for Vec<T, A> {
        #[inline]
        fn clone_storage(&self) -> Self
        where
            T: Clone,
            A: Clone,
        {
            self.clone()
        }
        #[inline]
        fn new_in(value: T, capacity: usize, allocator: A) -> Self {
            let mut values = Vec::with_capacity_in(Ord::max(capacity, 1), allocator);
            values.push(value);
            values
        }
        #[inline]
        fn from_vec(values: Vec<T, A>) -> Option<Self> {
            (!values.is_empty()).then_some(values)
        }
        #[inline]
        fn into_vec(self) -> Vec<T, A> {
            self
        }
        #[inline]
        fn into_parts(self) -> (Vec<T, A>, Option<T>) {
            (self, None)
        }
        #[inline]
        fn parts(&self) -> (&[T], &T) {
            let (top, below) = self.split_last().expect("never empty");
            (below, top)
        }
        #[inline]
        fn parts_mut(&mut self) -> (&mut [T], &mut T) {
            let (top, below) = self.split_last_mut().expect("never empty");
            (below, top)
        }
        #[inline]
        fn push(&mut self, value: T) {
            Vec::push(self, value);
        }
        #[inline]
        fn pop(&mut self) -> Option<T> {
            if Vec::len(self) > 1 { Vec::pop(self) } else { None }
        }
        #[inline]
        fn truncate(&mut self, len: usize) {
            Vec::truncate(self, len);
        }
        #[inline]
        fn keep_top(&mut self) {
            let top = Vec::len(self) - 1;
            self.swap(0, top);
            Vec::truncate(self, 1);
        }
        #[inline]
        fn vec(&self) -> (&Vec<T, A>, usize) {
            (self, 0)
        }
        #[inline]
        fn vec_mut(&mut self) -> (&mut Vec<T, A>, usize) {
            (self, 0)
        }
    }
}

#[cfg(test)]
mod non_empty_stack_test {
    use super::*;
    use crate::non_empty_policy::Contiguous;

    fn push_and_pop<S: NonEmptyStackPolicy>() {
        let mut s = NonEmptyStackOf::<i32, S>::from(42);
        assert_eq!(s.len(), 1);
        assert_eq!(s.last(), &42);

        s.push(50);
        assert_eq!(s.len(), 2);
        assert_eq!(s.last(), &50);

        s.duplicate();
        assert_eq!(s.len(), 3);
        assert_eq!(s.last(), &50);

        assert_eq!(s.pop(), Some(50));
        assert_eq!(s.len(), 2);

        assert_eq!(s.pop(), Some(50));
        assert_eq!(s.len(), 1);

        assert_eq!(s.pop(), None);
        assert_eq!(s.len(), 1);
    }

    fn reads_from_the_bottom_to_the_top<S: NonEmptyStackPolicy>() {
        let mut s = NonEmptyStackOf::<i32, S>::from_vec(vec![1, 2, 3, 4]).unwrap();
        assert_eq!(*s, 4);
        assert_eq!(s.iter().copied().collect::<Vec<_>>(), [1, 2, 3, 4]);
        assert_eq!(s.iter().rev().copied().collect::<Vec<_>>(), [4, 3, 2, 1]);
        assert_eq!(s.iter_mut().rev().map(|v| *v).collect::<Vec<_>>(), [4, 3, 2, 1]);
        assert_eq!(s.clone().into_iter().rev().collect::<Vec<_>>(), [4, 3, 2, 1]);
        assert_eq!((s.get(0), s.get(3), s.get(4)), (Some(&1), Some(&4), None));
        assert_eq!(format!("{s:?}"), "[1, 2, 3, 4]");

        let [bottom, top] = s.try_get_many_mut([0, 3]).unwrap();
        std::mem::swap(bottom, top);
        assert!(s.try_get_many_mut([3, 3]).is_err());
        assert_eq!(s.into_values(), [4, 2, 3, 1]);
    }

    fn removes_but_keeps_one<S: NonEmptyStackPolicy>() {
        let new = || NonEmptyStackOf::<i32, S>::from_vec(vec![1, 2, 3, 4]).unwrap();

        let mut s = new();
        Truncate::truncate(&mut s, 2);
        assert_eq!((s.len(), *s), (2, 2));
        Truncate::truncate(&mut s, 0);
        assert_eq!((s.len(), *s), (1, 1));

        let mut s = new();
        s.clear_and_keep_last();
        assert_eq!((s.len(), *s), (1, 4));

        let mut s = new();
        s.clear_and_keep(9);
        assert_eq!((s.len(), *s), (1, 9));
        assert_eq!(s.replace(8), 9);

        assert!(NonEmptyStackOf::<i32, S>::from_vec(Vec::new()).is_none());
        let mut s = NonEmptyStackOf::<i32, S>::with_capacity(0, 8);
        assert!(s.capacity() >= 8);
        s.reserve(20);
        assert!(s.capacity() >= s.len() + 20);
    }

    #[test]
    fn replace_scope_does_not_push() {
        {
            let mut values = NonEmptyStack::from(1);
            for expected in [vec![1], vec![1, 2]] {
                values.replace_scope_fn(9, |values| {
                    assert_eq!(Last::last(values), Some(&9));
                    assert_eq!(Length::len(values), expected.len());
                });
                assert_eq!(values.iter().copied().collect::<Vec<_>>(), expected);
                Push::push(&mut values, 2);
            }
        }
        {
            let mut values = NonEmptyStackOf::<i32, Contiguous>::from(1);
            for expected in [vec![1], vec![1, 2]] {
                values.replace_scope_fn(9, |values| {
                    assert_eq!(Last::last(values), Some(&9));
                    assert_eq!(Length::len(values), expected.len());
                });
                assert_eq!(values.iter().copied().collect::<Vec<_>>(), expected);
                Push::push(&mut values, 2);
            }
        }
    }

    #[test]
    fn isolate() {
        push_and_pop::<Isolate>();
        reads_from_the_bottom_to_the_top::<Isolate>();
        removes_but_keeps_one::<Isolate>();
    }

    #[test]
    fn contiguous() {
        push_and_pop::<Contiguous>();
        reads_from_the_bottom_to_the_top::<Contiguous>();
        removes_but_keeps_one::<Contiguous>();
    }

    #[test]
    fn equal_whatever_the_policy() {
        let mut apart = NonEmptyStack::new(1);
        let mut together = NonEmptyStackOf::<i32, Contiguous>::from(1);
        assert_eq!(apart, together);
        apart.push(2);
        assert_ne!(apart, together);
        together.push(2);
        assert_eq!(apart, together);
    }
}
