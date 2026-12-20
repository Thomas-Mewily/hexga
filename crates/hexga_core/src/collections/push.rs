use super::*;
use core::{
    borrow::BorrowMut,
    marker::PhantomData,
    ops::{Deref, DerefMut},
};

pub trait Push<T> {
    type Output;
    /// Push an value and return it's index.
    fn push(&mut self, value: T) -> Self::Output;

    //fn push_mut(&mut self, value: T) -> &mut T { self.push_entry(value).1 }
    //fn push_entry(&mut self, value: T) -> (Self::Output, &mut T);

    /// Pushes a value and returns a mutable reference to the new last element.
    ///
    /// The returned element is **not** guaranteed to be the same as the pushed value, it's depend on the collection type.
    /// For [`Vec`] and [`VecDeque`] the returned element is the same as the pushed value, but not for the [`BinaryHeap`] that return the next element in the heap order.
    fn push_mut<'a, Idx>(&'a mut self, value: T) -> Option<Self::RefMut<'a>>
    where
        Self: LastMut<Idx, Output = T>,
        T: 'a,
    {
        Push::push(self, value);
        LastMut::last_mut(self)
    }

    /// Pushes a copy of the last value, for [`Dup`].
    /// Copy **must** be the same as the last value.
    /// Not checked by default (`T` may not be comparable): `debug_assert!` it when overriding, if possible.
    ///
    /// The same as [`Push::push`] by default. Override it if `push` changes the value it is given (the copy must
    /// stay the same), or to avoid computing again something already known for the last value.
    fn push_dup(&mut self, copy: T) -> Self::Output {
        self.push(copy)
    }

    /// Pushes `value`, calls `f` with the collection, then pops, even if `f` panics.
    ///
    /// ```
    /// use hexga_core::prelude::*;
    ///
    /// let mut stack = vec!["a"];
    /// stack.push_scope_fn("b", |b| {
    ///     assert_eq!(*b, ["a", "b"]);
    ///     b.push_scope_fn("c", |c| assert_eq!(*c, ["a", "b", "c"]));
    /// });
    /// assert_eq!(stack, ["a"]);
    /// ```
    /// With a guard instead of a function: [`Push::push_scope`].
    fn push_scope_fn<F, R>(&mut self, value: T, f: F) -> R
    where
        F: FnOnce(&mut Self) -> R,
        Self: Pop<T> + Sized,
    {
        f(&mut *self.push_scope(value))
    }

    /// Pushes `value`, popped when the guard is dropped. The guard derefs to the collection.
    ///
    /// ```
    /// use hexga_core::prelude::*;
    ///
    /// let mut stack = vec!["a"];
    /// {
    ///     let mut b = stack.push_scope("b");
    ///     let c = b.push_scope("c");
    ///     assert_eq!(*c, ["a", "b", "c"]);
    /// }
    /// assert_eq!(stack, ["a"]);
    /// ```
    /// With a function instead of a guard: [`Push::push_scope_fn`].
    #[must_use = "the value is popped when the guard is dropped"]
    fn push_scope(&mut self, value: T) -> ScopePush<&mut Self, Self, T>
    where
        Self: Pop<T> + Sized,
    {
        ScopePush::new(self, value)
    }

    /// Like [`Push::push_scope_fn`], but only guarantees that `value` is in the collection, where [`Push::push`] would put it:
    /// the previous last element may be missing during the scope. Everything is restored after it, even if `f` panics.
    ///
    /// Use it when only the new value matters. It is cheaper for the collections that can swap their last element with `value`
    /// instead of pushing and popping: a [`Vec`] doesn't grow (so it doesn't reallocate), unless it is empty.
    /// The others push and pop. So don't rely on the length or on the other elements during the scope.
    ///
    /// ```
    /// use hexga_core::prelude::*;
    ///
    /// let mut stack = vec!["a", "b"];
    /// stack.replace_scope_fn("c", |c| assert_eq!(c.last(), Some(&"c"))); // ["a", "c"] for a `Vec`
    /// assert_eq!(stack, ["a", "b"]);
    /// ```
    /// - With a guard instead of a function: [`Push::replace_scope`].
    /// - To keep the previous elements: [`Push::push_scope_fn`].
    /// - To replace the element at an index: [`GetMut::swap_scope_fn`].
    ///
    /// A collection customizes it with [`Push::push_or_replace`] and [`Push::pop_or_restore`].
    fn replace_scope_fn<F, R>(&mut self, value: T, f: F) -> R
    where
        F: FnOnce(&mut Self) -> R,
        Self: Pop<T> + Sized,
    {
        f(&mut *self.replace_scope(value))
    }

    /// Like [`Push::push_scope`], but only guarantees that `value` is in the collection:
    /// the previous last element may be missing until the guard is dropped, see [`Push::replace_scope_fn`].
    ///
    /// ```
    /// use hexga_core::prelude::*;
    ///
    /// let mut stack = vec!["a", "b"];
    /// {
    ///     let c = stack.replace_scope("c");
    ///     assert_eq!(c.last(), Some(&"c"));
    /// }
    /// assert_eq!(stack, ["a", "b"]);
    /// ```
    #[must_use = "the collection is restored when the guard is dropped"]
    fn replace_scope(&mut self, value: T) -> ScopeReplace<&mut Self, Self, T>
    where
        Self: Pop<T> + Sized,
    {
        ScopeReplace::new(self, value)
    }

    /// The beginning of [`Push::replace_scope_fn`]: adds `value`, either by replacing the last element (returned),
    /// or by pushing it (`None`). Undone by [`Push::pop_or_restore`].
    ///
    /// Pushes by default. Override it when replacing is cheaper.
    fn push_or_replace(&mut self, value: T) -> Option<T>
    where
        Self: Pop<T>,
    {
        self.push(value);
        None
    }

    /// The end of [`Push::replace_scope_fn`]: undoes [`Push::push_or_replace`], given what it returned.
    ///
    /// Pops the value, then pushes the replaced one back if there is one.
    /// Override it if the collection can refuse to pop (ex: it is never empty).
    fn pop_or_restore(&mut self, replaced: Option<T>)
    where
        Self: Pop<T>,
    {
        self.pop();
        if let Some(replaced) = replaced {
            self.push(replaced);
        }
    }
}

/// A value temporarily in a collection, maybe in place of its last element, which is restored when dropped
/// (see [`Push::replace_scope`]). It derefs to the collection.
///
/// `H` is how the collection is held: `&mut S`, or the collection itself for a singleton.
pub struct ScopeReplace<H, S, T>
where
    H: BorrowMut<S>,
    S: Push<T> + Pop<T>,
{
    stack: H,
    replaced: Option<T>,
    phantom: PhantomData<fn() -> S>,
}
impl<H, S, T> ScopeReplace<H, S, T>
where
    H: BorrowMut<S>,
    S: Push<T> + Pop<T>,
{
    /// Adds `value` in `stack` with [`Push::push_or_replace`], until the guard is dropped.
    pub fn new(mut stack: H, value: T) -> Self {
        let replaced = stack.borrow_mut().push_or_replace(value);
        Self { stack, replaced, phantom: PhantomData }
    }
}
impl<H, S, T> Drop for ScopeReplace<H, S, T>
where
    H: BorrowMut<S>,
    S: Push<T> + Pop<T>,
{
    fn drop(&mut self) {
        self.stack.borrow_mut().pop_or_restore(self.replaced.take());
    }
}
impl<H, S, T> Deref for ScopeReplace<H, S, T>
where
    H: BorrowMut<S>,
    S: Push<T> + Pop<T>,
{
    type Target = S;
    fn deref(&self) -> &S {
        self.stack.borrow()
    }
}
impl<H, S, T> DerefMut for ScopeReplace<H, S, T>
where
    H: BorrowMut<S>,
    S: Push<T> + Pop<T>,
{
    fn deref_mut(&mut self) -> &mut S {
        self.stack.borrow_mut()
    }
}

/// A value pushed on a stack, popped when dropped (see [`Push::push_scope`]). It derefs to the stack.
///
/// It calls [`Pop::pop`] once: what is pushed during the scope must also be popped during it,
/// and a [`BinaryHeap`] pops its greatest value, not the pushed one.
///
/// `H` is how the stack is held: `&mut S`, or the stack itself for a singleton.
pub struct ScopePush<H, S, T>
where
    H: BorrowMut<S>,
    S: Pop<T>,
{
    stack: H,
    phantom: PhantomData<(fn() -> S, fn() -> T)>,
}
impl<H, S, T> ScopePush<H, S, T>
where
    H: BorrowMut<S>,
    S: Push<T> + Pop<T>,
{
    /// Pushes `value` on `stack`, until the guard is dropped.
    pub fn new(mut stack: H, value: T) -> Self {
        Push::<T>::push(stack.borrow_mut(), value);
        Self { stack, phantom: PhantomData }
    }
}
impl<H, S, T> Drop for ScopePush<H, S, T>
where
    H: BorrowMut<S>,
    S: Pop<T>,
{
    fn drop(&mut self) {
        Pop::<T>::pop(self.stack.borrow_mut());
    }
}
impl<H, S, T> Deref for ScopePush<H, S, T>
where
    H: BorrowMut<S>,
    S: Pop<T>,
{
    type Target = S;
    fn deref(&self) -> &S {
        self.stack.borrow()
    }
}
impl<H, S, T> DerefMut for ScopePush<H, S, T>
where
    H: BorrowMut<S>,
    S: Pop<T>,
{
    fn deref_mut(&mut self) -> &mut S {
        self.stack.borrow_mut()
    }
}

pub trait TryPush<T>: Push<T> {
    type Error;
    /// Push an value and return it's index.
    fn try_push(&mut self, value: T) -> Result<Self::Output, Self::Error>;

    /// Pushes a value and returns a mutable reference to the new last element.
    ///
    /// The returned element is **not** guaranteed to be the same as the pushed value, it's depend on the collection type.
    /// For [`Vec`] and [`VecDeque`] the returned element is the same as the pushed value, but not for the [`BinaryHeap`] that return the next element in the heap order.
    fn try_push_mut<'a, Idx>(&'a mut self, value: T) -> Result<Option<Self::RefMut<'a>>, Self::Error>
    where
        Self: LastMut<Idx, Output = T>,
        T: 'a,
    {
        let _ = TryPush::try_push(self, value)?;
        Ok(LastMut::last_mut(self))
    }
}

pub trait PushFront<T> {
    type Output;
    /// Push an value and return it's index.
    fn push_front(&mut self, value: T) -> Self::Output;

    /// Pushes a value and returns a mutable reference to the new first element.
    ///
    /// The returned element is **not** guaranteed to be the same as the pushed value, it's depend on the collection type.
    fn push_front_mut<'a, Idx>(&'a mut self, value: T) -> Option<Self::RefMut<'a>>
    where
        Self: FirstMut<Idx, Output = T>,
        T: 'a,
    {
        PushFront::push_front(self, value);
        FirstMut::first_mut(self)
    }

    /// Pushes a copy of the first value at the front, for [`DupFirstBack`].
    /// Copy **must** be the same as the first value.
    /// Not checked by default (`T` may not be comparable): `debug_assert!` it when overriding, if possible.
    ///
    /// The same as [`PushFront::push_front`] by default. Override it if `push_front` changes the value it is given (the copy must
    /// stay the same), or to avoid computing again something already known for the first value.
    fn push_front_dup(&mut self, copy: T) -> Self::Output {
        self.push_front(copy)
    }
}
pub trait TryPushFront<T>: PushFront<T> {
    type Error;
    /// Push an value and return it's index.
    fn try_push_front(&mut self, value: T) -> Result<Self::Output, Self::Error>;

    /// Pushes a value and returns a mutable reference to the new first element.
    ///
    /// The returned element is **not** guaranteed to be the same as the pushed value, it's depend on the collection type.
    fn try_push_front_mut<'a, Idx>(&'a mut self, value: T) -> Result<Option<Self::RefMut<'a>>, Self::Error>
    where
        Self: FirstMut<Idx, Output = T>,
        T: 'a,
    {
        let _ = TryPushFront::try_push_front(self, value)?;
        Ok(FirstMut::first_mut(self))
    }
}

impl<T, A: Allocator> Push<T> for Vec<T, A> {
    type Output = usize;
    #[inline(always)]
    fn push(&mut self, value: T) -> Self::Output {
        let l = self.len();
        self.push(value);
        l
    }

    fn push_or_replace(&mut self, value: T) -> Option<T> {
        match self.last_mut() {
            Some(last) => Some(mem::replace(last, value)),
            None => {
                Push::push(self, value);
                None
            }
        }
    }
}
impl<T, A: Allocator> TryPush<T> for Vec<T, A> {
    type Error = (); // #proper_error
    fn try_push(&mut self, value: T) -> Result<Self::Output, Self::Error> {
        Ok(Push::push(self, value))
    }
}

impl<T> Push<T> for VecDeque<T> {
    type Output = usize;
    fn push(&mut self, value: T) -> Self::Output {
        let l = self.len();
        self.push_back(value);
        l
    }

    fn push_or_replace(&mut self, value: T) -> Option<T> {
        match self.back_mut() {
            Some(last) => Some(mem::replace(last, value)),
            None => {
                Push::push(self, value);
                None
            }
        }
    }
}
impl<T> TryPush<T> for VecDeque<T> {
    type Error = (); // #proper_error
    fn try_push(&mut self, value: T) -> Result<Self::Output, Self::Error> {
        Ok(self.push(value))
    }
}
impl<T> PushFront<T> for VecDeque<T> {
    type Output = usize;
    fn push_front(&mut self, value: T) -> Self::Output {
        self.push_front(value);
        0
    }
}
impl<T> TryPushFront<T> for VecDeque<T> {
    type Error = (); // #proper_error
    fn try_push_front(&mut self, value: T) -> Result<Self::Output, Self::Error> {
        Ok(self.push(value))
    }
}

impl<T> Push<T> for LinkedList<T> {
    type Output = ();
    fn push(&mut self, value: T) -> Self::Output {
        self.push_back(value);
    }

    fn push_or_replace(&mut self, value: T) -> Option<T> {
        match self.back_mut() {
            Some(last) => Some(mem::replace(last, value)),
            None => {
                Push::push(self, value);
                None
            }
        }
    }
}
impl<T> TryPush<T> for LinkedList<T> {
    type Error = ();

    #[allow(clippy::unit_arg)]
    fn try_push(&mut self, value: T) -> Result<Self::Output, Self::Error> {
        Ok(self.push(value))
    }
}
impl<T> PushFront<T> for LinkedList<T> {
    type Output = (); // #proper_error
    fn push_front(&mut self, value: T) -> Self::Output {
        self.push_front(value);
    }
}
impl<T> TryPushFront<T> for LinkedList<T> {
    type Error = (); // #proper_error

    #[allow(clippy::unit_arg)]
    fn try_push_front(&mut self, value: T) -> Result<Self::Output, Self::Error> {
        Ok(self.push(value))
    }
}

impl<T> Push<T> for BinaryHeap<T>
where
    T: Ord,
{
    type Output = ();
    fn push(&mut self, value: T) -> Self::Output {
        self.push(value);
    }
}
impl<T> TryPush<T> for BinaryHeap<T>
where
    T: Ord,
{
    type Error = (); // #proper_error

    #[allow(clippy::unit_arg)]
    fn try_push(&mut self, value: T) -> Result<Self::Output, Self::Error> {
        Ok(self.push(value))
    }
}

impl Push<char> for String {
    type Output = ();
    fn push(&mut self, value: char) -> Self::Output {
        self.push(value);
    }
}
impl TryPush<char> for String {
    type Error = (); // #proper_error

    #[allow(clippy::unit_arg)]
    fn try_push(&mut self, value: char) -> Result<Self::Output, Self::Error> {
        Ok(self.push(value))
    }
}

#[cfg(feature = "std")]
impl<'b> Push<&'b OsStr> for OsString {
    type Output = ();
    fn push(&mut self, value: &'b OsStr) -> Self::Output {
        self.push(value);
    }
}
#[cfg(feature = "std")]
impl<'b> TryPush<&'b OsStr> for OsString {
    type Error = (); // #proper_error

    #[allow(clippy::unit_arg)]
    fn try_push(&mut self, value: &'b OsStr) -> Result<Self::Output, Self::Error> {
        Ok(self.push(value))
    }
}

#[cfg(feature = "std")]
impl<P> Push<P> for PathBuf
where
    P: AsRef<Path>,
{
    type Output = ();
    fn push(&mut self, value: P) -> Self::Output {
        self.push(value);
    }
}
#[cfg(feature = "std")]
impl<P> TryPush<P> for PathBuf
where
    P: AsRef<Path>,
{
    type Error = (); // #proper_error

    #[allow(clippy::unit_arg)]
    fn try_push(&mut self, value: P) -> Result<Self::Output, Self::Error> {
        Ok(self.push(value))
    }
}

/*
Todo: Push /TryPush for Option & Result ?
*/
