use super::*;

pub mod prelude {
    pub use super::NonEmptyVec;
}

/// A vector that ALWAYS have at least one element.
///
/// The values are contiguous, so it derefs to a slice (`&[T]` / `&mut [T]`).
/// Unlike [`NonEmptyStack`], the last element is not stored apart.
///
/// ```
/// use hexga_core::prelude::*; // Push, Pop
/// use hexga_utils::prelude::*;
///
/// let mut values = NonEmptyVec::new(1);
/// values.push(2);
/// values.push(3);
///
/// // slice methods
/// values.reverse();
/// assert_eq!(*values, [3, 2, 1]);
///
/// // no `Option`, there is always a first and a last element
/// assert_eq!(values.first(), &3);
/// assert_eq!(values.last(), &1);
///
/// // the last element can't be removed
/// assert_eq!(values.pop(), Some(1));
/// assert_eq!(values.pop(), Some(2));
/// assert_eq!(values.pop(), None);
/// assert_eq!(*values, [3]);
/// ```
#[derive(Clone)]
pub struct NonEmptyVec<T, A: Allocator = AllocGlobal> {
    /// Never empty
    values: Vec<T, A>,
}

impl<T: Default, A: Allocator + Default> Default for NonEmptyVec<T, A> {
    fn default() -> Self {
        Self::new_in(T::default(), A::default())
    }
}

impl<T, A: Allocator> Deref for NonEmptyVec<T, A> {
    type Target = [T];
    fn deref(&self) -> &Self::Target {
        self.values.as_slice()
    }
}
impl<T, A: Allocator> DerefMut for NonEmptyVec<T, A> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.values.as_mut_slice()
    }
}

impl<T, A: Allocator> AsRef<[T]> for NonEmptyVec<T, A> {
    fn as_ref(&self) -> &[T] {
        self.values.as_slice()
    }
}
impl<T, A: Allocator> AsMut<[T]> for NonEmptyVec<T, A> {
    fn as_mut(&mut self) -> &mut [T] {
        self.values.as_mut_slice()
    }
}

impl<T, A: Allocator> TryFrom<Vec<T, A>> for NonEmptyVec<T, A> {
    type Error = ();
    fn try_from(value: Vec<T, A>) -> std::result::Result<Self, Self::Error> {
        Self::from_vec(value).ok_or(())
    }
}
impl<T, A: Allocator> From<NonEmptyVec<T, A>> for Vec<T, A> {
    fn from(value: NonEmptyVec<T, A>) -> Self {
        value.into_vec()
    }
}

impl<T> NonEmptyVec<T> {
    pub fn new(value: T) -> Self {
        Self::new_in(value, AllocGlobal::default())
    }
    pub fn with_capacity(value: T, capacity: usize) -> Self {
        Self::with_capacity_in(value, capacity, AllocGlobal::default())
    }
}

impl<T, A: Allocator> NonEmptyVec<T, A> {
    pub fn new_in(value: T, allocator: A) -> Self {
        Self::with_capacity_in(value, 1, allocator)
    }

    pub fn with_capacity_in(value: T, capacity: usize, allocator: A) -> Self {
        let mut values = Vec::with_capacity_in(capacity.max(1), allocator);
        values.push(value);
        Self { values }
    }

    /// `None` if the vector is empty.
    pub fn from_vec(values: Vec<T, A>) -> Option<Self> {
        (!values.is_empty()).then_some(Self { values })
    }

    pub fn into_vec(self) -> Vec<T, A> {
        self.values
    }

    /// The first element. Always exist.
    pub fn first(&self) -> &T {
        &self.values[0]
    }
    /// The first element. Always exist.
    pub fn first_mut(&mut self) -> &mut T {
        &mut self.values[0]
    }
    /// The last element. Always exist.
    pub fn last(&self) -> &T {
        &self.values[self.values.len() - 1]
    }
    /// The last element. Always exist.
    pub fn last_mut(&mut self) -> &mut T {
        let last = self.values.len() - 1;
        &mut self.values[last]
    }

    /// Clear the vector and keep the first element
    /// ```
    /// use hexga_utils::prelude::*;
    ///
    /// let mut values = NonEmptyVec::from_vec(vec![1,2,3,4]).unwrap();
    /// values.clear_and_keep_first();
    /// assert_eq!(*values, [1]);
    /// ```
    pub fn clear_and_keep_first(&mut self) {
        self.values.truncate(1);
    }

    /// Clear the vector and keep the last element
    /// ```
    /// use hexga_utils::prelude::*;
    ///
    /// let mut values = NonEmptyVec::from_vec(vec![1,2,3,4]).unwrap();
    /// values.clear_and_keep_last();
    /// assert_eq!(*values, [4]);
    /// ```
    pub fn clear_and_keep_last(&mut self) {
        let last = self.values.len() - 1;
        self.values.swap(0, last);
        self.values.truncate(1);
    }

    /// Clear the vector and keep passed value
    pub fn clear_and_keep(&mut self, value: T) {
        self.values.truncate(1);
        self.values[0] = value;
    }

    /// Clear the vector and keep defaut value
    pub fn clear(&mut self)
    where
        T: Default,
    {
        self.clear_and_keep(___());
    }
}

impl<T: std::fmt::Debug, A: Allocator> std::fmt::Debug for NonEmptyVec<T, A> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self.values.as_slice(), f)
    }
}

impl<T, U, A1: Allocator, A2: Allocator> PartialEq<NonEmptyVec<U, A2>> for NonEmptyVec<T, A1>
where
    T: PartialEq<U>,
{
    fn eq(&self, other: &NonEmptyVec<U, A2>) -> bool {
        self.values.as_slice() == other.values.as_slice()
    }
}
impl<T: Eq, A: Allocator> Eq for NonEmptyVec<T, A> {}

impl<T: PartialOrd, A1: Allocator, A2: Allocator> PartialOrd<NonEmptyVec<T, A2>> for NonEmptyVec<T, A1> {
    fn partial_cmp(&self, other: &NonEmptyVec<T, A2>) -> Option<std::cmp::Ordering> {
        self.values.as_slice().partial_cmp(other.values.as_slice())
    }
}
impl<T: Ord, A: Allocator> Ord for NonEmptyVec<T, A> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.values.as_slice().cmp(other.values.as_slice())
    }
}

impl<T: std::hash::Hash, A: Allocator> std::hash::Hash for NonEmptyVec<T, A> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::hash::Hash::hash(self.values.as_slice(), state)
    }
}

impl<T, A: Allocator> IntoIterator for NonEmptyVec<T, A> {
    type Item = T;
    type IntoIter = <Vec<T, A> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.values.into_iter()
    }
}
impl<'a, T, A: Allocator> IntoIterator for &'a NonEmptyVec<T, A> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.values.iter()
    }
}
impl<'a, T, A: Allocator> IntoIterator for &'a mut NonEmptyVec<T, A> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.values.iter_mut()
    }
}

impl<T, A: Allocator> Extend<T> for NonEmptyVec<T, A> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        self.values.extend(iter)
    }
}
impl<'a, T: Copy + 'a, A: Allocator> Extend<&'a T> for NonEmptyVec<T, A> {
    fn extend<I: IntoIterator<Item = &'a T>>(&mut self, iter: I) {
        self.values.extend(iter)
    }
}

impl<T, I: std::slice::SliceIndex<[T]>, A: Allocator> Index<I> for NonEmptyVec<T, A> {
    type Output = I::Output;

    #[inline(always)]
    #[track_caller]
    fn index(&self, index: I) -> &Self::Output {
        Index::index(self.values.as_slice(), index)
    }
}
impl<T, I: std::slice::SliceIndex<[T]>, A: Allocator> IndexMut<I> for NonEmptyVec<T, A> {
    #[inline(always)]
    #[track_caller]
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        IndexMut::index_mut(self.values.as_mut_slice(), index)
    }
}

impl<T, A: Allocator> CollectionBijective for NonEmptyVec<T, A> {}

impl<T, Output: ?Sized, A: Allocator> Collection<Output> for NonEmptyVec<T, A>
where
    [T]: Collection<Output>,
{
    type Ref<'a>
        = <[T] as Collection<Output>>::Ref<'a>
    where
        Self: 'a,
        Output: 'a;
}
impl<T, Output: ?Sized, A: Allocator> CollectionMut<Output> for NonEmptyVec<T, A>
where
    [T]: CollectionMut<Output>,
{
    type RefMut<'a>
        = <[T] as CollectionMut<Output>>::RefMut<'a>
    where
        Self: 'a,
        Output: 'a;
}

impl<Idx, T, A: Allocator> CollectionIndex<Idx> for NonEmptyVec<T, A>
where
    [T]: CollectionIndex<Idx>,
{
    type Output = <[T] as CollectionIndex<Idx>>::Output;
    type Ref<'a>
        = <[T] as CollectionIndex<Idx>>::Ref<'a>
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<Idx, T, A: Allocator> CollectionIndexMut<Idx> for NonEmptyVec<T, A>
where
    [T]: CollectionIndexMut<Idx>,
{
    type OutputMut = <[T] as CollectionIndexMut<Idx>>::OutputMut;
    type RefMut<'a>
        = <[T] as CollectionIndexMut<Idx>>::RefMut<'a>
    where
        Self: 'a,
        Self::OutputMut: 'a;
}

impl<Idx, T, A: Allocator> Get<Idx> for NonEmptyVec<T, A>
where
    [T]: Get<Idx>,
{
    #[inline(always)]
    fn get<'a>(&'a self, index: Idx) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        Get::get(self.values.as_slice(), index)
    }
    #[track_caller]
    #[inline(always)]
    unsafe fn get_unchecked<'a>(&'a self, index: Idx) -> Self::Ref<'a>
    where
        Self::Output: 'a,
    {
        unsafe { Get::get_unchecked(self.values.as_slice(), index) }
    }
}
impl<Idx, T, A: Allocator> TryGet<Idx> for NonEmptyVec<T, A>
where
    [T]: TryGet<Idx>,
{
    type Error = <[T] as TryGet<Idx>>::Error;
    #[inline(always)]
    fn try_get<'a>(&'a self, index: Idx) -> Result<Self::Ref<'a>, Self::Error>
    where
        Self::Output: 'a,
    {
        TryGet::try_get(self.values.as_slice(), index)
    }
}
impl<Idx, T, A: Allocator> GetMut<Idx> for NonEmptyVec<T, A>
where
    [T]: GetMut<Idx>,
{
    #[inline(always)]
    fn get_mut<'a>(&'a mut self, index: Idx) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        GetMut::get_mut(self.values.as_mut_slice(), index)
    }
    #[inline(always)]
    unsafe fn get_unchecked_mut<'a>(&'a mut self, index: Idx) -> Self::RefMut<'a>
    where
        Self::OutputMut: 'a,
    {
        unsafe { GetMut::get_unchecked_mut(self.values.as_mut_slice(), index) }
    }
}
impl<Idx, T, A: Allocator> TryGetMut<Idx> for NonEmptyVec<T, A>
where
    [T]: TryGetMut<Idx>,
{
    #[inline(always)]
    fn try_get_mut<'a>(&'a mut self, index: Idx) -> Result<Self::RefMut<'a>, Self::Error>
    where
        Self::OutputMut: 'a,
    {
        TryGetMut::try_get_mut(self.values.as_mut_slice(), index)
    }
}
impl<Idx, T, A: Allocator> GetManyMut<Idx> for NonEmptyVec<T, A>
where
    [T]: GetManyMut<Idx>,
{
    #[track_caller]
    #[inline(always)]
    unsafe fn get_many_unchecked_mut<'a, const N: usize>(&'a mut self, indices: [Idx; N]) -> [Self::RefMut<'a>; N]
    where
        Self::OutputMut: 'a,
    {
        unsafe { GetManyMut::get_many_unchecked_mut(self.values.as_mut_slice(), indices) }
    }
    #[inline(always)]
    fn try_get_many_mut<'a, const N: usize>(&'a mut self, indices: [Idx; N]) -> Result<[Self::RefMut<'a>; N], ManyMutError>
    where
        Self::OutputMut: 'a,
    {
        GetManyMut::try_get_many_mut(self.values.as_mut_slice(), indices)
    }
    #[inline(always)]
    fn get_many_mut<'a, const N: usize>(&'a mut self, indices: [Idx; N]) -> Option<[Self::RefMut<'a>; N]>
    where
        Self::OutputMut: 'a,
    {
        GetManyMut::get_many_mut(self.values.as_mut_slice(), indices)
    }
}

impl<T, A: Allocator> First<usize> for NonEmptyVec<T, A> {
    fn first<'a>(&'a self) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        Some(NonEmptyVec::first(self))
    }
}
impl<T, A: Allocator> FirstMut<usize> for NonEmptyVec<T, A> {
    fn first_mut<'a>(&'a mut self) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        Some(NonEmptyVec::first_mut(self))
    }
}
impl<T, A: Allocator> Last<usize> for NonEmptyVec<T, A> {
    fn last<'a>(&'a self) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        Some(NonEmptyVec::last(self))
    }
}
impl<T, A: Allocator> LastMut<usize> for NonEmptyVec<T, A> {
    fn last_mut<'a>(&'a mut self) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        Some(NonEmptyVec::last_mut(self))
    }
}

impl<T, A: Allocator> Push<T> for NonEmptyVec<T, A> {
    type Output = usize;
    /// Push a value and return its index.
    fn push(&mut self, value: T) -> Self::Output {
        Push::push(&mut self.values, value)
    }

    fn push_or_replace(&mut self, value: T) -> Option<T> {
        Some(std::mem::replace(NonEmptyVec::last_mut(self), value))
    }
    fn pop_or_restore(&mut self, replaced: Option<T>) {
        match replaced {
            Some(replaced) => *NonEmptyVec::last_mut(self) = replaced,
            None => drop(Pop::pop(self)),
        }
    }
}
impl<T, A: Allocator> Pop<T> for NonEmptyVec<T, A> {
    /// Removes the last element and returns it, or [`None`] if it is the only one.
    fn pop(&mut self) -> Option<T> {
        if self.values.len() > 1 { self.values.pop() } else { None }
    }
}
impl<T, A: Allocator> Remove<usize> for NonEmptyVec<T, A> {
    type Output = T;
    /// Removes the element at `index` (shifting the ones after it), or [`None`] if it is out of bounds or the only one.
    fn remove(&mut self, index: usize) -> Option<Self::Output> {
        if self.values.len() > 1 { Remove::remove(&mut self.values, index) } else { None }
    }
}

impl<T, A: Allocator> Length for NonEmptyVec<T, A> {
    fn len(&self) -> usize {
        self.values.len()
    }
    fn is_empty(&self) -> bool {
        false
    }
    fn is_not_empty(&self) -> bool {
        true
    }
}
impl<T, A: Allocator> Capacity<T> for NonEmptyVec<T, A> {
    fn capacity(&self) -> usize {
        self.values.capacity()
    }
}
impl<T> WithCapacity for NonEmptyVec<T> {
    type Param = T;
    fn with_capacity_and_param(capacity: usize, value: Self::Param) -> Self {
        Self::with_capacity(value, capacity)
    }
}
impl<T, A: Allocator> Reserve<T> for NonEmptyVec<T, A> {
    type Error = std::collections::TryReserveError;

    fn reserve(&mut self, additional: usize) {
        self.values.reserve(additional);
    }
    fn reserve_exact(&mut self, additional: usize) {
        self.values.reserve_exact(additional);
    }

    fn try_reserve(&mut self, additional: usize) -> Result<(), std::collections::TryReserveError> {
        self.values.try_reserve(additional)
    }
    fn try_reserve_exact(&mut self, additional: usize) -> Result<(), std::collections::TryReserveError> {
        self.values.try_reserve_exact(additional)
    }
}
impl<T, A: Allocator> Truncate<T> for NonEmptyVec<T, A> {
    /// Keeps the first `len` elements, and at least one.
    fn truncate(&mut self, len: usize) {
        self.values.truncate(len.max(1));
    }
}
impl<T, A: Allocator> Shrink<T> for NonEmptyVec<T, A> {
    fn shrink_to_fit(&mut self) {
        self.values.shrink_to_fit();
    }
    fn shrink_to(&mut self, min_capacity: usize) {
        self.values.shrink_to(min_capacity);
    }
}

#[cfg(feature = "serde")]
impl<T: Serialize, A: Allocator> Serialize for NonEmptyVec<T, A> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.values.as_slice().serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, T: Deserialize<'de>> Deserialize<'de> for NonEmptyVec<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Self::from_vec(Vec::<T>::deserialize(deserializer)?).ok_or_else(|| serde::de::Error::invalid_length(0, &"at least one element"))
    }
}

#[cfg(test)]
mod non_empty_vec_test {
    use super::*;

    #[test]
    fn replace_scope_does_not_push() {
        {
            let mut values = NonEmptyVec::try_from(vec![1]).unwrap();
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
    fn push_pop() {
        let mut v = NonEmptyVec::new(42);
        assert_eq!(v.len(), 1);
        assert_eq!(v.last(), &42);

        assert_eq!(v.push(50), 1);
        assert_eq!(v.len(), 2);
        assert_eq!(v.first(), &42);
        assert_eq!(v.last(), &50);

        assert_eq!(v.pop(), Some(50));
        assert_eq!(v.pop(), None);
        assert_eq!(*v, [42]);
    }

    #[test]
    fn from_vec() {
        assert_eq!(NonEmptyVec::<i32>::from_vec(vec![]), None);
        assert_eq!(NonEmptyVec::try_from(Vec::<i32>::new()), Err(()));

        let v = NonEmptyVec::from_vec(vec![1, 2, 3]).unwrap();
        assert_eq!(Vec::from(v), vec![1, 2, 3]);
    }

    #[test]
    fn deref_slice() {
        let mut v = NonEmptyVec::from_vec(vec![3, 1, 2]).unwrap();
        v.sort();
        assert_eq!(*v, [1, 2, 3]);
        assert_eq!(v[1..], [2, 3]);

        for x in &mut v {
            *x *= 10;
        }
        assert_eq!(v.iter().sum::<i32>(), 60);
        assert_eq!(v.get(5), None);
    }

    #[test]
    fn never_empty() {
        let mut v = NonEmptyVec::from_vec(vec![1, 2, 3]).unwrap();

        v.truncate(0);
        assert_eq!(*v, [1]);

        assert_eq!(v.remove(0), None);
        assert_eq!(*v, [1]);

        v.extend([2, 3]);
        assert_eq!(v.remove(1), Some(2));
        assert_eq!(v.remove(5), None);
        assert_eq!(*v, [1, 3]);

        v.clear();
        assert_eq!(*v, [0]);

        assert!(!v.is_empty());
    }
}
