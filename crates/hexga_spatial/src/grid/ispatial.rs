//! The spatial interface ([`ispatial`]) of the grids: a view and a mutable view.
//! A grid cell can't move, so a grid has no moving view.
//!
//! The hitbox of a cell is [`RectOf::SIZED_ONE`] (the shape of a cell), its bounding box is the cell (a rectangle
//! of size one at its position): the distance to a cell is the one of its bounding box.
use super::*;
use crate::ispatial::{cell_box, cell_distance, cell_entry_mut, cell_entry_ref, cells_touching};
use std::collections::HashMap;

/// The hitbox of a grid cell: [`RectOf::SIZED_ONE`].
type Cell<Idx, const N: usize> = RectOf<Idx, N>;

/// The cells of a grid view, searched by a nearest search: their keys are their positions.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GridNearestCells<Idx, const N: usize> {
    /// The rectangle of the view in the grid.
    view: RectOf<Idx, N>,
}

impl<Idx, const N: usize> SpatialNearestSource<Vector<Idx, N>, Cell<Idx, N>, Idx, N> for GridNearestCells<Idx, N>
where
    Idx: Integer,
{
    fn nearest_len(&self) -> usize {
        self.view.size.area_usize()
    }
    fn nearest_view(&self) -> Option<RectOf<Idx, N>> {
        None
    }
    fn nearest_query(&self, area: Option<RectOf<Idx, N>>) -> impl Iterator<Item = Vector<Idx, N>> {
        area.map_or(self.view, |area| cells_touching(self.view, area)).iter_index()
    }
    fn nearest_distance<Q>(&self, pos: Vector<Idx, N>, target: &Q) -> Option<(Idx, RectOf<Idx, N>)>
    where
        Cell<Idx, N>: Distance<Q, Output = Idx>,
    {
        pos.is_inside_rect(self.view).then(|| cell_distance(pos, target))
    }
}

/// The cells of a mutable grid view, searched by a nearest search: the values not given yet.
pub struct GridNearestCellsMut<'b, T, Idx, const N: usize> {
    cells: GridNearestCells<Idx, N>,
    values: HashMap<Vector<Idx, N>, &'b mut T>,
}

impl<'b, T, Idx, const N: usize> SpatialNearestSource<Vector<Idx, N>, Cell<Idx, N>, Idx, N> for GridNearestCellsMut<'b, T, Idx, N>
where
    Idx: Integer,
{
    fn nearest_len(&self) -> usize {
        self.cells.nearest_len()
    }
    fn nearest_view(&self) -> Option<RectOf<Idx, N>> {
        self.cells.nearest_view()
    }
    fn nearest_query(&self, area: Option<RectOf<Idx, N>>) -> impl Iterator<Item = Vector<Idx, N>> {
        self.cells.nearest_query(area)
    }
    fn nearest_distance<Q>(&self, pos: Vector<Idx, N>, target: &Q) -> Option<(Idx, RectOf<Idx, N>)>
    where
        Cell<Idx, N>: Distance<Q, Output = Idx>,
    {
        self.cells.nearest_distance(pos, target)
    }
}
impl<'b, T, Idx, const N: usize> SpatialNearestTake<Vector<Idx, N>> for GridNearestCellsMut<'b, T, Idx, N>
where
    Idx: Integer,
{
    type Item = SpatialEntryMut<'b, Vector<Idx, N>, T, Cell<Idx, N>, Idx, N>;

    fn nearest_take(&mut self, pos: Vector<Idx, N>) -> Option<Self::Item> {
        self.values.remove(&pos).map(|value| cell_entry_mut((pos, value)))
    }
}

/// The cells of the view (in the grid), by key, the nearest to a target first.
macro_rules! impl_read {
    ($view:ident) => {
        /// Only the cells inside the view, by their position in the grid ([`Get`]).
        impl<'a, G, T, Idx, const N: usize> ISpatialGetValue<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for $view<'a, G, T, Idx, N>
        where
            G: IGrid<T, Idx, N>,
            Idx: Integer,
        {
            fn to_entry<'b>(entry: Self::Ref<'b>) -> SpatialEntryRef<'b, Vector<Idx, N>, T, Cell<Idx, N>, Idx, N>
            where
                Self: 'b,
            {
                entry
            }
        }
        /// The cell (a rectangle of size one at its position), for any position of the grid.
        impl<'a, G, T, Idx, const N: usize> ISpatialGetHitbox<Vector<Idx, N>, Cell<Idx, N>> for $view<'a, G, T, Idx, N>
        where
            G: IGrid<T, Idx, N>,
            Idx: Integer,
        {
            fn get_hitbox(&self, pos: Vector<Idx, N>) -> Option<Cell<Idx, N>> {
                pos.is_inside_rect(self.parts().0.rect()).then(|| cell_box(pos))
            }
        }
        impl<'a, G, T, Idx, const N: usize> ISpatialIterNearestId<Vector<Idx, N>, Cell<Idx, N>, Idx, N> for $view<'a, G, T, Idx, N>
        where
            G: IGrid<T, Idx, N>,
            Idx: Integer,
        {
            type IterNearestId<'b, Q, W>
                = SpatialNearestIds<Vector<Idx, N>, Cell<Idx, N>, Idx, N, Q, GridNearestCells<Idx, N>, W>
            where
                Self: 'b,
                Cell<Idx, N>: 'b + Distance<Q, Output = Idx>,
                Q: 'b,
                W: BorrowMut<SpatialNearestSearch<Vector<Idx, N>, Idx, N>>;

            fn iter_nearest_id_in<'b, Q, W>(&'b self, buffer: W, search: SpatialNearest<Vector<Idx, N>, Q, Idx, N>) -> Self::IterNearestId<'b, Q, W>
            where
                Cell<Idx, N>: 'b + Distance<Q, Output = Idx>,
                Q: 'b,
                W: BorrowMut<SpatialNearestSearch<Vector<Idx, N>, Idx, N>>,
            {
                SpatialNearestIds::new_in(buffer, GridNearestCells { view: self.parts().1 }, search)
            }
        }
        /// By [`Get`]: the entries of the keys of [`ISpatialIterNearestId`].
        impl<'a, G, T, Idx, const N: usize> ISpatialIterNearest<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for $view<'a, G, T, Idx, N>
        where
            G: IGrid<T, Idx, N>,
            Idx: Integer,
        {
            type IterNearest<'b, Q, W>
                = SpatialNearestRefs<'b, Self, <Self as ISpatialIterNearestId<Vector<Idx, N>, Cell<Idx, N>, Idx, N>>::IterNearestId<'b, Q, W>, Vector<Idx, N>, T, Cell<Idx, N>, Idx, N>
            where
                Self: 'b,
                T: 'b,
                Cell<Idx, N>: 'b + Distance<Q, Output = Idx>,
                Q: 'b,
                W: BorrowMut<SpatialNearestSearch<Vector<Idx, N>, Idx, N>>;

            fn iter_nearest_in<'b, Q, W>(&'b self, buffer: W, search: SpatialNearest<Vector<Idx, N>, Q, Idx, N>) -> Self::IterNearest<'b, Q, W>
            where
                T: 'b,
                Cell<Idx, N>: 'b + Distance<Q, Output = Idx>,
                Q: 'b,
                W: BorrowMut<SpatialNearestSearch<Vector<Idx, N>, Idx, N>>,
            {
                SpatialNearestRefs::new(self, self.iter_nearest_id_in(buffer, search))
            }
        }
    };
}
impl_read!(GridView);
impl_read!(GridViewMut);

/// Only the cells inside the view, by their position in the grid ([`GetMut`], [`GetManyMut`]).
impl<'a, G, T, Idx, const N: usize> ISpatialGetValueMut<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    fn to_entry_mut<'b>(entry: Self::RefMut<'b>) -> SpatialEntryMut<'b, Vector<Idx, N>, T, Cell<Idx, N>, Idx, N>
    where
        Self: 'b,
    {
        entry
    }
}

impl<'a, G, T, Idx, const N: usize> ISpatialIterNearestMut<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    type IterNearestMut<'b, Q, W>
        = SpatialNearestIter<Vector<Idx, N>, Cell<Idx, N>, Idx, N, Q, GridNearestCellsMut<'b, T, Idx, N>, W>
    where
        Self: 'b,
        T: 'b,
        Cell<Idx, N>: 'b + Distance<Q, Output = Idx>,
        Q: 'b,
        W: BorrowMut<SpatialNearestSearch<Vector<Idx, N>, Idx, N>>;

    fn iter_nearest_mut_in<'b, Q, W>(&'b mut self, buffer: W, search: SpatialNearest<Vector<Idx, N>, Q, Idx, N>) -> Self::IterNearestMut<'b, Q, W>
    where
        T: 'b,
        Cell<Idx, N>: 'b + Distance<Q, Output = Idx>,
        Q: 'b,
        W: BorrowMut<SpatialNearestSearch<Vector<Idx, N>, Idx, N>>,
    {
        let (grid, view) = self.parts_mut();
        // The rectangle of the view is always inside the grid.
        let values = unsafe { GridViewIterMut::from_rect_unchecked(grid, view) }.collect();
        SpatialNearestIter::new_in(buffer, GridNearestCellsMut { cells: GridNearestCells { view }, values }, search)
    }
}

/// The cells of the view, keyed by their position in the grid (not relative to the view).
impl<'b, 'a, G, T, Idx, const N: usize> IntoIterator for &'b GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    type Item = SpatialEntryRef<'b, Vector<Idx, N>, T, Cell<Idx, N>, Idx, N>;
    type IntoIter = std::iter::Map<GridViewIter<'b, G, T, Idx, N>, fn((Vector<Idx, N>, &'b T)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        let (grid, view) = self.parts();
        // The rectangle of the view is always inside the grid.
        unsafe { GridViewIter::from_rect_unchecked(grid, view) }.map(cell_entry_ref as fn((Vector<Idx, N>, &'b T)) -> Self::Item)
    }
}
/// The cells of the view, keyed by their position in the grid (not relative to the view).
impl<'b, 'a, G, T, Idx, const N: usize> IntoIterator for &'b GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    type Item = SpatialEntryRef<'b, Vector<Idx, N>, T, Cell<Idx, N>, Idx, N>;
    type IntoIter = std::iter::Map<GridViewIter<'b, G, T, Idx, N>, fn((Vector<Idx, N>, &'b T)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        let (grid, view) = self.parts();
        // The rectangle of the view is always inside the grid.
        unsafe { GridViewIter::from_rect_unchecked(grid, view) }.map(cell_entry_ref as fn((Vector<Idx, N>, &'b T)) -> Self::Item)
    }
}
/// The cells of the view, keyed by their position in the grid (not relative to the view): their value can change.
impl<'b, 'a, G, T, Idx, const N: usize> IntoIterator for &'b mut GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    type Item = SpatialEntryMut<'b, Vector<Idx, N>, T, Cell<Idx, N>, Idx, N>;
    type IntoIter = std::iter::Map<GridViewIterMut<'b, G, T, Idx, N>, fn((Vector<Idx, N>, &'b mut T)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        let (grid, view) = self.parts_mut();
        // The rectangle of the view is always inside the grid.
        unsafe { GridViewIterMut::from_rect_unchecked(grid, view) }.map(cell_entry_mut as fn((Vector<Idx, N>, &'b mut T)) -> Self::Item)
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> ISpatialGetView<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    type View<'a>
        = GridView<'a, Self, T, Idx, N>
    where
        Self: 'a,
        T: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        GridView::new(self)
    }
}
impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> ISpatialGetViewMut<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    type ViewMut<'a>
        = GridViewMut<'a, Self, T, Idx, N>
    where
        Self: 'a,
        T: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
        GridViewMut::new(self)
    }
}

impl<'s, G, T, Idx, const N: usize> ISpatialGetView<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for GridView<'s, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    type View<'a>
        = GridView<'a, G, T, Idx, N>
    where
        Self: 'a,
        T: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        *self
    }
}

impl<'s, G, T, Idx, const N: usize> ISpatialGetView<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for GridViewMut<'s, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    type View<'a>
        = GridView<'a, G, T, Idx, N>
    where
        Self: 'a,
        T: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        self.as_view()
    }
}
impl<'s, G, T, Idx, const N: usize> ISpatialGetViewMut<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for GridViewMut<'s, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    type ViewMut<'a>
        = GridViewMut<'a, G, T, Idx, N>
    where
        Self: 'a,
        T: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
        self.reborrow()
    }
}
