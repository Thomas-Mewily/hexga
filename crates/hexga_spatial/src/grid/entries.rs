//! A grid as a spatial data structure ([`ISpatialRef`], [`ISpatialMut`], [`ISpatial`]): its cells, found by their position.
use super::*;

/// The entry of a cell of a grid.
pub type GridEntry<T, Idx, const N: usize> = SpatialEntry<Idx, Vector<Idx, N>, T, N>;

impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone> ISpatialRef<Idx, N> for GridOf<T, Idx, N, B, F, S, A>
where
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    type Key = Vector<Idx, N>;
    type Value = T;

    fn at<'a>(&'a self, pos: Vector<Idx, N>) -> impl Iterator<Item = GridEntry<&'a T, Idx, N>>
    where
        T: 'a,
    {
        self.get(pos).map(|value| cell_entry((pos, value))).into_iter()
    }
    fn rect_of(&self, pos: Vector<Idx, N>) -> Option<Rectangle<Idx, N>> {
        self.rect().is_inside(pos).then(|| Rectangle::new(pos, Vector::ONE))
    }

    fn entries<'a>(&'a self) -> impl Iterator<Item = GridEntry<&'a T, Idx, N>>
    where
        T: 'a,
    {
        self.into_iter()
    }

    fn iter_rect<'a>(&'a self, rect: Rectangle<Idx, N>) -> impl Iterator<Item = GridEntry<&'a T, Idx, N>>
    where
        T: 'a,
    {
        // Every position of the intersection is inside the grid.
        self.rect().intersect_or_empty(rect).iter_index().map(move |pos| cell_entry((pos, unsafe { self.get_unchecked(pos) })))
    }

    fn bounding_box(&self) -> Option<Rectangle<Idx, N>> {
        (self.len() > 0).then(|| self.rect())
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone> ISpatialMut<Idx, N> for GridOf<T, Idx, N, B, F, S, A>
where
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    fn at_mut<'a>(&'a mut self, pos: Vector<Idx, N>) -> impl Iterator<Item = GridEntry<&'a mut T, Idx, N>>
    where
        T: 'a,
    {
        self.get_mut(pos).map(|value| cell_entry((pos, value))).into_iter()
    }

    fn entries_mut<'a>(&'a mut self) -> impl Iterator<Item = GridEntry<&'a mut T, Idx, N>>
    where
        T: 'a,
    {
        self.into_iter()
    }

    fn iter_rect_mut<'a>(&'a mut self, rect: Rectangle<Idx, N>) -> impl Iterator<Item = GridEntry<&'a mut T, Idx, N>>
    where
        T: 'a,
    {
        GridViewIterMut::from_rect_intersect(self, rect).map(cell_entry)
    }
}

/// Every cell, with its position.
impl<'a, T, Idx, const N: usize, B, F, S, A: Allocator + Clone> IntoIterator for &'a GridOf<T, Idx, N, B, F, S, A>
where
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    type Item = GridEntry<&'a T, Idx, N>;
    type IntoIter = std::iter::Map<GridViewIter<'a, GridOf<T, Idx, N, B, F, S, A>, T, Idx, N>, fn((Vector<Idx, N>, &'a T)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        GridViewIter::new(self).map(cell_entry as fn((Vector<Idx, N>, &'a T)) -> Self::Item)
    }
}

/// Every cell, with its position.
impl<'a, T, Idx, const N: usize, B, F, S, A: Allocator + Clone> IntoIterator for &'a mut GridOf<T, Idx, N, B, F, S, A>
where
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    type Item = GridEntry<&'a mut T, Idx, N>;
    type IntoIter = std::iter::Map<GridViewIterMut<'a, GridOf<T, Idx, N, B, F, S, A>, T, Idx, N>, fn((Vector<Idx, N>, &'a mut T)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        GridViewIterMut::new(self).map(cell_entry as fn((Vector<Idx, N>, &'a mut T)) -> Self::Item)
    }
}

/// Every cell moved out, with its position, in the memory order.
impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone> IntoIterator for GridOf<T, Idx, N, B, F, S, A>
where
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

impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone> GridOf<T, Idx, N, B, F, S, A>
where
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
    ///     assert_eq!(entry.id.x, entry.value);
    /// }
    /// ```
    #[allow(clippy::should_implement_trait)]
    pub fn into_iter(self) -> impl ExactSizeIterator<Item = (Vector<Idx, N>, T)> + FusedIterator {
        IntoIterator::into_iter(self).map(|entry| (entry.id, entry.value))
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
