//! Memory layouts of a grid: the bijection between a position and the index of its value.
use super::*;

/// A bijection between the positions of a grid and the indices of its values, with the grid size as the context.
///
/// Blanket implemented for every matching [`BijectionFn`].
pub trait GridBijection<Idx, const N: usize>: BijectionFn<Vector<Idx, N>, Source = Vector<Idx, N>, Target = usize>
where
    Idx: Integer,
{
}
impl<B, Idx, const N: usize> GridBijection<Idx, N> for B
where
    B: BijectionFn<Vector<Idx, N>, Source = Vector<Idx, N>, Target = usize>,
    Idx: Integer,
{
}

/// The default memory layout of a N-dimensional grid: the first axis is contiguous, then the second one...
///
/// In 2D, see [`RowMajor`]: row after row, from the bottom row (`y = 0`) to the top one.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct BijectionVectorToUsize;

/// [`BijectionVectorToUsize`] in 2D: row after row, from the bottom row (`y = 0`) to the top one.
pub type RowMajor = BijectionVectorToUsize;

unsafe impl<Idx, const N: usize> BijectionFn<Vector<Idx, N>> for BijectionVectorToUsize
where
    Idx: Integer,
{
    type Source = Vector<Idx, N>;
    type Target = usize;

    #[inline(always)]
    fn to_target(size: &Vector<Idx, N>, pos: Vector<Idx, N>) -> Option<usize> {
        pos.is_inside(*size).then(|| unsafe { pos.to_index_unchecked(*size) })
    }
    #[inline(always)]
    fn to_source(size: &Vector<Idx, N>, index: usize) -> Option<Vector<Idx, N>> {
        (index < size.area_usize()).then(|| unsafe { Vector::<Idx, N>::from_index_unchecked(index, *size) })
    }
    #[inline(always)]
    unsafe fn to_target_unchecked(size: &Vector<Idx, N>, pos: Vector<Idx, N>) -> usize {
        unsafe { pos.to_index_unchecked(*size) }
    }
    #[inline(always)]
    unsafe fn to_source_unchecked(size: &Vector<Idx, N>, index: usize) -> Vector<Idx, N> {
        unsafe { Vector::<Idx, N>::from_index_unchecked(index, *size) }
    }
}

/// The memory layout of an image: row after row, from the top row (`y = size.y - 1`) to the bottom one (`y = 0`).
///
/// It matches the layout used by most image formats, so encoding an image doesn't need to reorder its pixels.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct RowMajorYDown;

impl RowMajorYDown {
    #[inline(always)]
    fn flip_y<Idx: Integer>(mut pos: Vector2<Idx>, size: Vector2<Idx>) -> Vector2<Idx> {
        pos.y = size.y - pos.y - Idx::ONE;
        pos
    }
}

unsafe impl<Idx> BijectionFn<Vector2<Idx>> for RowMajorYDown
where
    Idx: Integer,
{
    type Source = Vector2<Idx>;
    type Target = usize;

    #[inline(always)]
    fn to_target(size: &Vector2<Idx>, pos: Vector2<Idx>) -> Option<usize> {
        pos.is_inside(*size).then(|| unsafe { Self::to_target_unchecked(size, pos) })
    }
    #[inline(always)]
    fn to_source(size: &Vector2<Idx>, index: usize) -> Option<Vector2<Idx>> {
        (index < size.area_usize()).then(|| unsafe { Self::to_source_unchecked(size, index) })
    }
    #[inline(always)]
    unsafe fn to_target_unchecked(size: &Vector2<Idx>, pos: Vector2<Idx>) -> usize {
        unsafe { <RowMajor as BijectionFn<Vector2<Idx>>>::to_target_unchecked(size, Self::flip_y(pos, *size)) }
    }
    #[inline(always)]
    unsafe fn to_source_unchecked(size: &Vector2<Idx>, index: usize) -> Vector2<Idx> {
        Self::flip_y(unsafe { <RowMajor as BijectionFn<Vector2<Idx>>>::to_source_unchecked(size, index) }, *size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trip<B, const N: usize>(size: Vector<int, N>)
    where
        B: GridBijection<int, N>,
    {
        let mut seen = vec![false; size.area_usize()];
        for pos in size.iter_index() {
            let index = B::to_target(&size, pos).expect("inside position");
            assert!(!seen[index], "two positions share the index {index}");
            seen[index] = true;
            assert_eq!(B::to_source(&size, index), Some(pos));
        }
        assert!(seen.iter().all(|s| *s));
        assert_eq!(B::to_source(&size, size.area_usize()), None);
    }

    #[test]
    fn vector_to_usize_round_trip() {
        round_trip::<BijectionVectorToUsize, 1>(vector([5]));
        round_trip::<BijectionVectorToUsize, 2>(vec2i(0, 0));
        round_trip::<BijectionVectorToUsize, 2>(vec2i(1, 4));
        round_trip::<BijectionVectorToUsize, 2>(vec2i(3, 4));
        round_trip::<BijectionVectorToUsize, 3>(vector([2, 3, 4]));
    }

    #[test]
    fn row_major_y_down_round_trip() {
        round_trip::<RowMajorYDown, 2>(vec2i(0, 0));
        round_trip::<RowMajorYDown, 2>(vec2i(1, 4));
        round_trip::<RowMajorYDown, 2>(vec2i(3, 4));
    }

    #[test]
    fn row_major_y_down_starts_with_the_top_row() {
        let size = vec2i(3, 4);
        assert_eq!(RowMajorYDown::to_target(&size, vec2i(0, 3)), Some(0));
        assert_eq!(RowMajorYDown::to_target(&size, vec2i(2, 0)), Some(11));
        assert_eq!(RowMajorYDown::to_target(&size, vec2i(0, 4)), None);
    }
}
