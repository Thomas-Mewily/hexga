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

/// Shrinks the range: a step takes the value at `start` and moves `start` forward by `step`.
///
/// A negative step takes from `end` instead. A value is given only when a whole step fits in the range.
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

/// Shrinks `start..end` (`end` excluded). The step is never partly given, so the unconsumed step is always zero.
fn step_range<U>(start: &mut U, end: &mut U, step: U) -> Option<(U, U)>
where
    U: Unit,
{
    if step.inner_value() < U::ZERO.inner_value() {
        return step_range_back(start, end, step);
    }
    let val = *start;
    if val.inner_value() >= end.inner_value() {
        return None;
    }
    if val.inner_value() > (*end - step).inner_value() {
        return None;
    }
    *start += step;
    Some((val, U::ZERO))
}

/// Shrinks `start..end` from the end. `step` is negative.
fn step_range_back<U>(start: &mut U, end: &mut U, step: U) -> Option<(U, U)>
where
    U: Unit,
{
    let val = *end + step;
    if val.inner_value() >= start.inner_value() {
        *end = val;
        return Some((val, U::ZERO));
    }
    if end.inner_value() <= start.inner_value() {
        return None;
    }
    match U::Precision::PRIMITIVE_TYPE {
        NumberType::IntegerUnsigned | NumberType::IntegerSigned => None,
        // Less than a step is left: stops at the first value
        NumberType::Float => {
            *end = *start;
            Some((*start, U::ZERO))
        }
        NumberType::Bool => unreachable!(),
    }
}

/// A value that moves inside the closed range `[start, end]`: both bounds can be reached.
///
/// Each step moves the value by `step`, stopping at the bound it would pass. The item is the new value.
/// The returned step is the part that could not be moved (zero when the whole step was moved).
/// Once the value is on the bound that the step pushes toward, it returns [`None`].
impl<U> IteratorStep for (U, RangeInclusive<U>)
where
    U: Unit,
{
    type Step = U;
    type Item = U;
    fn next_step(&mut self, step: U) -> Option<(U, U)> {
        let (value, range) = self;
        let (lo, hi) = (*range.start(), *range.end());

        if step.inner_value() == U::ZERO.inner_value() {
            return Some((*value, U::ZERO));
        }
        if step.inner_value() > U::ZERO.inner_value() {
            if value.inner_value() >= hi.inner_value() {
                return None;
            }
            let room = hi - *value;
            if step.inner_value() <= room.inner_value() {
                *value += step;
                Some((*value, U::ZERO))
            } else {
                *value = hi;
                Some((hi, step - room))
            }
        } else {
            if value.inner_value() <= lo.inner_value() {
                return None;
            }
            let room = *value - lo;
            if (U::ZERO - step).inner_value() <= room.inner_value() {
                *value += step;
                Some((*value, U::ZERO))
            } else {
                *value = lo;
                Some((lo, step + room))
            }
        }
    }
}
impl<U> IntoIteratorStep for RangeTo<U>
where
    U: Unit + RangeDefault,
{
    type Step = U;
    type Item = U;
    type IntoIterStep = Range<U>;
    fn into_iter_step(self) -> Self::IntoIterStep {
        (U::RANGE_MIN..self.end).into_iter_step()
    }
}


/// Steps over `idx..=end`. With floats, `end` is the last value even when the steps miss it.
// Not [`Copy`] because RangeInclusive<T> don't impl Copy because iterator are used by reference most of the time
// See https://stackoverflow.com/questions/43416914/why-doesnt-opsranget-implement-copy-even-if-t-is-copy
#[derive(Clone, PartialEq, Debug, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RangeStepInclusive<U>
where
    U: Unit,
{
    pub idx: U,
    /// Included.
    pub end: U,
    /// The last value was given: `idx == end` can't tell it.
    pub exhausted: bool,
}

impl<U> IteratorStep for RangeStepInclusive<U>
where
    U: Unit,
{
    type Step = U;
    type Item = U;

    /// A negative step takes from the end.
    fn next_step(&mut self, step: U) -> Option<(U, U)> {
        if step.inner_value() < U::ZERO.inner_value() {
            return self.next_back_step(step);
        }
        if self.exhausted {
            return None;
        }
        let val = self.idx;
        if val.inner_value() == self.end.inner_value() {
            self.exhausted = true;
            return Some((val, U::ZERO));
        }
        if val.inner_value() > self.end.inner_value() {
            return None;
        }
        let next = val + step;

        match U::Precision::PRIMITIVE_TYPE {
            NumberType::IntegerUnsigned | NumberType::IntegerSigned => {
                self.idx = next;
                Some((val, U::ZERO))
            }
            NumberType::Float => {
                // Past the end: the end is the next value
                self.idx = if next.inner_value() > self.end.inner_value() { self.end } else { next };
                Some((val, U::ZERO))
            }
            NumberType::Bool => unreachable!(),
        }
    }
}
impl<U> RangeStepInclusive<U>
where
    U: Unit,
{
    /// `step` is negative.
    fn next_back_step(&mut self, step: U) -> Option<(U, U)> {
        if self.exhausted {
            return None;
        }
        let val = self.end;
        if val.inner_value() == self.idx.inner_value() {
            self.exhausted = true;
            return Some((val, U::ZERO));
        }
        if val.inner_value() < self.idx.inner_value() {
            return None;
        }
        let prev = val + step;

        match U::Precision::PRIMITIVE_TYPE {
            NumberType::IntegerUnsigned | NumberType::IntegerSigned => {
                self.end = prev;
                Some((val, U::ZERO))
            }
            NumberType::Float => {
                // Before the start: the start is the next value
                self.end = if prev.inner_value() < self.idx.inner_value() { self.idx } else { prev };
                Some((val, U::ZERO))
            }
            NumberType::Bool => unreachable!(),
        }
    }
}

impl<U> IntoIteratorStep for RangeFrom<U>
where
    U: Unit + RangeDefault,
{
    type Step = U;
    type Item = U;
    type IntoIterStep = RangeStepInclusive<U>;
    fn into_iter_step(self) -> Self::IntoIterStep {
        (self.start..=U::RANGE_MAX).into_iter_step()
    }
}
impl<U> IntoIteratorStep for RangeInclusive<U>
where
    U: Unit,
{
    type Step = U;
    type Item = U;
    type IntoIterStep = RangeStepInclusive<U>;
    fn into_iter_step(self) -> Self::IntoIterStep {
        let (idx, end) = self.into_inner();
        RangeStepInclusive { idx, end, exhausted: false }
    }
}
impl<U> IntoIteratorStep for RangeToInclusive<U>
where
    U: Unit + RangeDefault,
{
    type Step = U;
    type Item = U;
    type IntoIterStep = RangeStepInclusive<U>;
    fn into_iter_step(self) -> Self::IntoIterStep {
        (U::RANGE_MIN..=self.end).into_iter_step()
    }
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
        assert_eq!(it.next_step(1), Some((0, 0)));
        assert_eq!(it.next_step(3), Some((1, 0)));
        assert_eq!(it.next_step(2), Some((4, 0)));
        // 6 + 5 is past the end: nothing is given
        assert_eq!(it.next_step(5), None);
        assert_eq!(it.next_step(4), Some((6, 0)));
        assert_eq!(it.next_step(1), None);
    }

    #[test]
    fn custom_step_back() {
        let mut it = (0..=10).into_iter_step();
        assert_eq!(it.next_step(-3), Some((10, 0)));
        assert_eq!(it.next_step(-1), Some((7, 0)));
        assert_eq!(it.next_step(2), Some((0, 0)));
        assert_eq!(it.next_step(4), Some((2, 0)));
        assert_eq!(it.next_step(-4), Some((6, 0)));
        assert_eq!(it.next_step(1), None);
    }

    #[test]
    fn custom_step_back_too_big() {
        let mut it = (0..10).into_iter_step();
        assert_eq!(it.next_step(-4), Some((6, 0)));
        assert_eq!(it.next_step(-4), Some((2, 0)));
        // 2 is left toward the start, but a whole step does not fit: nothing is given
        assert_eq!(it.next_step(-4), None);
        assert_eq!(it.next_step(-2), Some((0, 0)));
        assert_eq!(it.next_step(-1), None);
    }

    #[test]
    fn zero_step() {
        let mut it = (0..3).into_iter_step();
        assert_eq!(it.next_step(0), Some((0, 0)));
        assert_eq!(it.next_step(0), Some((0, 0)));
        assert_eq!(it.next_step(1), Some((0, 0)));
        assert_eq!((0..0).into_iter_step().next_step(0), None);
        assert_eq!((0..=3).into_iter_step_with(0).take(3).to_vec(), vec![0, 0, 0]);
        assert_eq!((0.5..1.0).into_iter_step_with(0.0).take(2).to_vec(), vec![0.5, 0.5]);
        // The last value of an inclusive range is given once
        let mut it = (3..=3).into_iter_step();
        assert_eq!(it.next_step(0), Some((3, 0)));
        assert_eq!(it.next_step(0), None);
    }

    #[test]
    fn step_with_is_still_custom() {
        let mut it = (0..10).into_iter_step_with(2);
        assert_eq!(it.next(), Some(0));
        assert_eq!(it.next_step(5), Some((2, 0)));
        assert_eq!(it.next(), Some(7));
        assert_eq!(it.next(), None);
    }

    #[test]
    fn step_by_one() {
        assert_eq!((3..6).into_iter_step().step_by_one().to_vec(), vec![3, 4, 5]);
        assert_eq!((3..6).into_iter_step_by_one().to_vec(), vec![3, 4, 5]);
        //assert_eq!(<u8 as IterStepMax>::iter(3).to_vec(), vec![0, 1, 2]);
    }

    #[test]
    fn range_inclusive_to_the_max() {
        assert_eq!((250..=u8::MAX).into_iter_step_by_one().to_vec(), vec![250, 251, 252, 253, 254, 255]);
    }

    #[test]
    fn range() {
        assert_eq!((-2..5).into_iter_step_with(1).to_vec(), vec![-2, -1, 0, 1, 2, 3, 4]);
    }

    #[test]
    fn range_rev() {
        assert_eq!((-2..5).into_iter_step_with(1).rev().to_vec(), vec![4, 3, 2, 1, 0, -1, -2]);
    }

    #[test]
    fn range_inclusive() {
        assert_eq!((-2..=5).into_iter_step_with(1).to_vec(), vec![-2, -1, 0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn range_inclusive_rev() {
        assert_eq!((-2..=5).into_iter_step_with(1).rev().to_vec(), vec![5, 4, 3, 2, 1, 0, -1, -2]);
    }

    #[test]
    fn range_float() {
        assert_eq!((0.5..2.5).into_iter_step_with(1.).to_vec(), vec![0.5, 1.5]);
    }

    #[test]
    fn range_rev_float() {
        assert_eq!((0.5..2.5).into_iter_step_with(1.).rev().to_vec(), vec![1.5, 0.5]);
    }

    #[test]
    fn range_inclusive_float() {
        assert_eq!((0.5..=2.5).into_iter_step_with(1.).to_vec(), vec![0.5, 1.5, 2.5]);
    }

    #[test]
    fn range_inclusive_rev_float() {
        assert_eq!((0.5..=2.5).into_iter_step_with(1.).rev().to_vec(), vec![2.5, 1.5, 0.5]);
    }

    #[test]
    fn range_float_2() {
        let values = (0.0..1.0).into_iter_step_with(0.3).to_vec();
        assert_eq!(values.len(), 3);
        assert_eq!(values[0], 0.0);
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
        assert_eq!(values.len(), 5);
        assert_eq!(values[0], 0.0);
        assert_eq!(values.last().copied().unwrap(), 1.0);
    }

    #[test]
    fn range_inclusive_rev_float_2() {
        let values = (0.0..=1.0).into_iter_step_with(0.3).rev().to_vec();
        assert_eq!(values.len(), 5);
        assert_eq!(values[0], 1.0);
        assert_eq!(values.last().copied().unwrap(), 0.);
    }

    #[test]
    fn range_shrinks_in_place() {
        let mut r = 0..10;
        assert_eq!(r.next_step(3), Some((0, 0)));
        assert_eq!(r, 3..10);
        assert_eq!(r.next_step(-2), Some((8, 0)));
        assert_eq!(r, 3..8);
    }

    #[test]
    fn hexga_range_shrinks_in_place() {
        let mut r = hexga_core::range::Range { start: 0, end: 3 };
        assert_eq!(r.next_step(1), Some((0, 0)));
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
}
