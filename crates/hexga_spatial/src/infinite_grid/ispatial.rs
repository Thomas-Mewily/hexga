//! The spatial interface ([`ispatial`]) of the infinite grids: a view and a mutable view.
//! A grid cell can't move, so an infinite grid has no moving view.
use super::*;
use crate::ispatial::{cell_box, cell_distance, cells_touching, cell_entry_mut, cell_entry_ref, query_rect, whole_space};
use std::collections::HashMap;

/// The hitbox of a grid cell: [`RectOf::SIZED_ONE`].
type Cell<Idx, const N: usize> = RectOf<Idx, N>;

/// A read only view of a part of an [`InfiniteGridOf`], in the coordinates of the grid.
///
/// The whole grid before a crop: its rectangle is then the whole space.
pub struct InfiniteGridView<'a, T, Idx, const N: usize, S = InfiniteStorageChunk, Edit = ()>
where
    Idx: Integer,
    S: InfiniteStorage,
{
    grid: &'a InfiniteGridOf<T, Idx, N, S, Edit>,
    /// `None` for the whole grid.
    rect: Option<RectOf<Idx, N>>,
}

/// A mutable view of a part of an [`InfiniteGridOf`], in the coordinates of the grid: the values can change.
///
/// The whole grid before a crop: its rectangle is then the whole space.
pub struct InfiniteGridViewMut<'a, T, Idx, const N: usize, S = InfiniteStorageChunk, Edit = ()>
where
    Idx: Integer,
    S: InfiniteStorage,
{
    grid: &'a mut InfiniteGridOf<T, Idx, N, S, Edit>,
    /// `None` for the whole grid.
    rect: Option<RectOf<Idx, N>>,
}

/// The rectangle of a view: the whole space for the whole grid.
fn view_rect<Idx, const N: usize>(rect: Option<RectOf<Idx, N>>) -> RectOf<Idx, N>
where
    Idx: Integer,
{
    rect.unwrap_or_else(whole_space)
}

impl<'a, T, Idx, const N: usize, S, Edit> Clone for InfiniteGridView<'a, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    fn clone(&self) -> Self {
        *self
    }
}
impl<'a, T, Idx, const N: usize, S, Edit> Copy for InfiniteGridView<'a, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
}

macro_rules! impl_view {
    ($view:ident) => {
        impl<'a, T, Idx, const N: usize, S, Edit> GetPosition<Idx, N> for $view<'a, T, Idx, N, S, Edit>
        where
            Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
            Idx: Integer,
            S: InfiniteStorage,
        {
            fn pos(&self) -> Vector<Idx, N> {
                view_rect(self.rect).pos
            }
        }
        impl<'a, T, Idx, const N: usize, S, Edit> GetSize<Idx, N> for $view<'a, T, Idx, N, S, Edit>
        where
            Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
            Idx: Integer,
            S: InfiniteStorage,
        {
            fn size(&self) -> Vector<Idx, N> {
                view_rect(self.rect).size
            }
        }
        /// Moves the view: never refused.
        impl<'a, T, Idx, const N: usize, S, Edit> SetPosition<Idx, N> for $view<'a, T, Idx, N, S, Edit>
        where
            Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
            Idx: Integer,
            S: InfiniteStorage,
        {
            fn set_pos(&mut self, pos: Vector<Idx, N>) -> bool {
                self.set_rect(RectOf::new(pos, self.size()))
            }
        }
        /// Resizes the view from its start: never refused.
        impl<'a, T, Idx, const N: usize, S, Edit> SetSize<Idx, N> for $view<'a, T, Idx, N, S, Edit>
        where
            Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
            Idx: Integer,
            S: InfiniteStorage,
        {
            fn set_size(&mut self, size: Vector<Idx, N>) -> bool {
                self.set_rect(RectOf::new(self.pos(), size))
            }
        }
        /// Never refused: the grid has no bounds.
        impl<'a, T, Idx, const N: usize, S, Edit> SetRectangle<Idx, N> for $view<'a, T, Idx, N, S, Edit>
        where
            Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
            Idx: Integer,
            S: InfiniteStorage,
        {
            fn set_rect(&mut self, rect: RectOf<Idx, N>) -> bool {
                self.rect = Some(rect);
                true
            }
            unsafe fn set_rect_unchecked(&mut self, rect: RectOf<Idx, N>) {
                self.rect = Some(rect);
            }
            /// The first crop keeps the whole sub rectangle: the whole space can't hold the whole range of a signed integer.
            unsafe fn set_rect_cropped(&mut self, _current: RectOf<Idx, N>, subrect: RectOf<Idx, N>) {
                self.rect = Some(match self.rect {
                    None => subrect,
                    Some(rect) => rect.intersect_or_empty(subrect),
                });
            }
        }
    };
}
impl_view!(InfiniteGridView);
impl_view!(InfiniteGridViewMut);

impl<'a, T, Idx, const N: usize, S, Edit> InfiniteGridView<'a, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    /// Is the position inside the view.
    fn sees(&self, pos: Vector<Idx, N>) -> bool {
        self.rect.is_none_or(|rect| pos.is_inside_rect(rect))
    }
}
impl<'a, T, Idx, const N: usize, S, Edit> InfiniteGridViewMut<'a, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    /// Is the position inside the view.
    fn sees(&self, pos: Vector<Idx, N>) -> bool {
        self.rect.is_none_or(|rect| pos.is_inside_rect(rect))
    }
    fn as_view(&self) -> InfiniteGridView<'_, T, Idx, N, S, Edit> {
        InfiniteGridView { grid: self.grid, rect: self.rect }
    }
    fn reborrow(&mut self) -> InfiniteGridViewMut<'_, T, Idx, N, S, Edit> {
        InfiniteGridViewMut { grid: self.grid, rect: self.rect }
    }
}

/// The values inside the view (its end excluded), in any order. Their hitbox is [`RectOf::SIZED_ONE`], their bounding box their cell.
impl<'a, T, Idx, const N: usize, S, Edit> IntoIterator for InfiniteGridView<'a, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    type Item = SpatialEntryRef<'a, Vector<Idx, N>, T, Cell<Idx, N>, Idx, N>;
    type IntoIter = Box<dyn Iterator<Item = Self::Item> + 'a>;

    fn into_iter(self) -> Self::IntoIter {
        let grid = self.grid;
        match query_rect(self.rect) {
            None => Box::new(grid.store.iter().map(cell_entry_ref)),
            Some(rect) => Box::new(grid.store.query(rect).map(cell_entry_ref)),
        }
    }
}
/// The values inside the view (its end excluded), in any order. Their hitbox is [`RectOf::SIZED_ONE`], their bounding box their cell.
impl<'a, T, Idx, const N: usize, S, Edit> IntoIterator for InfiniteGridViewMut<'a, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    type Item = SpatialEntryMut<'a, Vector<Idx, N>, T, Cell<Idx, N>, Idx, N>;
    type IntoIter = Box<dyn Iterator<Item = Self::Item> + 'a>;

    fn into_iter(self) -> Self::IntoIter {
        let grid = self.grid;
        match query_rect(self.rect) {
            None => Box::new(grid.store.iter_mut().map(cell_entry_mut)),
            Some(rect) => Box::new(grid.store.query_mut(rect).map(cell_entry_mut)),
        }
    }
}
/// The values inside the view (its end excluded), in any order. Their hitbox is [`RectOf::SIZED_ONE`], their bounding box their cell.
impl<'b, 'a, T, Idx, const N: usize, S, Edit> IntoIterator for &'b InfiniteGridView<'a, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    type Item = SpatialEntryRef<'b, Vector<Idx, N>, T, Cell<Idx, N>, Idx, N>;
    type IntoIter = Box<dyn Iterator<Item = Self::Item> + 'b>;

    fn into_iter(self) -> Self::IntoIter {
        (*self).into_iter()
    }
}
/// The values inside the view (its end excluded), in any order. Their hitbox is [`RectOf::SIZED_ONE`], their bounding box their cell.
impl<'b, 'a, T, Idx, const N: usize, S, Edit> IntoIterator for &'b InfiniteGridViewMut<'a, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    type Item = SpatialEntryRef<'b, Vector<Idx, N>, T, Cell<Idx, N>, Idx, N>;
    type IntoIter = Box<dyn Iterator<Item = Self::Item> + 'b>;

    fn into_iter(self) -> Self::IntoIter {
        self.as_view().into_iter()
    }
}
/// The values inside the view (its end excluded), in any order: they can change. Their hitbox is [`RectOf::SIZED_ONE`], their bounding box their cell.
impl<'b, 'a, T, Idx, const N: usize, S, Edit> IntoIterator for &'b mut InfiniteGridViewMut<'a, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    type Item = SpatialEntryMut<'b, Vector<Idx, N>, T, Cell<Idx, N>, Idx, N>;
    type IntoIter = Box<dyn Iterator<Item = Self::Item> + 'b>;

    fn into_iter(self) -> Self::IntoIter {
        self.reborrow().into_iter()
    }
}

/// The values of an infinite grid view, searched by a nearest search: their keys are their positions.
pub struct InfiniteGridNearestCells<'b, T, Idx, const N: usize, S = InfiniteStorageChunk, Edit = ()>
where
    Idx: Integer,
    S: InfiniteStorage,
{
    view: InfiniteGridView<'b, T, Idx, N, S, Edit>,
}

/// The rectangle to query in a view (`None` for the whole grid): the cells touching the area, inside the view.
fn nearest_query_rect<Idx, const N: usize>(rect: Option<RectOf<Idx, N>>, area: Option<RectOf<Idx, N>>) -> Option<RectOf<Idx, N>>
where
    Idx: Integer,
{
    match area {
        Some(area) => Some(cells_touching(view_rect(rect), area)),
        None => query_rect(rect),
    }
}

impl<'b, T, Idx, const N: usize, S, Edit> SpatialNearestSource<Vector<Idx, N>, Cell<Idx, N>, Idx, N> for InfiniteGridNearestCells<'b, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    /// At most: every value of the grid.
    fn nearest_len(&self) -> usize {
        self.view.grid.len()
    }
    fn nearest_view(&self) -> Option<RectOf<Idx, N>> {
        self.view.rect
    }
    fn nearest_query(&self, area: Option<RectOf<Idx, N>>) -> impl Iterator<Item = Vector<Idx, N>> {
        let store = &self.view.grid.store;
        match nearest_query_rect(self.view.rect, area) {
            None => EitherIter::Left(store.iter().map(|(pos, _)| pos)),
            Some(rect) => EitherIter::Right(store.query(rect).map(|(pos, _)| pos)),
        }
    }
    fn nearest_distance<Q>(&self, pos: Vector<Idx, N>, target: &Q) -> Option<(Idx, RectOf<Idx, N>)>
    where
        Cell<Idx, N>: Distance<Q, Output = Idx>,
    {
        self.view.sees(pos).then(|| cell_distance(pos, target))
    }
}

/// The values of a mutable infinite grid view, searched by a nearest search: the values not given yet.
pub struct InfiniteGridNearestCellsMut<'b, T, Idx, const N: usize> {
    rect: Option<RectOf<Idx, N>>,
    len: usize,
    values: HashMap<Vector<Idx, N>, &'b mut T>,
}

impl<'b, T, Idx, const N: usize> SpatialNearestSource<Vector<Idx, N>, Cell<Idx, N>, Idx, N> for InfiniteGridNearestCellsMut<'b, T, Idx, N>
where
    Idx: Integer,
{
    fn nearest_len(&self) -> usize {
        self.len
    }
    fn nearest_view(&self) -> Option<RectOf<Idx, N>> {
        self.rect
    }
    fn nearest_query(&self, area: Option<RectOf<Idx, N>>) -> impl Iterator<Item = Vector<Idx, N>> {
        let rect = nearest_query_rect(self.rect, area);
        self.values.keys().copied().filter(move |pos| rect.is_none_or(|rect| pos.is_inside_rect(rect)))
    }
    fn nearest_distance<Q>(&self, pos: Vector<Idx, N>, target: &Q) -> Option<(Idx, RectOf<Idx, N>)>
    where
        Cell<Idx, N>: Distance<Q, Output = Idx>,
    {
        self.values.contains_key(&pos).then(|| cell_distance(pos, target))
    }
}
impl<'b, T, Idx, const N: usize> SpatialNearestTake<Vector<Idx, N>> for InfiniteGridNearestCellsMut<'b, T, Idx, N>
where
    Idx: Integer,
{
    type Item = SpatialEntryMut<'b, Vector<Idx, N>, T, Cell<Idx, N>, Idx, N>;

    fn nearest_take(&mut self, pos: Vector<Idx, N>) -> Option<Self::Item> {
        self.values.remove(&pos).map(|value| cell_entry_mut((pos, value)))
    }
}

/// The values of the view, by key, the nearest to a target first.
macro_rules! impl_read {
    ($view:ident, $as_view:expr) => {
        /// By position, only the values inside the view: the reference is the entry of the value
        /// ([`SpatialEntryRef`]), which derefs to it.
        impl<'a, P, T, Idx, const N: usize, S, Edit> CollectionIndex<P> for $view<'a, T, Idx, N, S, Edit>
        where
            Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
            P: Into<Vector<Idx, N>>,
            Idx: Integer,
            S: InfiniteStorage,
        {
            type Output = T;
            type Ref<'b>
                = SpatialEntryRef<'b, Vector<Idx, N>, T, Cell<Idx, N>, Idx, N>
            where
                Self: 'b,
                Self::Output: 'b;
        }
        impl<'a, P, T, Idx, const N: usize, S, Edit> Get<P> for $view<'a, T, Idx, N, S, Edit>
        where
            Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
            P: Into<Vector<Idx, N>>,
            Idx: Integer,
            S: InfiniteStorage,
        {
            fn get<'b>(&'b self, pos: P) -> Option<Self::Ref<'b>>
            where
                Self::Output: 'b,
            {
                let pos = pos.into();
                if !self.sees(pos) {
                    return None;
                }
                self.grid.get(pos).map(|value| cell_entry_ref((pos, value)))
            }
        }
        impl<'a, P, T, Idx, const N: usize, S, Edit> TryGet<P> for $view<'a, T, Idx, N, S, Edit>
        where
            Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
            P: Into<Vector<Idx, N>>,
            Idx: Integer,
            S: InfiniteStorage,
        {
            type Error = MissingKey<Vector<Idx, N>>;

            fn try_get<'b>(&'b self, pos: P) -> Result<Self::Ref<'b>, Self::Error>
            where
                Self::Output: 'b,
            {
                let pos = pos.into();
                self.get(pos).ok_or_else(|| MissingKey::new(pos))
            }
        }
        /// Only the values inside the view ([`Get`]).
        impl<'a, T, Idx, const N: usize, S, Edit> ISpatialGetValue<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for $view<'a, T, Idx, N, S, Edit>
        where
            Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
            Idx: Integer,
            S: InfiniteStorage,
        {
            fn to_entry<'b>(entry: Self::Ref<'b>) -> SpatialEntryRef<'b, Vector<Idx, N>, T, Cell<Idx, N>, Idx, N>
            where
                Self: 'b,
            {
                entry
            }
        }
        /// The cell (a rectangle of size one at its position), for any value of the grid.
        impl<'a, T, Idx, const N: usize, S, Edit> ISpatialGetHitbox<Vector<Idx, N>, Cell<Idx, N>> for $view<'a, T, Idx, N, S, Edit>
        where
            Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
            Idx: Integer,
            S: InfiniteStorage,
        {
            fn get_hitbox(&self, pos: Vector<Idx, N>) -> Option<Cell<Idx, N>> {
                self.grid.get(pos).map(|_| cell_box(pos))
            }
        }
        impl<'a, T, Idx, const N: usize, S, Edit> ISpatialIterNearestId<Vector<Idx, N>, Cell<Idx, N>, Idx, N> for $view<'a, T, Idx, N, S, Edit>
        where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
            Idx: Integer,
            S: InfiniteStorage,
        {
            type IterNearestId<'b, Q, W>
                = SpatialNearestIds<Vector<Idx, N>, Cell<Idx, N>, Idx, N, Q, InfiniteGridNearestCells<'b, T, Idx, N, S, Edit>, W>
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
                let as_view: fn(&'b Self) -> InfiniteGridView<'b, T, Idx, N, S, Edit> = $as_view;
                SpatialNearestIds::new_in(buffer, InfiniteGridNearestCells { view: as_view(self) }, search)
            }
        }
        /// By [`Get`]: the entries of the keys of [`ISpatialIterNearestId`].
        impl<'a, T, Idx, const N: usize, S, Edit> ISpatialIterNearest<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for $view<'a, T, Idx, N, S, Edit>
        where
            Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
            Idx: Integer,
            S: InfiniteStorage,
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
impl_read!(InfiniteGridView, |view| *view);
impl_read!(InfiniteGridViewMut, |view| view.as_view());

/// By position, only the values inside the view: the reference is the entry of the value ([`SpatialEntryMut`]),
/// which derefs to it.
impl<'a, P, T, Idx, const N: usize, S, Edit> CollectionIndexMut<P> for InfiniteGridViewMut<'a, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    P: Into<Vector<Idx, N>>,
    Idx: Integer,
    S: InfiniteStorage,
{
    type OutputMut = T;
    type RefMut<'b>
        = SpatialEntryMut<'b, Vector<Idx, N>, T, Cell<Idx, N>, Idx, N>
    where
        Self: 'b,
        Self::OutputMut: 'b;
}
impl<'a, P, T, Idx, const N: usize, S, Edit> GetMut<P> for InfiniteGridViewMut<'a, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    P: Into<Vector<Idx, N>>,
    Idx: Integer,
    S: InfiniteStorage,
{
    fn get_mut<'b>(&'b mut self, pos: P) -> Option<Self::RefMut<'b>>
    where
        Self::OutputMut: 'b,
    {
        let pos = pos.into();
        if !self.sees(pos) {
            return None;
        }
        self.grid.get_mut(pos).map(|value| cell_entry_mut((pos, value)))
    }
}
impl<'a, P, T, Idx, const N: usize, S, Edit> TryGetMut<P> for InfiniteGridViewMut<'a, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    P: Into<Vector<Idx, N>>,
    Idx: Integer,
    S: InfiniteStorage,
{
    fn try_get_mut<'b>(&'b mut self, pos: P) -> Result<Self::RefMut<'b>, Self::Error>
    where
        Self::OutputMut: 'b,
    {
        let pos = pos.into();
        self.get_mut(pos).ok_or_else(|| MissingKey::new(pos))
    }
}
/// [`ManyMutError::IndexOutOfBounds`] for an empty position, or a position outside of the view.
impl<'a, P, T, Idx, const N: usize, S, Edit> GetManyMut<P> for InfiniteGridViewMut<'a, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    P: Into<Vector<Idx, N>>,
    Idx: Integer,
    S: InfiniteStorage,
{
    fn try_get_many_mut<'b, const M: usize>(&'b mut self, positions: [P; M]) -> Result<[Self::RefMut<'b>; M], ManyMutError>
    where
        Self::OutputMut: 'b,
    {
        let positions = positions.map(Into::into);
        if !positions.iter().all(|pos| self.sees(*pos)) {
            return Err(ManyMutError::IndexOutOfBounds);
        }
        let values = self.grid.try_get_many_mut(positions)?;
        let mut positions = positions.into_iter();
        Ok(values.map(|value| cell_entry_mut((positions.next().expect("as many positions as values"), value))))
    }
}
/// Only the values inside the view ([`GetMut`], [`GetManyMut`]).
impl<'a, T, Idx, const N: usize, S, Edit> ISpatialGetValueMut<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for InfiniteGridViewMut<'a, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    fn to_entry_mut<'b>(entry: Self::RefMut<'b>) -> SpatialEntryMut<'b, Vector<Idx, N>, T, Cell<Idx, N>, Idx, N>
    where
        Self: 'b,
    {
        entry
    }
}

impl<'a, T, Idx, const N: usize, S, Edit> ISpatialIterNearestMut<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for InfiniteGridViewMut<'a, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    type IterNearestMut<'b, Q, W>
        = SpatialNearestIter<Vector<Idx, N>, Cell<Idx, N>, Idx, N, Q, InfiniteGridNearestCellsMut<'b, T, Idx, N>, W>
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
        let rect = self.rect;
        let values: HashMap<_, _> = match query_rect(rect) {
            None => self.grid.store.iter_mut().collect(),
            Some(query) => self.grid.store.query_mut(query).collect(),
        };
        SpatialNearestIter::new_in(buffer, InfiniteGridNearestCellsMut { rect, len: values.len(), values }, search)
    }
}

impl<T, Idx, const N: usize, S, Edit> ISpatialGetView<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    type View<'a>
        = InfiniteGridView<'a, T, Idx, N, S, Edit>
    where
        Self: 'a,
        T: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        InfiniteGridView { grid: self, rect: None }
    }
}
impl<T, Idx, const N: usize, S, Edit> ISpatialGetViewMut<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    type ViewMut<'a>
        = InfiniteGridViewMut<'a, T, Idx, N, S, Edit>
    where
        Self: 'a,
        T: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
        // What is changed through a mutable view can't be located.
        self.edit.changed_all();
        InfiniteGridViewMut { grid: self, rect: None }
    }
}

impl<'s, T, Idx, const N: usize, S, Edit> ISpatialGetView<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for InfiniteGridView<'s, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    type View<'a>
        = InfiniteGridView<'a, T, Idx, N, S, Edit>
    where
        Self: 'a,
        T: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        *self
    }
}
impl<'s, T, Idx, const N: usize, S, Edit> ISpatialGetView<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for InfiniteGridViewMut<'s, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    type View<'a>
        = InfiniteGridView<'a, T, Idx, N, S, Edit>
    where
        Self: 'a,
        T: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        self.as_view()
    }
}
impl<'s, T, Idx, const N: usize, S, Edit> ISpatialGetViewMut<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for InfiniteGridViewMut<'s, T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    type ViewMut<'a>
        = InfiniteGridViewMut<'a, T, Idx, N, S, Edit>
    where
        Self: 'a,
        T: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
        self.reborrow()
    }
}

/// The values seen by the view in a grid of its rectangle, [`Default`] for an empty position:
/// `grid.view().cropped(area).to_grid()`.
///
/// An uncropped view covers the whole space: the grid is then the [bounding box](InfiniteGridOf::bounding_box)
/// of the values (empty without any value).
macro_rules! impl_to_grid {
    ($view:ident) => {
        impl<'a, T, Idx, const N: usize, S, Edit> ToGrid<T, Idx, N> for $view<'a, T, Idx, N, S, Edit>
        where
            Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
            Idx: Integer,
            S: InfiniteStorage,
            T: Clone + Default,
        {
            type Output = GridOf<T, Idx, N>;
            fn to_grid(self) -> Self::Output {
                let rect = self.rect.or_else(|| self.grid.bounding_box()).unwrap_or(RectOf::new(Vector::ZERO, Vector::ZERO));
                GridOf::from_fn(rect.size, |p| self.grid.get(rect.pos + p).cloned().unwrap_or_default())
            }
        }
    };
}
impl_to_grid!(InfiniteGridView);
impl_to_grid!(InfiniteGridViewMut);
