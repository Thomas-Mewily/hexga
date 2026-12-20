use super::*;
use core::ops::{Add, Mul};

/// Pushes a value computed from the last one: relative to it, instead of replacing it.
///
/// ```
/// use hexga_core::prelude::*;
///
/// let mut scales = vec![2];
/// scales.push_mul(5);
/// scales.push_add(1);
/// assert_eq!(scales, [2, 10, 11]);
/// ```
///
/// On a stack of matrices, `push_mul(local)` enters a space relative to the current one.
///
/// `Idx` is the index of [`Last`], found by the compiler. If the collection has many of them (one stack per type of value),
/// it must be given: `PushFromLast::<_, Mat4>::push_mul(&mut stacks, matrix)`.
pub trait PushFromLast<T, Idx>: Push<T> {
    /// Pushes the value returned by `f`, called with the last value (`None` if there is none).
    fn push_from_last<F>(&mut self, f: F) -> Self::Output
    where
        F: FnOnce(Option<&T>) -> T;

    /// Pushes `last * value`, in this order (it matters for matrices). Pushes `value` if there is no last value.
    fn push_mul(&mut self, value: T) -> Self::Output
    where
        T: Clone + Mul<Output = T>,
    {
        self.push_from_last(|last| match last {
            Some(last) => last.clone() * value,
            None => value,
        })
    }

    /// Pushes `last + value`, in this order. Pushes `value` if there is no last value.
    fn push_add(&mut self, value: T) -> Self::Output
    where
        T: Clone + Add<Output = T>,
    {
        self.push_from_last(|last| match last {
            Some(last) => last.clone() + value,
            None => value,
        })
    }
}

impl<C, T, Idx> PushFromLast<T, Idx> for C
where
    C: Last<Idx, Output = T> + Push<T>,
{
    #[inline]
    fn push_from_last<F>(&mut self, f: F) -> <Self as Push<T>>::Output
    where
        F: FnOnce(Option<&T>) -> T,
    {
        let value = f(Last::last(self).as_deref());
        Push::push(self, value)
    }
}
