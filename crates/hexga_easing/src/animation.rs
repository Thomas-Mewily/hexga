use hexga_time::prelude::*;
use hexga_utils::Restart;
use hexga_typedef::float;
use hexga_utils::{
    non_empty_stack::{NonEmptyStackOf, NonEmptyStackPolicy},
    non_empty_vec_deque::{NonEmptyVecDequeOf, NonEmptyVecDequePolicy},
};

/// An animation that plays: it is updated with the time, and gives its current value to display.
///
/// Updating and displaying are separated: [`Update::update`] consumes the time and returns what was not used (when it
/// finished during it, else zero), [`Self::value`] is what to show.
pub trait IAnimation<F = float>: UpdateDt<DurationOf<F>> + Finishable + Restart
where
    F: hexga_number::prelude::Float,
{
    type Value;

    /// The current value. `None` when there is nothing to show.
    fn value(&self) -> Option<Self::Value>;
}
/// The current one is played: see the [`Update`] of [`NonEmptyStackOf`] for the interruptions.
impl<A, F, S: NonEmptyStackPolicy> IAnimation<F> for NonEmptyStackOf<A, S>
where
    A: IAnimation<F>,
    F: hexga_number::prelude::Float,
{
    type Value = A::Value;

    fn value(&self) -> Option<Self::Value> {
        (**self).value()
    }
}

/// The front one is played: see the [`Update`] of [`NonEmptyVecDequeOf`] for the queue.
impl<A, F, S: NonEmptyVecDequePolicy> IAnimation<F> for NonEmptyVecDequeOf<A, S>
where
    A: IAnimation<F>,
    F: hexga_number::prelude::Float,
{
    type Value = A::Value;

    fn value(&self) -> Option<Self::Value> {
        (**self).value()
    }
}

