use super::*;
use crate::non_empty_policy::{Contiguous, Isolate};
use storage::{ApartQueue, QueueStorage};
use std::collections::{VecDeque, vec_deque};

pub mod prelude {
    pub use super::{NonEmptyVecDeque, NonEmptyVecDequeOf};
}

/// How a [`NonEmptyVecDequeOf`] stores its elements: [`Isolate`] or [`Contiguous`].
pub trait NonEmptyVecDequePolicy {
    /// What the queue is made of.
    type Storage<T>: QueueStorage<T>;
}
impl NonEmptyVecDequePolicy for Isolate {
    type Storage<T> = ApartQueue<T>;
}
impl NonEmptyVecDequePolicy for Contiguous {
    type Storage<T> = VecDeque<T>;
}

/// A double-ended queue that ALWAYS has at least one element, with its front stored apart ([`Isolate`]): see
/// [`NonEmptyVecDequeOf`].
pub type NonEmptyVecDeque<T> = NonEmptyVecDequeOf<T, Isolate>;

/// A double-ended queue that ALWAYS has at least one element, stored the way of the policy `S`:
///
/// - [`Isolate`] (the default, see [`NonEmptyVecDeque`]): the front apart, and a `VecDeque` of the ones after it.
/// - [`Contiguous`]: everything in a `VecDeque`, readable through [`AsRef`], and it always allocates.
///
/// [`Deref`] gives the front. [`PopFront`] and [`Pop`] never remove the last element: they return `None` instead.
///
/// ```
/// use hexga_utils::prelude::*;
/// use hexga_core::prelude::*;
///
/// let mut queue = NonEmptyVecDeque::new(1);
/// queue.push(2);
/// queue.push_front(0);
/// assert_eq!(*queue, 0);
/// assert_eq!(queue.pop_front(), Some(0));
/// assert_eq!(queue.pop_front(), Some(1));
/// // The last one stays.
/// assert_eq!(queue.pop_front(), None);
/// assert_eq!(*queue, 2);
/// ```
pub struct NonEmptyVecDequeOf<T, S: NonEmptyVecDequePolicy = Isolate> {
    storage: S::Storage<T>,
}

impl<T: Default, S: NonEmptyVecDequePolicy> Default for NonEmptyVecDequeOf<T, S> {
    fn default() -> Self {
        Self::from(T::default())
    }
}
impl<T: Clone, S: NonEmptyVecDequePolicy> Clone for NonEmptyVecDequeOf<T, S> {
    fn clone(&self) -> Self {
        Self { storage: self.storage.clone_storage() }
    }
}
/// Listed from the front to the back.
impl<T: std::fmt::Debug, S: NonEmptyVecDequePolicy> std::fmt::Debug for NonEmptyVecDequeOf<T, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
/// The same values, whatever the policies.
impl<T: PartialEq, S: NonEmptyVecDequePolicy, S2: NonEmptyVecDequePolicy> PartialEq<NonEmptyVecDequeOf<T, S2>> for NonEmptyVecDequeOf<T, S> {
    fn eq(&self, other: &NonEmptyVecDequeOf<T, S2>) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter())
    }
}
impl<T: Eq, S: NonEmptyVecDequePolicy> Eq for NonEmptyVecDequeOf<T, S> {}
/// Compared from the front to the back.
impl<T: PartialOrd, S: NonEmptyVecDequePolicy> PartialOrd for NonEmptyVecDequeOf<T, S> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.iter().partial_cmp(other.iter())
    }
}
impl<T: Ord, S: NonEmptyVecDequePolicy> Ord for NonEmptyVecDequeOf<T, S> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.iter().cmp(other.iter())
    }
}
impl<T: std::hash::Hash, S: NonEmptyVecDequePolicy> std::hash::Hash for NonEmptyVecDequeOf<T, S> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.len().hash(state);
        self.iter().for_each(|value| value.hash(state));
    }
}

/// The front.
impl<T, S: NonEmptyVecDequePolicy> Deref for NonEmptyVecDequeOf<T, S> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        self.storage.parts().0
    }
}
impl<T, S: NonEmptyVecDequePolicy> DerefMut for NonEmptyVecDequeOf<T, S> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.storage.parts_mut().0
    }
}

impl<T> AsRef<VecDeque<T>> for NonEmptyVecDequeOf<T, Contiguous> {
    fn as_ref(&self) -> &VecDeque<T> {
        &self.storage
    }
}

impl<T, S: NonEmptyVecDequePolicy> TryFrom<VecDeque<T>> for NonEmptyVecDequeOf<T, S> {
    type Error = ();
    fn try_from(value: VecDeque<T>) -> std::result::Result<Self, Self::Error> {
        Self::from_vec_deque(value).ok_or(())
    }
}

impl<T, S: NonEmptyVecDequePolicy> From<T> for NonEmptyVecDequeOf<T, S> {
    fn from(front: T) -> Self {
        Self::with_capacity(front, 1)
    }
}

impl<T> NonEmptyVecDequeOf<T, Isolate> {
    /// With [`Contiguous`], use [`From`].
    pub const fn new(front: T) -> Self {
        Self { storage: ApartQueue::new_apart(front) }
    }
}

#[allow(clippy::len_without_is_empty)]
impl<T, S: NonEmptyVecDequePolicy> NonEmptyVecDequeOf<T, S> {
    /// `capacity` counts the front.
    pub fn with_capacity(front: T, capacity: usize) -> Self {
        Self { storage: <S::Storage<T> as QueueStorage<T>>::new(front, capacity) }
    }

    /// `None` if it is empty.
    pub fn from_vec_deque(values: VecDeque<T>) -> Option<Self> {
        <S::Storage<T> as QueueStorage<T>>::from_deque(values).map(|storage| Self { storage })
    }

    pub fn len(&self) -> usize {
        self.storage.len()
    }

    /// Removes everything but the front.
    pub fn clear_and_keep_front(&mut self) {
        self.storage.keep_front();
    }
    /// Removes everything, and keeps this value.
    pub fn clear_and_keep(&mut self, value: T) {
        **self = value;
        self.storage.keep_front();
    }

    /// Replaces the front, and returns the old one.
    pub fn replace_front(&mut self, value: T) -> T {
        std::mem::replace(&mut **self, value)
    }

    /// From the front to the back.
    pub fn iter(&self) -> NonEmptyVecDequeIter<'_, T> {
        let (front, after) = self.storage.parts();
        std::iter::once(front).chain(after)
    }
    /// From the front to the back.
    pub fn iter_mut(&mut self) -> NonEmptyVecDequeIterMut<'_, T> {
        let (front, after) = self.storage.parts_mut();
        std::iter::once(front).chain(after)
    }

    /// From the front to the back.
    pub fn into_values(self) -> VecDeque<T> {
        self.storage.into_deque()
    }
}

pub type NonEmptyVecDequeIter<'a, T> = std::iter::Chain<std::iter::Once<&'a T>, vec_deque::Iter<'a, T>>;
pub type NonEmptyVecDequeIterMut<'a, T> = std::iter::Chain<std::iter::Once<&'a mut T>, vec_deque::IterMut<'a, T>>;
pub type NonEmptyVecDequeIntoIter<T> = std::iter::Chain<std::iter::Once<T>, vec_deque::IntoIter<T>>;

impl<T, S: NonEmptyVecDequePolicy> IntoIterator for NonEmptyVecDequeOf<T, S> {
    type Item = T;
    type IntoIter = NonEmptyVecDequeIntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        let (front, after) = self.storage.into_parts();
        std::iter::once(front).chain(after)
    }
}
impl<'a, T, S: NonEmptyVecDequePolicy> IntoIterator for &'a NonEmptyVecDequeOf<T, S> {
    type Item = &'a T;
    type IntoIter = NonEmptyVecDequeIter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl<'a, T, S: NonEmptyVecDequePolicy> IntoIterator for &'a mut NonEmptyVecDequeOf<T, S> {
    type Item = &'a mut T;
    type IntoIter = NonEmptyVecDequeIterMut<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl<T, S: NonEmptyVecDequePolicy> Length for NonEmptyVecDequeOf<T, S> {
    fn len(&self) -> usize {
        NonEmptyVecDequeOf::len(self)
    }
}

/// At the back.
impl<T, S: NonEmptyVecDequePolicy> Push<T> for NonEmptyVecDequeOf<T, S> {
    type Output = ();
    fn push(&mut self, value: T) {
        self.storage.push_back(value);
    }

    fn push_or_replace(&mut self, value: T) -> Option<T> {
        Some(std::mem::replace(LastMut::last_mut(self).expect("never empty"), value))
    }
    fn pop_or_restore(&mut self, replaced: Option<T>) {
        match replaced {
            Some(replaced) => *LastMut::last_mut(self).expect("never empty") = replaced,
            None => drop(Pop::pop(self)),
        }
    }
}
impl<T, S: NonEmptyVecDequePolicy> PushFront<T> for NonEmptyVecDequeOf<T, S> {
    type Output = ();
    fn push_front(&mut self, value: T) {
        self.storage.push_front(value);
    }
}
/// From the back. `None` when only one element is left: it is kept.
impl<T, S: NonEmptyVecDequePolicy> Pop<T> for NonEmptyVecDequeOf<T, S> {
    fn pop(&mut self) -> Option<T> {
        self.storage.pop_back()
    }
}
/// `None` when only one element is left: it is kept.
impl<T, S: NonEmptyVecDequePolicy> PopFront<T> for NonEmptyVecDequeOf<T, S> {
    fn pop_front(&mut self) -> Option<T> {
        self.storage.pop_front()
    }
}

impl<T, S: NonEmptyVecDequePolicy> Collection<T> for NonEmptyVecDequeOf<T, S> {
    type Ref<'a>
        = &'a T
    where
        Self: 'a,
        T: 'a;
}
impl<T, S: NonEmptyVecDequePolicy> CollectionMut<T> for NonEmptyVecDequeOf<T, S> {
    type RefMut<'a>
        = &'a mut T
    where
        Self: 'a,
        T: 'a;
}
impl<T, S: NonEmptyVecDequePolicy> CollectionBijective for NonEmptyVecDequeOf<T, S> {}

impl<T, S: NonEmptyVecDequePolicy> CollectionIndex<usize> for NonEmptyVecDequeOf<T, S> {
    type Output = T;
    type Ref<'a>
        = &'a T
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<T, S: NonEmptyVecDequePolicy> CollectionIndexMut<usize> for NonEmptyVecDequeOf<T, S> {
    type OutputMut = Self::Output;
    type RefMut<'a>
        = &'a mut T
    where
        Self: 'a,
        Self::OutputMut: 'a;
}

/// `0` is the front.
impl<T, S: NonEmptyVecDequePolicy> Get<usize> for NonEmptyVecDequeOf<T, S> {
    #[inline(always)]
    fn get<'a>(&'a self, index: usize) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.storage.get(index)
    }
}
/// `0` is the front.
impl<T, S: NonEmptyVecDequePolicy> GetMut<usize> for NonEmptyVecDequeOf<T, S> {
    #[inline(always)]
    fn get_mut<'a>(&'a mut self, index: usize) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        self.storage.get_mut(index)
    }
}
impl<T, S: NonEmptyVecDequePolicy> Index<usize> for NonEmptyVecDequeOf<T, S> {
    type Output = T;
    #[track_caller]
    fn index(&self, index: usize) -> &Self::Output {
        self.get(index).expect("invalid index")
    }
}
impl<T, S: NonEmptyVecDequePolicy> IndexMut<usize> for NonEmptyVecDequeOf<T, S> {
    #[track_caller]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        self.get_mut(index).expect("invalid index")
    }
}

impl<T, S: NonEmptyVecDequePolicy> First<usize> for NonEmptyVecDequeOf<T, S> {
    fn first<'a>(&'a self) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        Some(self)
    }
}
impl<T, S: NonEmptyVecDequePolicy> FirstMut<usize> for NonEmptyVecDequeOf<T, S> {
    fn first_mut<'a>(&'a mut self) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        Some(self)
    }
}
impl<T, S: NonEmptyVecDequePolicy> Last<usize> for NonEmptyVecDequeOf<T, S> {
    fn last<'a>(&'a self) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.storage.get(self.len() - 1)
    }
}
impl<T, S: NonEmptyVecDequePolicy> LastMut<usize> for NonEmptyVecDequeOf<T, S> {
    fn last_mut<'a>(&'a mut self) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        let last = self.len() - 1;
        self.storage.get_mut(last)
    }
}

/// Not reachable from outside: the policies are only [`Isolate`] and [`Contiguous`].
mod storage {
    use super::*;

    /// What a double ended queue is made of. It is never empty.
    pub trait QueueStorage<T>: Sized {
        fn clone_storage(&self) -> Self
        where
            T: Clone;
        fn new(front: T, capacity: usize) -> Self;
        fn from_deque(values: VecDeque<T>) -> Option<Self>;
        fn into_deque(self) -> VecDeque<T>;
        /// The front, and what is after it.
        fn into_parts(self) -> (T, VecDeque<T>);
        fn parts(&self) -> (&T, vec_deque::Iter<'_, T>);
        fn parts_mut(&mut self) -> (&mut T, vec_deque::IterMut<'_, T>);
        fn len(&self) -> usize;
        fn get(&self, index: usize) -> Option<&T>;
        fn get_mut(&mut self, index: usize) -> Option<&mut T>;
        fn push_back(&mut self, value: T);
        fn push_front(&mut self, value: T);
        /// `None` when only one element is left: it is kept.
        fn pop_back(&mut self) -> Option<T>;
        /// `None` when only one element is left: it is kept.
        fn pop_front(&mut self) -> Option<T>;
        /// Removes everything but the front.
        fn keep_front(&mut self);
    }

    /// The front apart from the ones after it.
    pub struct ApartQueue<T> {
        front: T,
        after: VecDeque<T>,
    }
    impl<T> ApartQueue<T> {
        pub const fn new_apart(front: T) -> Self {
            Self { front, after: VecDeque::new() }
        }
    }
    impl<T> QueueStorage<T> for ApartQueue<T> {
        fn clone_storage(&self) -> Self
        where
            T: Clone,
        {
            Self { front: self.front.clone(), after: self.after.clone() }
        }
        fn new(front: T, capacity: usize) -> Self {
            Self { front, after: VecDeque::with_capacity(capacity.saturating_sub(1)) }
        }
        fn from_deque(mut after: VecDeque<T>) -> Option<Self> {
            after.pop_front().map(|front| Self { front, after })
        }
        fn into_deque(mut self) -> VecDeque<T> {
            self.after.push_front(self.front);
            self.after
        }
        fn into_parts(self) -> (T, VecDeque<T>) {
            (self.front, self.after)
        }
        fn parts(&self) -> (&T, vec_deque::Iter<'_, T>) {
            (&self.front, self.after.iter())
        }
        fn parts_mut(&mut self) -> (&mut T, vec_deque::IterMut<'_, T>) {
            (&mut self.front, self.after.iter_mut())
        }
        fn len(&self) -> usize {
            self.after.len() + 1
        }
        fn get(&self, index: usize) -> Option<&T> {
            match index {
                0 => Some(&self.front),
                _ => self.after.get(index - 1),
            }
        }
        fn get_mut(&mut self, index: usize) -> Option<&mut T> {
            match index {
                0 => Some(&mut self.front),
                _ => self.after.get_mut(index - 1),
            }
        }
        fn push_back(&mut self, value: T) {
            self.after.push_back(value);
        }
        fn push_front(&mut self, value: T) {
            self.after.push_front(std::mem::replace(&mut self.front, value));
        }
        fn pop_back(&mut self) -> Option<T> {
            self.after.pop_back()
        }
        fn pop_front(&mut self) -> Option<T> {
            self.after.pop_front().map(|next| std::mem::replace(&mut self.front, next))
        }
        fn keep_front(&mut self) {
            self.after.clear();
        }
    }

    /// Everything in the deque.
    impl<T> QueueStorage<T> for VecDeque<T> {
        fn clone_storage(&self) -> Self
        where
            T: Clone,
        {
            self.clone()
        }
        fn new(front: T, capacity: usize) -> Self {
            let mut values = VecDeque::with_capacity(Ord::max(capacity, 1));
            VecDeque::push_back(&mut values, front);
            values
        }
        fn from_deque(values: VecDeque<T>) -> Option<Self> {
            (!values.is_empty()).then_some(values)
        }
        fn into_deque(self) -> VecDeque<T> {
            self
        }
        fn into_parts(mut self) -> (T, VecDeque<T>) {
            let front = VecDeque::pop_front(&mut self).expect("never empty");
            (front, self)
        }
        fn parts(&self) -> (&T, vec_deque::Iter<'_, T>) {
            (self.front().expect("never empty"), self.range(1..))
        }
        fn parts_mut(&mut self) -> (&mut T, vec_deque::IterMut<'_, T>) {
            let mut values = self.iter_mut();
            let front = values.next().expect("never empty");
            (front, values)
        }
        fn len(&self) -> usize {
            VecDeque::len(self)
        }
        fn get(&self, index: usize) -> Option<&T> {
            VecDeque::get(self, index)
        }
        fn get_mut(&mut self, index: usize) -> Option<&mut T> {
            VecDeque::get_mut(self, index)
        }
        fn push_back(&mut self, value: T) {
            VecDeque::push_back(self, value);
        }
        fn push_front(&mut self, value: T) {
            VecDeque::push_front(self, value);
        }
        fn pop_back(&mut self) -> Option<T> {
            if VecDeque::len(self) > 1 { VecDeque::pop_back(self) } else { None }
        }
        fn pop_front(&mut self) -> Option<T> {
            if VecDeque::len(self) > 1 { VecDeque::pop_front(self) } else { None }
        }
        fn keep_front(&mut self) {
            VecDeque::truncate(self, 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keeps_at_least_one<S: NonEmptyVecDequePolicy>() {
        let mut queue = NonEmptyVecDequeOf::<char, S>::from('a');
        assert_eq!(Pop::pop(&mut queue), None);
        assert_eq!(PopFront::pop_front(&mut queue), None);
        Push::push(&mut queue, 'b');
        Push::push(&mut queue, 'c');
        assert_eq!(queue.len(), 3);
        assert_eq!(queue.iter().copied().collect::<String>(), "abc");
        assert_eq!(queue.iter().rev().copied().collect::<String>(), "cba");
        assert_eq!(queue.iter_mut().map(|v| *v).collect::<String>(), "abc");
        assert_eq!(queue.last(), Some(&'c'));
        assert_eq!(queue.get(1), Some(&'b'));
        assert_eq!(queue.get(3), None);
        assert_eq!(Pop::pop(&mut queue), Some('c'));
        assert_eq!(PopFront::pop_front(&mut queue), Some('a'));
        assert_eq!(*queue, 'b');
        assert_eq!(queue.into_values().into_iter().collect::<String>(), "b");
    }

    fn fronts<S: NonEmptyVecDequePolicy>() {
        assert!(NonEmptyVecDequeOf::<i32, S>::from_vec_deque(VecDeque::new()).is_none());
        let mut queue = NonEmptyVecDequeOf::<i32, S>::from_vec_deque(VecDeque::from([1, 2, 3])).unwrap();
        PushFront::push_front(&mut queue, 0);
        assert_eq!((*queue, queue.len()), (0, 4));
        assert_eq!(queue.replace_front(9), 0);
        assert_eq!(format!("{queue:?}"), "[9, 1, 2, 3]");
        queue.clear_and_keep_front();
        let copy = queue.clone();
        assert_eq!(copy, queue);
        assert_eq!(queue.into_iter().collect::<Vec<_>>(), [9]);
    }

    #[test]
    fn replace_scope_does_not_push() {
        {
            let mut values = NonEmptyVecDeque::from(1);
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
            let mut values = NonEmptyVecDequeOf::<i32, Contiguous>::from(1);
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
        keeps_at_least_one::<Isolate>();
        fronts::<Isolate>();
    }

    #[test]
    fn contiguous() {
        keeps_at_least_one::<Contiguous>();
        fronts::<Contiguous>();
    }
}
