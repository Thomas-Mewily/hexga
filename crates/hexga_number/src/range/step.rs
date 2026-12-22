use super::*;

/// An iterator that is told how far to go on each call: the step is given to [`IteratorStep::next_step`], not stored in the iterator.
///
/// With [`IteratorStep::step_with`] or [`IteratorStep::step_by_one`] it becomes an [`Iterator`] with a fixed step.
///
/// Once it returns [`None`] for a step, it keeps returning [`None`] for that step.
pub trait IteratorStep {
    type Step;
    type Item;

    /// Return the value, and the unconsummed step
    fn next_step(&mut self, step: Self::Step) -> Option<(Self::Item, Self::Step)>;
    fn current(&mut self) -> Option<Self::Item> where Self::Step: Zero { self.next_step(Self::Step::ZERO).map(|(value,_remaning)| value) }

    /// Like `i++` where [`IteratorStep::next_step`] is `++i`: takes the current value, then steps, and gives the old value.
    ///
    /// The returned step is the unconsumed one: the whole step when the move was refused.
    /// Gives [`None`] only when there is no current value.
    fn post_step(&mut self, step: Self::Step) -> Option<(Self::Item, Self::Step)>
    where
        Self::Step: Zero + Copy,
    {
        let old = self.current()?;
        match self.next_step(step) {
            Some((_moved, unconsumed)) => Some((old, unconsumed)),
            None => Some((old, step)),
        }
    }

    /// An [`Iterator`] that gives the current value, then moves `step` forward: the start is given, unlike [`IteratorStep::step_with`].
    fn post_step_with(self, step: Self::Step) -> PostStepWith<Self>
    where
        Self: Sized,
    {
        PostStepWith::new(self, step)
    }
    /// An [`Iterator`] that gives the current value, then moves one forward.
    fn post_step_by_one(self) -> PostStepWith<Self>
    where
        Self: Sized,
        Self::Step: One,
    {
        self.post_step_with(Self::Step::ONE)
    }

    /// An [`Iterator`] that always moves `step` forward. A zero step gives the same value forever.
    fn step_with(self, step: Self::Step) -> StepWith<Self>
    where
        Self: Sized,
    {
        StepWith::new(self, step)
    }
    /// An [`Iterator`] that always moves one forward.
    fn step_by_one(self) -> StepWith<Self>
    where
        Self: Sized,
        Self::Step: One,
    {
        self.step_with(Self::Step::ONE)
    }

    /// Goes back and forth: at an end, the rest of the step goes the other way (see [`PingPong`]).
    fn ping_pong(self) -> PingPong<Self>
    where
        Self: Sized,
    {
        PingPong::new(self)
    }
}

/// An [`IteratorStep`] that goes back and forth between the ends of another one: when a step goes past an end, the rest of it
/// goes the other way, and so do the next steps. A positive step goes forward, then backward after an end.
///
/// The iterator goes as far as it can and gives back the step it didn't use, or refuses a step at an end ([`None`]): either
/// way, the rest of the step goes the other way (like the walk of a trajectory).
///
/// ```ignore
/// // 0, 1, 2, 3, 2, 1, 0, 1...
/// let mut cursor = trajectory.iter_step().ping_pong();
/// cursor.next_step(1.);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PingPong<I> {
    pub iter: I,
    /// Going back: the steps are given to the iterator negated.
    pub backward: bool,
}
impl<I> PingPong<I> {
    /// The most ends a step turns back at: for a step much longer than the iterator, or an iterator almost without length.
    pub const MAX_BOUNCES: usize = 1024;

    pub const fn new(iter: I) -> Self {
        Self { iter, backward: false }
    }
    pub fn into_inner(self) -> I {
        self.iter
    }
}
impl<I> IteratorStep for PingPong<I>
where
    I: IteratorStep,
    I::Step: Zero + Copy + PartialEq + Neg<Output = I::Step>,
{
    type Step = I::Step;
    type Item = I::Item;
    /// The step given back is not zero only when the iterator can't move (no length), or after [`Self::MAX_BOUNCES`]. [`None`]
    /// when the iterator refuses the step both ways.
    fn next_step(&mut self, step: Self::Step) -> Option<(Self::Item, Self::Step)> {
        let oriented = |backward: bool, step: I::Step| if backward { -step } else { step };
        let mut rest = step;
        // The last try used nothing (on an end): the other way is tried once.
        let mut stuck = false;
        let mut last = None;
        for _ in 0..Self::MAX_BOUNCES {
            match self.iter.next_step(oriented(self.backward, rest)) {
                Some((item, unused)) if unused.is_zero() => return Some((item, unused)),
                Some((item, unused)) => {
                    let unused = oriented(self.backward, unused);
                    let moved = unused != rest;
                    last = Some((item, unused));
                    rest = unused;
                    if !moved && stuck {
                        return last;
                    }
                    stuck = !moved;
                }
                // Refused: on an end.
                None if stuck => return last,
                None => stuck = true,
            }
            self.backward = !self.backward;
        }
        last
    }
}

impl<I> IteratorStep for &mut I
where
    I: IteratorStep + ?Sized,
{
    type Step = I::Step;
    type Item = I::Item;
    fn next_step(&mut self, step: Self::Step) -> Option<(Self::Item, Self::Step)> {
        (**self).next_step(step)
    }
}

/// Converts into an [`IteratorStep`], like [`IntoIterator`].
pub trait IntoIteratorStep {
    type Step;
    type Item;
    type IntoIterStep: IteratorStep<Step = Self::Step, Item = Self::Item>;

    /// An iterator that takes the step on each call.
    fn into_iter_step(self) -> Self::IntoIterStep;

    /// An [`Iterator`] that always moves `step` forward. A zero step gives the same value forever.
    fn into_iter_step_with(self, step: Self::Step) -> StepWith<Self::IntoIterStep>
    where
        Self: Sized,
    {
        self.into_iter_step().step_with(step)
    }
    /// An [`Iterator`] that always moves one forward.
    fn into_iter_step_by_one(self) -> StepWith<Self::IntoIterStep>
    where
        Self: Sized,
        Self::Step: One,
    {
        self.into_iter_step().step_by_one()
    }
    /// An [`Iterator`] that gives the current value, then moves `step` forward.
    fn into_iter_post_step_with(self, step: Self::Step) -> PostStepWith<Self::IntoIterStep>
    where
        Self: Sized,
    {
        self.into_iter_step().post_step_with(step)
    }
    /// An [`Iterator`] that gives the current value, then moves one forward.
    fn into_iter_post_step_by_one(self) -> PostStepWith<Self::IntoIterStep>
    where
        Self: Sized,
        Self::Step: One,
    {
        self.into_iter_step().post_step_by_one()
    }
}
impl<I> IntoIteratorStep for I
where
    I: IteratorStep,
{
    type Step = I::Step;
    type Item = I::Item;
    type IntoIterStep = I;
    fn into_iter_step(self) -> Self::IntoIterStep {
        self
    }
}

/// `iter_step` on a shared reference, like `iter` for [`IntoIterator`].
pub trait IterStepExt<'a, Step, Item>
where
    Self: 'a,
    &'a Self: IntoIteratorStep<Step = Step, Item = Item>,
{
    fn iter_step(&'a self) -> <&'a Self as IntoIteratorStep>::IntoIterStep {
        self.into_iter_step()
    }
}
impl<'a, Step, Item, T> IterStepExt<'a, Step, Item> for T where &'a T: IntoIteratorStep<Step = Step, Item = Item> + 'a {}

/// `iter_step_mut` on a mutable reference, like `iter_mut` for [`IntoIterator`].
///
/// Every [`IteratorStep`] has it: `&mut I` is an [`IteratorStep`], so `range.iter_step_mut()` shrinks `range` in place.
pub trait IterStepMutExt<'a, Step, Item>
where
    Self: 'a,
    &'a mut Self: IntoIteratorStep<Step = Step, Item = Item>,
{
    fn iter_step_mut(&'a mut self) -> <&'a mut Self as IntoIteratorStep>::IntoIterStep {
        self.into_iter_step()
    }
}
impl<'a, Step, Item, T> IterStepMutExt<'a, Step, Item> for T where &'a mut T: IntoIteratorStep<Step = Step, Item = Item> + 'a {}

/// An [`IteratorStep`] with a fixed step: an [`Iterator`].
///
/// It is still an [`IteratorStep`]: [`IteratorStep::next_step`] uses the given step, not the stored one.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct StepWith<I>
where
    I: IteratorStep,
{
    pub iter: I,
    pub step: I::Step,
}
impl<I> StepWith<I>
where
    I: IteratorStep,
{
    pub const fn new(iter: I, step: I::Step) -> Self {
        Self { iter, step }
    }
    pub fn into_inner(self) -> I {
        self.iter
    }
}
impl<I> Iterator for StepWith<I>
where
    I: IteratorStep,
    I::Step: Copy,
{
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        self.next_step(self.step).map(|(item, _remaning)| item)
    }
}
/// Steps with `-step`: only when the step can be negative, so not for unsigned integers.
impl<I> DoubleEndedIterator for StepWith<I>
where
    I: IteratorStep,
    I::Step: Copy + Neg<Output = I::Step>,
{
    fn next_back(&mut self) -> Option<Self::Item> {
        self.next_step(-self.step).map(|(item, _remaning)| item)
    }
}
impl<I> IteratorStep for StepWith<I>
where
    I: IteratorStep,
{
    type Step = I::Step;
    type Item = I::Item;
    fn next_step(&mut self, step: Self::Step) -> Option<(Self::Item, Self::Step)> {
        self.iter.next_step(step)
    }
}

/// An [`IteratorStep`] with a fixed step, iterated like `do { value } while (next)`: an [`Iterator`].
///
/// Each item is the current value, then it steps with [`IteratorStep::post_step`]. The value before a refused step is still given, then it ends.
/// Unlike [`StepWith`], the start is given: `(0..3).post_step_by_one()` gives `0, 1, 2`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PostStepWith<I>
where
    I: IteratorStep,
{
    pub iter: I,
    pub step: I::Step,
    /// A step was refused: the last value was given.
    pub done: bool,
}
impl<I> PostStepWith<I>
where
    I: IteratorStep,
{
    pub const fn new(iter: I, step: I::Step) -> Self {
        Self { iter, step, done: false }
    }
    pub fn into_inner(self) -> I {
        self.iter
    }
}
impl<I> Iterator for PostStepWith<I>
where
    I: IteratorStep,
    I::Step: Zero + Copy,
{
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let old = self.iter.current()?;
        if self.iter.next_step(self.step).is_none() {
            self.done = true;
        }
        Some(old)
    }
}
impl<I> IteratorStep for PostStepWith<I>
where
    I: IteratorStep,
{
    type Step = I::Step;
    type Item = I::Item;
    fn next_step(&mut self, step: Self::Step) -> Option<(Self::Item, Self::Step)> {
        self.iter.next_step(step)
    }
}

/*
// Todo : Remove once the Step trait will be stabilized
pub trait IterStepMax: Unit + One {
    // Using Range, last value is excluded
    fn iter(max_excluded: Self) -> StepWith<RangeStep<Self>> {
        (Self::ZERO..max_excluded).iter_step_by_one()
    }
}
impl<U> IterStepMax for U where U: Unit + One {}
*/




/*
pub trait IterStepDefault: RangeDefault
where
    Range<Self>: IntoIteratorStep,
{
    /// Step using the [`RangeDefault`] : `Self::RANGE_MIN..Self::MAX`
    fn step(step: <Range<Self> as IntoIteratorStep>::Step) -> StepWith<<Range<Self> as IntoIteratorStep>::IntoIterStep>;
}
impl<T> IterStepDefault for T
where
    T: RangeDefault,
    Range<T>: IntoIteratorStep,
{
    fn step(step: <Range<Self> as IntoIteratorStep>::Step) -> StepWith<<Range<Self> as IntoIteratorStep>::IntoIterStep> {
        (Self::RANGE_MIN..Self::RANGE_MAX).into_iter_step_with(step)
    }
}
*/

/*
pub trait IterStepDefaultInclusive: RangeDefault
where
    RangeInclusive<Self>: IntoIteratorStep,
{
    /// Step using the [`RangeDefault`] : `Self::RANGE_MIN..=Self::MAX`
    fn step_inclusive(step: <RangeInclusive<Self> as IntoIteratorStep>::Step) -> StepWith<<RangeInclusive<Self> as IntoIteratorStep>::IntoIterStep>;
}
impl<T> IterStepDefaultInclusive for T
where
    T: RangeDefault,
    RangeInclusive<T>: IntoIteratorStep,
{
    fn step_inclusive(step: <RangeInclusive<Self> as IntoIteratorStep>::Step) -> StepWith<<RangeInclusive<Self> as IntoIteratorStep>::IntoIterStep> {
        (Self::RANGE_MIN..=Self::RANGE_MAX).into_iter_step_with(step)
    }
}
    */

/// Shrinks the range: a step moves `start` forward by `step`, then gives the new `start`. It must stay before `end`.
///
/// A negative step moves `end` backward instead, and gives the new `end`: it can go down to `start`.
/// The original `start` is never given. A step is never partly done, so the unconsumed step is always zero.
impl<U> IteratorStep for Range<U>
where
    U: Unit,
{
    type Step = U;
    type Item = U;
    fn next_step(&mut self, step: U) -> Option<(U, U)> {
        step_range(&mut self.start, &mut self.end, step)
    }
}

/// Same as [`Range`] (`std`): shrinks the range, `end` excluded.
impl<U> IteratorStep for hexga_core::range::Range<U>
where
    U: Unit,
{
    type Step = U;
    type Item = U;
    fn next_step(&mut self, step: U) -> Option<(U, U)> {
        step_range(&mut self.start, &mut self.end, step)
    }
}

/// Shrinks `start..end`: `start` moves toward the excluded `end`, or `end` toward the included `start`.
fn step_range<U>(start: &mut U, end: &mut U, step: U) -> Option<(U, U)>
where
    U: Unit,
{
    if step.inner_value() < U::ZERO.inner_value() {
        shrink_toward(end, *start, step, false, true)
    } else {
        shrink_toward(start, *end, step, true, false)
    }
}

/// Shrinks `start..=end`, both ends included. With floats, the other end is the last value even when the steps miss it.
impl<U> IteratorStep for RangeInclusive<U>
where
    U: Unit,
{
    type Step = U;
    type Item = U;
    fn next_step(&mut self, step: U) -> Option<(U, U)> {
        let (mut start, mut end) = (*self.start(), *self.end());
        let moved = if step.inner_value() < U::ZERO.inner_value() {
            shrink_toward(&mut end, start, step, false, true)
        } else {
            shrink_toward(&mut start, end, step, true, true)
        };
        *self = RangeInclusive::new(start, end);
        moved
    }
}

/// Shrinks `start..RANGE_MAX` (`RANGE_MAX` included) from the start: only a positive (or zero) step, as the end is not stored.
///
/// A negative step gives [`None`].
impl<U> IteratorStep for RangeFrom<U>
where
    U: Unit + RangeDefault,
{
    type Step = U;
    type Item = U;
    fn next_step(&mut self, step: U) -> Option<(U, U)> {
        if step.inner_value() < U::ZERO.inner_value() {
            return None;
        }
        shrink_toward(&mut self.start, U::RANGE_MAX, step, true, true)
    }
}

/// Shrinks `RANGE_MIN..end` from the end: only a negative (or zero) step, as the start is not stored.
///
/// A positive step gives [`None`]: write `U::RANGE_MIN..end` to step from the start.
impl<U> IteratorStep for RangeTo<U>
where
    U: Unit + RangeDefault,
{
    type Step = U;
    type Item = U;
    fn next_step(&mut self, step: U) -> Option<(U, U)> {
        if step.inner_value() > U::ZERO.inner_value() {
            return None;
        }
        shrink_toward(&mut self.end, U::RANGE_MIN, step, false, true)
    }
}

/// Shrinks `RANGE_MIN..=end` from the end: only a negative (or zero) step, as the start is not stored.
///
/// With floats, `RANGE_MIN` is the last value even when the steps miss it.
/// A positive step gives [`None`]: write `U::RANGE_MIN..=end` to step from the start.
impl<U> IteratorStep for RangeToInclusive<U>
where
    U: Unit + RangeDefault,
{
    type Step = U;
    type Item = U;
    fn next_step(&mut self, step: U) -> Option<(U, U)> {
        if step.inner_value() > U::ZERO.inner_value() {
            return None;
        }
        shrink_toward(&mut self.end, U::RANGE_MIN, step, false, true)
    }
}

/// Moves the bound `from` by `step` toward the other bound `to`, then gives the new `from`.
///
/// The move is done only when the new `from` stays before `to` (or on it, when `to` is included).
/// With floats and an included `to`, a step that passes `to` stops on it, so `to` is always the last value.
/// Never overflows: the room left is compared with the step before moving.
fn shrink_toward<U>(from: &mut U, to: U, step: U, forward: bool, to_included: bool) -> Option<(U, U)>
where
    U: Unit,
{
    let (f, t) = (from.inner_value(), to.inner_value());
    // Written as `<`, `<=`... on the right side: NaN is outside
    let inside = match (forward, to_included) {
        (true, true) => f <= t,
        (true, false) => f < t,
        (false, true) => f >= t,
        (false, false) => f > t,
    };
    if !inside {
        return None;
    }
    if step.inner_value() == U::ZERO.inner_value() {
        return Some((*from, U::ZERO));
    }
    let (room, distance) = if forward { (to - *from, step) } else { (*from - to, U::ZERO - step) };
    let fits = if to_included {
        distance.inner_value() <= room.inner_value()
    } else {
        distance.inner_value() < room.inner_value()
    };
    if fits {
        *from += step;
        return Some((*from, U::ZERO));
    }
    match U::Precision::PRIMITIVE_TYPE {
        NumberType::Float if to_included && room.inner_value() > U::ZERO.inner_value() => {
            *from = to;
            Some((to, U::ZERO))
        }
        _ => None,
    }
}

/// A position that moves inside a range: any std range, [`hexga_core::range::Range`], or `(Bound<U>, Bound<U>)`.
///
/// Each step moves the position by `step`. The item is the new position.
/// - An included bound can be reached: a step that passes it stops on it, and the returned step is the part that was not moved.
/// - An excluded bound can't be reached: a step that would reach it is refused with [`None`], and the position does not move.
/// - An unbounded side is `RANGE_MIN` or `RANGE_MAX`, included (like `..end` and `start..` elsewhere in this module).
///
/// Once the position is on (or past) the bound that the step pushes toward, it returns [`None`].
impl<U, R> IteratorStep for (U, R)
where
    U: Unit + RangeDefault,
    R: RangeBounds<U>,
{
    type Step = U;
    type Item = U;
    fn next_step(&mut self, step: U) -> Option<(U, U)> {
        let (position, range) = self;
        let start = match range.start_bound() {
            Bound::Included(v) => Bound::Included(*v),
            Bound::Excluded(v) => Bound::Excluded(*v),
            Bound::Unbounded => Bound::Included(U::RANGE_MIN),
        };
        let end = match range.end_bound() {
            Bound::Included(v) => Bound::Included(*v),
            Bound::Excluded(v) => Bound::Excluded(*v),
            Bound::Unbounded => Bound::Included(U::RANGE_MAX),
        };
        move_inside(position, start, end, step)
    }
}

/// Moves `position` by `step` toward `start` or `end`. See the `(U, R)` impl of [`IteratorStep`].
fn move_inside<U>(position: &mut U, start: Bound<U>, end: Bound<U>, step: U) -> Option<(U, U)>
where
    U: Unit,
{
    let zero = U::ZERO.inner_value();
    if step.inner_value() == zero {
        return Some((*position, U::ZERO));
    }
    let forward = step.inner_value() > zero;
    let (limit, included) = match if forward { end } else { start } {
        Bound::Included(v) => (v, true),
        Bound::Excluded(v) => (v, false),
        Bound::Unbounded => {
            *position += step;
            return Some((*position, U::ZERO));
        }
    };
    // Written as `!(<)` so that NaN is on the bound too. Checked before `room`, which could underflow
    let on_or_past = if forward {
        !(position.inner_value() < limit.inner_value())
    } else {
        !(position.inner_value() > limit.inner_value())
    };
    if on_or_past {
        return None;
    }
    let (room, distance) = if forward { (limit - *position, step) } else { (*position - limit, U::ZERO - step) };
    let fits = if included {
        distance.inner_value() <= room.inner_value()
    } else {
        distance.inner_value() < room.inner_value()
    };
    if fits {
        *position += step;
        return Some((*position, U::ZERO));
    }
    if !included {
        return None;
    }
    *position = limit;
    let unmoved = if forward { step - room } else { step + room };
    Some((limit, unmoved))
}


#[cfg(test)]
mod range_test {
    use super::*;

    trait HelperToVec: Iterator + Sized {
        fn to_vec(self) -> Vec<Self::Item> {
            self.collect()
        }
    }
    impl<I> HelperToVec for I where I: Iterator + Sized {}

    #[test]
    fn custom_step() {
        let mut it = (0..10).into_iter_step();
        assert_eq!(it.next_step(1), Some((1, 0)));
        assert_eq!(it.next_step(3), Some((4, 0)));
        assert_eq!(it.next_step(2), Some((6, 0)));
        // 6 + 5 is past the end: nothing moves
        assert_eq!(it.next_step(5), None);
        assert_eq!(it.next_step(3), Some((9, 0)));
        // 9 + 1 reaches the excluded end
        assert_eq!(it.next_step(1), None);
    }

    #[test]
    fn custom_step_back() {
        let mut it = (0..=10).into_iter_step();
        assert_eq!(it.next_step(-3), Some((7, 0)));
        assert_eq!(it.next_step(-1), Some((6, 0)));
        assert_eq!(it.next_step(2), Some((2, 0)));
        assert_eq!(it.next_step(4), Some((6, 0)));
        // `6..=6`: no room left to move
        assert_eq!(it.next_step(-1), None);
        assert_eq!(it.next_step(1), None);
        assert_eq!(it.next_step(0), Some((6, 0)));
    }

    #[test]
    fn custom_step_back_too_big() {
        let mut it = (0..10).into_iter_step();
        assert_eq!(it.next_step(-4), Some((6, 0)));
        assert_eq!(it.next_step(-4), Some((2, 0)));
        // 2 is left toward the start, but a whole step does not fit: nothing moves
        assert_eq!(it.next_step(-4), None);
        assert_eq!(it.next_step(-2), Some((0, 0)));
        assert_eq!(it.next_step(-1), None);
    }

    #[test]
    fn zero_step() {
        let mut it = (0..3).into_iter_step();
        assert_eq!(it.next_step(0), Some((0, 0)));
        assert_eq!(it.next_step(0), Some((0, 0)));
        assert_eq!(it.next_step(1), Some((1, 0)));
        assert_eq!((0..0).into_iter_step().next_step(0), None);
        assert_eq!((0..=3).into_iter_step_with(0).take(3).to_vec(), vec![0, 0, 0]);
        assert_eq!((0.5..1.0).into_iter_step_with(0.0).take(2).to_vec(), vec![0.5, 0.5]);
        let mut it = (3..=3).into_iter_step();
        assert_eq!(it.next_step(0), Some((3, 0)));
        assert_eq!(it.next_step(0), Some((3, 0)));
        assert_eq!(it.next_step(1), None);
    }

    #[test]
    fn step_with_is_still_custom() {
        let mut it = (0..10).into_iter_step_with(2);
        assert_eq!(it.next(), Some(2));
        assert_eq!(it.next_step(5), Some((7, 0)));
        assert_eq!(it.next(), Some(9));
        assert_eq!(it.next(), None);
    }

    #[test]
    fn step_by_one() {
        assert_eq!((3..6).into_iter_step().step_by_one().to_vec(), vec![4, 5]);
        assert_eq!((3..6).into_iter_step_by_one().to_vec(), vec![4, 5]);
    }

    #[test]
    fn range_inclusive_to_the_max() {
        assert_eq!((250..=u8::MAX).into_iter_step_by_one().to_vec(), vec![251, 252, 253, 254, 255]);
    }

    #[test]
    fn range() {
        assert_eq!((-2..5).into_iter_step_with(1).to_vec(), vec![-1, 0, 1, 2, 3, 4]);
    }

    #[test]
    fn range_rev() {
        assert_eq!((-2..5).into_iter_step_with(1).rev().to_vec(), vec![4, 3, 2, 1, 0, -1, -2]);
    }

    #[test]
    fn range_inclusive() {
        assert_eq!((-2..=5).into_iter_step_with(1).to_vec(), vec![-1, 0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn range_inclusive_rev() {
        assert_eq!((-2..=5).into_iter_step_with(1).rev().to_vec(), vec![4, 3, 2, 1, 0, -1, -2]);
    }

    #[test]
    fn range_float() {
        assert_eq!((0.5..2.5).into_iter_step_with(1.).to_vec(), vec![1.5]);
    }

    #[test]
    fn range_rev_float() {
        assert_eq!((0.5..2.5).into_iter_step_with(1.).rev().to_vec(), vec![1.5, 0.5]);
    }

    #[test]
    fn range_inclusive_float() {
        assert_eq!((0.5..=2.5).into_iter_step_with(1.).to_vec(), vec![1.5, 2.5]);
    }

    #[test]
    fn range_inclusive_rev_float() {
        assert_eq!((0.5..=2.5).into_iter_step_with(1.).rev().to_vec(), vec![1.5, 0.5]);
    }

    #[test]
    fn range_float_2() {
        let values = (0.0..1.0).into_iter_step_with(0.3).to_vec();
        assert_eq!(values.len(), 3);
        assert_eq!(values[0], 0.3);
        assert!(values.last().copied().unwrap() <= 0.95);
    }

    #[test]
    fn range_rev_float_2() {
        let values = (0.0..1.0f32).into_iter_step_with(0.3).rev().to_vec();
        assert_eq!(values.len(), 4);
        assert!((values[0] - 0.7).abs() <= 0.00001);
        assert_eq!(values.last().copied().unwrap(), 0.);
    }

    #[test]
    fn range_inclusive_float_2() {
        let values = (0.0..=1.0).into_iter_step_with(0.3).to_vec();
        assert_eq!(values.len(), 4);
        assert_eq!(values[0], 0.3);
        assert_eq!(values.last().copied().unwrap(), 1.0);
    }

    #[test]
    fn range_inclusive_rev_float_2() {
        let values = (0.0..=1.0).into_iter_step_with(0.3).rev().to_vec();
        assert_eq!(values.len(), 4);
        assert!((values[0] - 0.7).abs() <= 0.00001);
        assert_eq!(values.last().copied().unwrap(), 0.);
    }

    #[test]
    fn range_shrinks_in_place() {
        let mut r = 0..10;
        assert_eq!(r.next_step(3), Some((3, 0)));
        assert_eq!(r, 3..10);
        assert_eq!(r.next_step(-2), Some((8, 0)));
        assert_eq!(r, 3..8);
    }

    #[test]
    fn hexga_range_shrinks_in_place() {
        let mut r = hexga_core::range::Range { start: 0, end: 3 };
        assert_eq!(r.next_step(1), Some((1, 0)));
        assert_eq!(r.next_step(1), Some((2, 0)));
        assert_eq!(r.next_step(1), None);
    }

    #[test]
    fn value_moves_inside_range() {
        let mut v = (0, 0..=10);
        assert_eq!(v.next_step(3), Some((3, 0)));
        assert_eq!(v.next_step(4), Some((7, 0)));
        // 7 + 5 passes 10: stops at 10, 2 is left unconsumed
        assert_eq!(v.next_step(5), Some((10, 2)));
        assert_eq!(v.next_step(1), None);
        assert_eq!(v.next_step(-4), Some((6, 0)));
        // 6 - 10 passes 0: stops at 0, 4 is left unconsumed
        assert_eq!(v.next_step(-10), Some((0, -4)));
        assert_eq!(v.next_step(-1), None);
        assert_eq!((5, 0..=10).next_step(0), Some((5, 0)));
    }

    #[test]
    fn value_moves_inside_range_float() {
        let mut v = (0.5, 0.0..=2.0);
        assert_eq!(v.next_step(1.0), Some((1.5, 0.0)));
        assert_eq!(v.next_step(1.0), Some((2.0, 0.5)));
        assert_eq!(v.next_step(1.0), None);
    }

    #[test]
    fn value_moves_inside_range_iter() {
        assert_eq!((0, 0..=10).into_iter_step_with(4).to_vec(), vec![4, 8, 10]);
    }

    #[test]
    fn iter_step_mut_shrinks_in_place() {
        let mut r = 0..10;
        assert_eq!(r.iter_step_mut().step_with(3).take(2).to_vec(), vec![3, 6]);
        assert_eq!(r, 6..10);
    }

    #[test]
    fn range_from_shrinks_from_the_start() {
        let mut r = 3..;
        assert_eq!(r.next_step(2), Some((5, 0)));
        assert_eq!(r, 5..);
        assert_eq!(r.next_step(-1), None);
        // `RANGE_MAX` is included and reached without overflow
        assert_eq!((250u8..).into_iter_step_by_one().to_vec(), vec![251, 252, 253, 254, 255]);
    }

    #[test]
    fn range_to_shrinks_from_the_end() {
        let mut r = ..10;
        assert_eq!(r.next_step(-3), Some((7, 0)));
        assert_eq!(r, ..7);
        assert_eq!(r.next_step(1), None);
        assert_eq!((..3).into_iter_step_with(1).rev().to_vec(), vec![2, 1, 0]);
        // Floats: less than a step is left, so it stops at `RANGE_MIN`
        assert_eq!((..1.0).into_iter_step_with(-0.5).to_vec(), vec![0.5, 0.0]);
    }

    #[test]
    fn range_to_inclusive_shrinks_from_the_end() {
        let mut r = ..=10;
        assert_eq!(r.next_step(-3), Some((7, 0)));
        assert_eq!(r, ..=7);
        assert_eq!(r.next_step(1), None);
        assert_eq!((..=2).into_iter_step_with(-1).to_vec(), vec![1, 0]);
        // Floats: `RANGE_MIN` is the last value even when the steps miss it
        assert_eq!((..=1.0).into_iter_step_with(-0.75).to_vec(), vec![0.25, 0.0]);
    }

    #[test]
    fn position_excluded_end_is_never_reached() {
        let mut p = (8, 0..10);
        assert_eq!(p.next_step(1), Some((9, 0)));
        // 9 + 1 reaches the excluded end: refused, the position does not move
        assert_eq!(p.next_step(1), None);
        assert_eq!(p.0, 9);
        assert_eq!(p.next_step(-9), Some((0, 0)));
        assert_eq!(p.next_step(-1), None);
    }

    #[test]
    fn position_in_hexga_range() {
        let mut p = (3, hexga_core::range::Range { start: 0, end: 5 });
        assert_eq!(p.next_step(1), Some((4, 0)));
        assert_eq!(p.next_step(1), None);
    }

    #[test]
    fn position_unbounded_side_uses_range_default() {
        // `0..` ends at `RANGE_MAX`, included: 255 for `u8`
        assert_eq!((250u8, 0..).next_step(10), Some((255, 5)));
        // `..` is `RANGE_MIN..=RANGE_MAX`: `[0, 1]` for floats
        assert_eq!((0.5, ..).next_step(1.0), Some((1.0, 0.5)));
        assert_eq!((0.5, ..).next_step(-1.0), Some((0.0, -0.5)));
        assert_eq!((5, ..=6).next_step(4), Some((6, 3)));
    }

    #[test]
    fn position_with_bound_tuple() {
        let mut p = (5, (Bound::Excluded(0), Bound::Included(10)));
        assert_eq!(p.next_step(-4), Some((1, 0)));
        // 1 - 1 reaches the excluded start
        assert_eq!(p.next_step(-1), None);
        assert_eq!(p.next_step(20), Some((10, 11)));
    }

    #[test]
    fn post_step_gives_the_old_value() {
        let mut r = 0..10;
        assert_eq!(r.post_step(3), Some((0, 0)));
        assert_eq!(r, 3..10);
        // 3 + 8 is refused: 3 is still given, with the whole step unconsumed
        assert_eq!(r.post_step(8), Some((3, 8)));
        assert_eq!(r, 3..10);
        assert_eq!((0..0).post_step(1), None);
    }

    #[test]
    fn post_step_with_gives_the_start() {
        assert_eq!((0..3).post_step_by_one().to_vec(), vec![0, 1, 2]);
        assert_eq!((0..=3).into_iter_post_step_by_one().to_vec(), vec![0, 1, 2, 3]);
        assert_eq!((250..=u8::MAX).into_iter_post_step_by_one().to_vec(), vec![250, 251, 252, 253, 254, 255]);
        // The value before the refused step is given, then it ends
        assert_eq!((0..10).into_iter_post_step_with(3).to_vec(), vec![0, 3, 6, 9]);
        let values = (0.0..=1.0).into_iter_post_step_with(0.3).to_vec();
        assert_eq!(values.len(), 5);
        assert_eq!(values[0], 0.0);
        assert_eq!(values.last().copied().unwrap(), 1.0);
    }
}
