//! Small helpers shared by the spatial data structures.
use super::*;

/// One of two iterators, to return either from a function.
pub(crate) enum Either<L, R> {
    Left(L),
    Right(R),
}

impl<L, R> Iterator for Either<L, R>
where
    L: Iterator,
    R: Iterator<Item = L::Item>,
{
    type Item = L::Item;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Left(left) => left.next(),
            Self::Right(right) => right.next(),
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        match self {
            Self::Left(left) => left.size_hint(),
            Self::Right(right) => right.size_hint(),
        }
    }
}

/// The smallest rectangle containing both.
pub(crate) fn rect_union<P, const N: usize>(a: Rectangle<P, N>, b: Rectangle<P, N>) -> Rectangle<P, N>
where
    P: Number,
{
    let (a_end, b_end) = (a.pos + a.size, b.pos + b.size);
    let pos: [P; N] = std::array::from_fn(|axis| if b.pos[axis] < a.pos[axis] { b.pos[axis] } else { a.pos[axis] });
    let end: [P; N] = std::array::from_fn(|axis| if b_end[axis] > a_end[axis] { b_end[axis] } else { a_end[axis] });
    let pos = Vector::from(pos);
    Rectangle::new(pos, Vector::from(end) - pos)
}

/// Closed intervals: touching rectangles overlap, and an empty rectangle is a point.
pub(crate) fn overlaps<P, const N: usize>(a: &Rectangle<P, N>, b: &Rectangle<P, N>) -> bool
where
    P: Number,
{
    (0..N).all(|axis| a.pos[axis] <= b.pos[axis] + b.size[axis] && b.pos[axis] <= a.pos[axis] + a.size[axis])
}

/// `inner` is inside `outer`, its border included.
pub(crate) fn contains<P, const N: usize>(outer: &Rectangle<P, N>, inner: &Rectangle<P, N>) -> bool
where
    P: Number,
{
    (0..N).all(|axis| outer.pos[axis] <= inner.pos[axis] && inner.pos[axis] + inner.size[axis] <= outer.pos[axis] + outer.size[axis])
}

/// Whether the number has a fractional part (a float), as opposed to an integer: only a float has a half.
pub(crate) fn has_fraction<P: Number>() -> bool {
    P::HALF_OR_ONE != P::ONE
}

/// The integer positions inside a rectangle (its end excluded): the first and the last on each axis,
/// as `i64` so that `pos + size` can't overflow. `None` when it is empty.
pub(crate) fn rect_to_range<Idx, const N: usize>(rect: Rectangle<Idx, N>) -> Option<([i64; N], [i64; N])>
where
    Idx: Integer,
{
    let mut min = [0; N];
    let mut max = [0; N];
    for axis in 0..N {
        let pos: i64 = rect.pos[axis].cast_into();
        let size: i64 = rect.size[axis].cast_into();
        if size <= 0 {
            return None;
        }
        min[axis] = pos;
        max[axis] = pos.saturating_add(size - 1);
    }
    Some((min, max))
}

/// The number of positions from `min` to `max` (both included), saturating.
pub(crate) fn range_count<const N: usize>(min: [i64; N], max: [i64; N]) -> u64 {
    (0..N)
        .map(|axis| match max[axis].checked_sub(min[axis]) {
            Some(span) if span < 0 => 0,
            Some(span) => (span as u64).saturating_add(1),
            None => u64::MAX,
        })
        .fold(1, u64::saturating_mul)
}

/// `pos` is from `min` to `max`, both included.
pub(crate) fn range_contains<const N: usize>(min: &[i64; N], max: &[i64; N], pos: &[i64; N]) -> bool {
    (0..N).all(|axis| min[axis] <= pos[axis] && pos[axis] <= max[axis])
}

/// Every position from `min` to `max` (both included), the first axis first.
pub(crate) struct RangeIter<const N: usize> {
    min: [i64; N],
    max: [i64; N],
    next: Option<[i64; N]>,
}

impl<const N: usize> RangeIter<N> {
    pub(crate) fn new(min: [i64; N], max: [i64; N]) -> Self {
        let empty = (0..N).any(|axis| min[axis] > max[axis]);
        Self { min, max, next: (!empty).then_some(min) }
    }
}

impl<const N: usize> Iterator for RangeIter<N> {
    type Item = [i64; N];

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.next?;
        let mut next = current;
        self.next = None;
        for axis in 0..N {
            if next[axis] < self.max[axis] {
                next[axis] += 1;
                self.next = Some(next);
                break;
            }
            next[axis] = self.min[axis];
        }
        Some(current)
    }
}

/// Some values are equal (`O(n²)`, for the few values of a `get_many_mut`).
pub(crate) fn have_duplicates<T: PartialEq>(values: &[T]) -> bool {
    values.iter().enumerate().any(|(i, a)| values[i + 1..].contains(a))
}

/// One of two iterators, to return either from a function.
pub(crate) enum EitherIter<L, R> {
    Left(L),
    Right(R),
}
impl<L, R, T> Iterator for EitherIter<L, R>
where
    L: Iterator<Item = T>,
    R: Iterator<Item = T>,
{
    type Item = T;

    fn next(&mut self) -> Option<T> {
        match self {
            Self::Left(iter) => iter.next(),
            Self::Right(iter) => iter.next(),
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        match self {
            Self::Left(iter) => iter.size_hint(),
            Self::Right(iter) => iter.size_hint(),
        }
    }
}
