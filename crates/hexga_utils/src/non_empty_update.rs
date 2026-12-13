//! [`Update`] for the non empty collections: the current value is updated, and popped once it is finished.
use hexga_core::prelude::*;
use hexga_time::{Finishable, UpdateDt, Update};

use crate::{
    Restart,
    non_empty_stack::{NonEmptyStackOf, NonEmptyStackPolicy},
    non_empty_vec_deque::{NonEmptyVecDequeOf, NonEmptyVecDequePolicy},
};

/// The last value pushed is updated (it interrupts the other ones): it is popped when it finishes, and the previous one
/// continues with the time that was left. The first one is never popped.
impl<T, P, S: NonEmptyStackPolicy, A: Allocator> Update<P> for NonEmptyStackOf<T, S, A>
where
    T: UpdateDt<P> + Finishable,
{
    type Output = P;

    fn update(&mut self, mut dt: P) -> P {
        loop {
            let rest = (**self).update(dt);
            if self.len() > 1 && (**self).is_finished() {
                NonEmptyStackOf::pop(self);
                dt = rest;
                continue;
            }
            return rest;
        }
    }
}
impl<T: Finishable, S: NonEmptyStackPolicy, A: Allocator> Finishable for NonEmptyStackOf<T, S, A> {
    fn is_finished(&self) -> bool {
        self.len() == 1 && (**self).is_finished()
    }
}

/// The front is updated: it is popped when it finishes, and the next one starts with the time that was left. The last one
/// is never popped.
impl<T, P, S: NonEmptyVecDequePolicy> Update<P> for NonEmptyVecDequeOf<T, S>
where
    T: UpdateDt<P> + Finishable,
{
    type Output = P;

    fn update(&mut self, mut dt: P) -> P {
        loop {
            let rest = (**self).update(dt);
            if self.len() > 1 && (**self).is_finished() {
                PopFront::pop_front(self);
                dt = rest;
                continue;
            }
            return rest;
        }
    }
}
impl<T: Finishable, S: NonEmptyVecDequePolicy> Finishable for NonEmptyVecDequeOf<T, S> {
    fn is_finished(&self) -> bool {
        self.len() == 1 && (**self).is_finished()
    }
}

/// Restarts the current one.
impl<T: Restart, S: NonEmptyStackPolicy, A: Allocator> Restart for NonEmptyStackOf<T, S, A> {
    fn restart(&mut self) {
        (**self).restart();
    }
}
/// Restarts the current one.
impl<T: Restart, S: NonEmptyVecDequePolicy> Restart for NonEmptyVecDequeOf<T, S> {
    fn restart(&mut self) {
        (**self).restart();
    }
}
