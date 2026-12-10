//! A grid as a spatial data structure ([`ispatial`]): its cells, found by their position. The hitbox of a cell is [`RectOf::SIZED_ONE`] (the shape of a cell), its bounding box the cell.
use super::*;
use crate::ispatial::{cell_entry, cell_entry_mut, cell_entry_ref};

/// The entry of a cell of a grid, moved out. Its hitbox (and its bounding box) is the cell, a [`RectOf`] of size one.
pub type GridEntry<T, Idx, const N: usize> = SpatialEntry<Vector<Idx, N>, T, RectOf<Idx, N>, Idx, N>;
/// The entry of a cell of a grid, borrowed.
pub type GridEntryRef<'a, T, Idx, const N: usize> = SpatialEntryRef<'a, Vector<Idx, N>, T, RectOf<Idx, N>, Idx, N>;
/// The entry of a cell of a grid, borrowed mutably.
pub type GridEntryMut<'a, T, Idx, const N: usize> = SpatialEntryMut<'a, Vector<Idx, N>, T, RectOf<Idx, N>, Idx, N>;

/// Every cell, with its position.
impl<'a, T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> IntoIterator for &'a GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    type Item = GridEntryRef<'a, T, Idx, N>;
    type IntoIter = std::iter::Map<GridViewIter<'a, GridOf<T, Idx, N, B, E, F, S, A>, T, Idx, N>, fn((Vector<Idx, N>, &'a T)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        GridViewIter::new(self).map(cell_entry_ref as fn((Vector<Idx, N>, &'a T)) -> Self::Item)
    }
}

/// Every cell, with its position.
impl<'a, T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> IntoIterator for &'a mut GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    type Item = GridEntryMut<'a, T, Idx, N>;
    type IntoIter = std::iter::Map<GridViewIterMut<'a, GridOf<T, Idx, N, B, E, F, S, A>, T, Idx, N>, fn((Vector<Idx, N>, &'a mut T)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        GridViewIterMut::new(self).map(cell_entry_mut as fn((Vector<Idx, N>, &'a mut T)) -> Self::Item)
    }
}

/// Every cell moved out, with its position, in the memory order.
impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> IntoIterator for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    type Item = GridEntry<T, Idx, N>;
    type IntoIter = GridIntoIter<T, Idx, N, B, A>;

    fn into_iter(self) -> Self::IntoIter {
        GridIntoIter {
            size: self.size,
            values: self.values.into_iter().enumerate(),
            marker: PhantomData,
        }
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    /// Every cell moved out as `(position, value)`, in the memory order.
    ///
    /// Shadows [`IntoIterator::into_iter`] for method calls only: `for entry in grid` still yields [`GridEntry`]s.
    /// See also `iter` and `iter_mut`, which yield `(position, &value)` and `(position, &mut value)`.
    ///
    /// ```
    /// use hexga_math::prelude::*;
    /// use hexga_spatial::prelude::*;
    ///
    /// let grid = Grid2::from_fn(vec2i(2, 1), |p| p.x);
    /// let pairs: Vec<_> = grid.clone().into_iter().collect();
    /// assert_eq!(pairs, vec![(vec2i(0, 0), 0), (vec2i(1, 0), 1)]);
    ///
    /// for entry in grid {
    ///     assert_eq!(entry.key.x, entry.value);
    /// }
    /// ```
    #[allow(clippy::should_implement_trait)]
    pub fn into_iter(self) -> impl ExactSizeIterator<Item = (Vector<Idx, N>, T)> + FusedIterator {
        IntoIterator::into_iter(self).map(|entry| (entry.key, entry.value))
    }
}

/// The cells of a grid moved out, with their position: see the [`IntoIterator`] of [`GridOf`].
pub struct GridIntoIter<T, Idx, const N: usize, B, A: Allocator = AllocGlobal> {
    size: Vector<Idx, N>,
    values: std::iter::Enumerate<<Vec<T, A> as IntoIterator>::IntoIter>,
    marker: PhantomData<B>,
}

impl<T, Idx, const N: usize, B, A: Allocator> Iterator for GridIntoIter<T, Idx, N, B, A>
where
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    type Item = GridEntry<T, Idx, N>;

    fn next(&mut self) -> Option<Self::Item> {
        let (index, value) = self.values.next()?;
        // The grid has a value at every index of its size.
        let pos = unsafe { B::to_source_unchecked(&self.size, index) };
        Some(cell_entry((pos, value)))
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.values.size_hint()
    }
}
impl<T, Idx, const N: usize, B, A: Allocator> ExactSizeIterator for GridIntoIter<T, Idx, N, B, A>
where
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
}
impl<T, Idx, const N: usize, B, A: Allocator> FusedIterator for GridIntoIter<T, Idx, N, B, A>
where
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
}
