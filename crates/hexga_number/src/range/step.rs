use super::*;

/// An iterator that is told how far to go on each call: the step is given to [`IteratorStep::next_step`], not stored in the iterator.
///
/// With [`IteratorStep::step_with`] or [`IteratorStep::step_by_one`] it becomes an [`Iterator`] with a fixed step.
///
/// Once it returns [`None`] for a step, it keeps returning [`None`] for that step.
pub trait IteratorStep {
    type Step;
    type Item;

    /// The next value, then moves `step` forward.
    ///
    /// A negative step takes the next value from the end and moves backward: `next_step(-step)` is the `next_back` of a [`DoubleEndedIterator`].
    ///
    /// Named `next_step` and not `next`: [`StepWith`] implements both [`Iterator`] and this trait, a second `next` would make `.next()` ambiguous.
    fn next_step(&mut self, step: Self::Step) -> Option<Self::Item>;

    /// An [`Iterator`] that always moves `step` forward. A zero step gives an empty iterator (not well defined).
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
    fn next_step(&mut self, step: Self::Step) -> Option<Self::Item> {
        (**self).next_step(step)
    }
}
/// Converts into an [`IteratorStep`], like [`IntoIterator`].
pub trait IntoIteratorStep {
    type Step;
    type Item;
    type IntoIterStep: IteratorStep<Step = Self::Step, Item = Self::Item>;

    /// An iterator that takes the step on each call.
    fn iter_step(self) -> Self::IntoIterStep;

    /// An [`Iterator`] that always moves `step` forward. A zero step gives an empty iterator (not well defined).
    fn iter_step_with(self, step: Self::Step) -> StepWith<Self::IntoIterStep>
    where
        Self: Sized,
    {
        self.iter_step().step_with(step)
    }
    /// An [`Iterator`] that always moves one forward.
    fn iter_step_by_one(self) -> StepWith<Self::IntoIterStep>
    where
        Self: Sized,
        Self::Step: One,
    {
        self.iter_step().step_by_one()
    }
}
impl<I> IntoIteratorStep for I
where
    I: IteratorStep,
{
    type Step = I::Step;
    type Item = I::Item;
    type IntoIterStep = I;
    fn iter_step(self) -> Self::IntoIterStep {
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
    I::Step: Clone,
{
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next_step(self.step.clone())
    }
}
/// Steps with `-step`: only when the step can be negative, so not for unsigned integers.
impl<I> DoubleEndedIterator for StepWith<I>
where
    I: IteratorStep,
    I::Step: Clone + Neg<Output = I::Step>,
{
    fn next_back(&mut self) -> Option<Self::Item> {
        self.iter.next_step(-self.step.clone())
    }
}
impl<I> FusedIterator for StepWith<I>
where
    I: IteratorStep,
    I::Step: Clone,
{
}
impl<I> IteratorStep for StepWith<I>
where
    I: IteratorStep,
{
    type Step = I::Step;
    type Item = I::Item;
    fn next_step(&mut self, step: Self::Step) -> Option<Self::Item> {
        self.iter.next_step(step)
    }
}

// Todo : Remove once the Step trait will be stabilized
pub trait IterStepMax: Unit + One {
    // Using Range, last value is excluded
    fn iter(max_excluded: Self) -> StepWith<RangeStep<Self>> {
        (Self::ZERO..max_excluded).iter_step_by_one()
    }
}
impl<U> IterStepMax for U where U: Unit + One {}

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
        (Self::RANGE_MIN..Self::RANGE_MAX).iter_step_with(step)
    }
}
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
        (Self::RANGE_MIN..=Self::RANGE_MAX).iter_step_with(step)
    }
}

/// Steps over `idx..end`: a value is given when a whole step from it still fits before `end`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RangeStep<U>
where
    U: Unit,
{
    pub idx: U,
    /// Excluded.
    pub end: U,
}

impl<U> IteratorStep for RangeStep<U>
where
    U: Unit,
{
    type Step = U;
    type Item = U;

    /// A negative step takes from the end.
    fn next_step(&mut self, step: U) -> Option<U> {
        if step.inner_value() < U::ZERO.inner_value() {
            return self.next_back_step(step);
        }
        let val = self.idx;
        if val.inner_value() > (self.end - step).inner_value() {
            return None;
        }
        self.idx += step;

        match U::Precision::PRIMITIVE_TYPE {
            NumberType::IntegerUnsigned | NumberType::IntegerSigned => Some(val),
            // Reached the limit of floating-point precision
            NumberType::Float => (self.idx != val).then_some(val),
            NumberType::Bool => unreachable!(),
        }
    }
}
impl<U> RangeStep<U>
where
    U: Unit,
{
    /// `step` is negative.
    fn next_back_step(&mut self, step: U) -> Option<U> {
        let end = self.end;
        let val = end + step;
        if val.inner_value() >= self.idx.inner_value() {
            self.end = val;
            return match U::Precision::PRIMITIVE_TYPE {
                NumberType::IntegerUnsigned | NumberType::IntegerSigned => Some(val),
                // Reached the limit of floating-point precision
                NumberType::Float => (self.end != end).then_some(val),
                NumberType::Bool => unreachable!(),
            };
        }
        match U::Precision::PRIMITIVE_TYPE {
            NumberType::IntegerUnsigned | NumberType::IntegerSigned => None,
            // Less than a step is left: stops at the first value
            NumberType::Float => {
                if self.end.inner_value() > self.idx.inner_value() {
                    self.end = self.idx;
                    Some(self.idx)
                } else {
                    None
                }
            }
            NumberType::Bool => unreachable!(),
        }
    }
}

impl<U> IntoIteratorStep for Range<U>
where
    U: Unit,
{
    type Step = U;
    type Item = U;
    type IntoIterStep = RangeStep<U>;
    fn iter_step(self) -> Self::IntoIterStep {
        RangeStep { idx: self.start, end: self.end }
    }
}
impl<U> IntoIteratorStep for RangeTo<U>
where
    U: Unit + RangeDefault,
{
    type Step = U;
    type Item = U;
    type IntoIterStep = RangeStep<U>;
    fn iter_step(self) -> Self::IntoIterStep {
        (U::RANGE_MIN..self.end).iter_step()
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
    fn next_step(&mut self, step: U) -> Option<U> {
        if step.inner_value() < U::ZERO.inner_value() {
            return self.next_back_step(step);
        }
        if self.exhausted {
            return None;
        }
        let val = self.idx;
        if val.inner_value() == self.end.inner_value() {
            self.exhausted = true;
            return Some(val);
        }
        if val.inner_value() > self.end.inner_value() {
            return None;
        }
        let next = val + step;

        match U::Precision::PRIMITIVE_TYPE {
            NumberType::IntegerUnsigned | NumberType::IntegerSigned => {
                self.idx = next;
                Some(val)
            }
            NumberType::Float => {
                // Reached the limit of floating-point precision
                if next == val {
                    return None;
                }
                // Past the end: the end is the next value
                self.idx = if next.inner_value() > self.end.inner_value() { self.end } else { next };
                Some(val)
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
    fn next_back_step(&mut self, step: U) -> Option<U> {
        if self.exhausted {
            return None;
        }
        let val = self.end;
        if val.inner_value() == self.idx.inner_value() {
            self.exhausted = true;
            return Some(val);
        }
        if val.inner_value() < self.idx.inner_value() {
            return None;
        }
        let prev = val + step;

        match U::Precision::PRIMITIVE_TYPE {
            NumberType::IntegerUnsigned | NumberType::IntegerSigned => {
                self.end = prev;
                Some(val)
            }
            NumberType::Float => {
                // Reached the limit of floating-point precision
                if prev == val {
                    return None;
                }
                // Before the start: the start is the next value
                self.end = if prev.inner_value() < self.idx.inner_value() { self.idx } else { prev };
                Some(val)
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
    fn iter_step(self) -> Self::IntoIterStep {
        (self.start..=U::RANGE_MAX).iter_step()
    }
}
impl<U> IntoIteratorStep for RangeInclusive<U>
where
    U: Unit,
{
    type Step = U;
    type Item = U;
    type IntoIterStep = RangeStepInclusive<U>;
    fn iter_step(self) -> Self::IntoIterStep {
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
    fn iter_step(self) -> Self::IntoIterStep {
        (U::RANGE_MIN..=self.end).iter_step()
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
        let mut it = (0..10).iter_step();
        assert_eq!(it.next_step(1), Some(0));
        assert_eq!(it.next_step(3), Some(1));
        assert_eq!(it.next_step(2), Some(4));
        // 6 + 5 is past the end, a smaller step still fits
        assert_eq!(it.next_step(5), None);
        assert_eq!(it.next_step(4), Some(6));
        assert_eq!(it.next_step(1), None);
    }

    #[test]
    fn custom_step_back() {
        let mut it = (0..=10).iter_step();
        assert_eq!(it.next_step(-3), Some(10));
        assert_eq!(it.next_step(-1), Some(7));
        assert_eq!(it.next_step(2), Some(0));
        assert_eq!(it.next_step(4), Some(2));
        assert_eq!(it.next_step(-4), Some(6));
        assert_eq!(it.next_step(1), None);
    }

    #[test]
    fn step_with_is_still_custom() {
        let mut it = (0..10).iter_step_with(2);
        assert_eq!(it.next(), Some(0));
        assert_eq!(it.next_step(5), Some(2));
        assert_eq!(it.next(), Some(7));
        assert_eq!(it.next(), None);
    }

    #[test]
    fn step_by_one() {
        assert_eq!((3..6).iter_step().step_by_one().to_vec(), vec![3, 4, 5]);
        assert_eq!((3..6).iter_step_by_one().to_vec(), vec![3, 4, 5]);
        assert_eq!(<u8 as IterStepMax>::iter(3).to_vec(), vec![0, 1, 2]);
    }

    #[test]
    fn range_inclusive_to_the_max() {
        assert_eq!((250..=u8::MAX).iter_step_by_one().to_vec(), vec![250, 251, 252, 253, 254, 255]);
    }

    #[test]
    fn range() {
        assert_eq!((-2..5).iter_step_with(1).to_vec(), vec![-2, -1, 0, 1, 2, 3, 4]);
    }

    #[test]
    fn range_rev() {
        assert_eq!((-2..5).iter_step_with(1).rev().to_vec(), vec![4, 3, 2, 1, 0, -1, -2]);
    }

    #[test]
    fn range_inclusive() {
        assert_eq!((-2..=5).iter_step_with(1).to_vec(), vec![-2, -1, 0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn range_inclusive_rev() {
        assert_eq!((-2..=5).iter_step_with(1).rev().to_vec(), vec![5, 4, 3, 2, 1, 0, -1, -2]);
    }

    #[test]
    fn range_float() {
        assert_eq!((0.5..2.5).iter_step_with(1.).to_vec(), vec![0.5, 1.5]);
    }

    #[test]
    fn range_rev_float() {
        assert_eq!((0.5..2.5).iter_step_with(1.).rev().to_vec(), vec![1.5, 0.5]);
    }

    #[test]
    fn range_inclusive_float() {
        assert_eq!((0.5..=2.5).iter_step_with(1.).to_vec(), vec![0.5, 1.5, 2.5]);
    }

    #[test]
    fn range_inclusive_rev_float() {
        assert_eq!((0.5..=2.5).iter_step_with(1.).rev().to_vec(), vec![2.5, 1.5, 0.5]);
    }

    #[test]
    fn range_float_2() {
        let values = (0.0..1.0).iter_step_with(0.3).to_vec();
        assert_eq!(values.len(), 3);
        assert_eq!(values[0], 0.0);
        assert!(values.last().copied().unwrap() <= 0.95);
    }

    #[test]
    fn range_rev_float_2() {
        let values = (0.0..1.0f32).iter_step_with(0.3).rev().to_vec();
        assert_eq!(values.len(), 4);
        assert!((values[0] - 0.7).abs() <= 0.00001);
        assert_eq!(values.last().copied().unwrap(), 0.);
    }

    #[test]
    fn range_inclusive_float_2() {
        let values = (0.0..=1.0).iter_step_with(0.3).to_vec();
        assert_eq!(values.len(), 5);
        assert_eq!(values[0], 0.0);
        assert_eq!(values.last().copied().unwrap(), 1.0);
    }

    #[test]
    fn range_inclusive_rev_float_2() {
        let values = (0.0..=1.0).iter_step_with(0.3).rev().to_vec();
        assert_eq!(values.len(), 5);
        assert_eq!(values[0], 1.0);
        assert_eq!(values.last().copied().unwrap(), 0.);
    }
}
