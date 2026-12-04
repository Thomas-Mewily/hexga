//! The spatial interface ([`ispatial`]) of the infinite grids: a view and a mutable view.
//! A grid cell can't move, so an infinite grid has no moving view.
use super::*;
use crate::ispatial::{cell_entry_mut, cell_entry_ref, query_rect, whole_space, ISpatialGetView, ISpatialGetViewMut, SpatialEntryMut, SpatialEntryRef};

/// The hitbox of a grid cell: the cell, a [`Rectangle`] of size one.
type Cell<Idx, const N: usize> = Rectangle<Idx, N>;

/// A read only view of a part of an [`InfiniteGridOf`], in the coordinates of the grid.
///
/// The whole grid before a crop: its rectangle is then the whole space.
pub struct InfiniteGridView<'a, T, Idx, const N: usize, S = InfiniteStorageChunk>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    grid: &'a InfiniteGridOf<T, Idx, N, S>,
    /// `None` for the whole grid.
    rect: Option<Rectangle<Idx, N>>,
}

/// A mutable view of a part of an [`InfiniteGridOf`], in the coordinates of the grid: the values can change.
///
/// The whole grid before a crop: its rectangle is then the whole space.
pub struct InfiniteGridViewMut<'a, T, Idx, const N: usize, S = InfiniteStorageChunk>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    grid: &'a mut InfiniteGridOf<T, Idx, N, S>,
    /// `None` for the whole grid.
    rect: Option<Rectangle<Idx, N>>,
}

/// The rectangle of a view: the whole space for the whole grid.
fn view_rect<Idx, const N: usize>(rect: Option<Rectangle<Idx, N>>) -> Rectangle<Idx, N>
where
    Idx: InfiniteGridIdx,
{
    rect.unwrap_or_else(whole_space)
}

impl<'a, T, Idx, const N: usize, S> Clone for InfiniteGridView<'a, T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    fn clone(&self) -> Self {
        *self
    }
}
impl<'a, T, Idx, const N: usize, S> Copy for InfiniteGridView<'a, T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
}

macro_rules! impl_view {
    ($view:ident) => {
        impl<'a, T, Idx, const N: usize, S> GetPosition<Idx, N> for $view<'a, T, Idx, N, S>
        where
            Idx: InfiniteGridIdx,
            S: InfiniteStorage,
        {
            fn pos(&self) -> Vector<Idx, N> {
                view_rect(self.rect).pos
            }
        }
        impl<'a, T, Idx, const N: usize, S> GetSize<Idx, N> for $view<'a, T, Idx, N, S>
        where
            Idx: InfiniteGridIdx,
            S: InfiniteStorage,
        {
            fn size(&self) -> Vector<Idx, N> {
                view_rect(self.rect).size
            }
        }
        /// Moves the view: never refused.
        impl<'a, T, Idx, const N: usize, S> SetPosition<Idx, N> for $view<'a, T, Idx, N, S>
        where
            Idx: InfiniteGridIdx,
            S: InfiniteStorage,
        {
            fn set_pos(&mut self, pos: Vector<Idx, N>) -> bool {
                self.set_rect(Rectangle::new(pos, self.size()))
            }
        }
        /// Resizes the view from its start: never refused.
        impl<'a, T, Idx, const N: usize, S> SetSize<Idx, N> for $view<'a, T, Idx, N, S>
        where
            Idx: InfiniteGridIdx,
            S: InfiniteStorage,
        {
            fn set_size(&mut self, size: Vector<Idx, N>) -> bool {
                self.set_rect(Rectangle::new(self.pos(), size))
            }
        }
        /// Never refused: the grid has no bounds.
        impl<'a, T, Idx, const N: usize, S> SetRectangle<Idx, N> for $view<'a, T, Idx, N, S>
        where
            Idx: InfiniteGridIdx,
            S: InfiniteStorage,
        {
            fn set_rect(&mut self, rect: Rectangle<Idx, N>) -> bool {
                self.rect = Some(rect);
                true
            }
            unsafe fn set_rect_unchecked(&mut self, rect: Rectangle<Idx, N>) {
                self.rect = Some(rect);
            }
            /// The first crop keeps the whole sub rectangle: the whole space can't hold the whole range of a signed integer.
            unsafe fn set_rect_cropped(&mut self, _current: Rectangle<Idx, N>, subrect: Rectangle<Idx, N>) {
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

/// The values inside the view (its end excluded), in any order. Their hitbox is their cell.
impl<'a, T, Idx, const N: usize, S> IntoIterator for InfiniteGridView<'a, T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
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
/// The values inside the view (its end excluded), in any order. Their hitbox is their cell.
impl<'a, T, Idx, const N: usize, S> IntoIterator for InfiniteGridViewMut<'a, T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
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

impl<T, Idx, const N: usize, S> ISpatialGetView<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for InfiniteGridOf<T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    type View<'a>
        = InfiniteGridView<'a, T, Idx, N, S>
    where
        Self: 'a,
        T: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        InfiniteGridView { grid: self, rect: None }
    }
}
impl<T, Idx, const N: usize, S> ISpatialGetViewMut<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for InfiniteGridOf<T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    type ViewMut<'a>
        = InfiniteGridViewMut<'a, T, Idx, N, S>
    where
        Self: 'a,
        T: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
        InfiniteGridViewMut { grid: self, rect: None }
    }
}

impl<'s, T, Idx, const N: usize, S> ISpatialGetView<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for InfiniteGridView<'s, T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    type View<'a>
        = InfiniteGridView<'a, T, Idx, N, S>
    where
        Self: 'a,
        T: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        *self
    }
}
impl<'s, T, Idx, const N: usize, S> ISpatialGetView<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for InfiniteGridViewMut<'s, T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    type View<'a>
        = InfiniteGridView<'a, T, Idx, N, S>
    where
        Self: 'a,
        T: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        InfiniteGridView { grid: self.grid, rect: self.rect }
    }
}
impl<'s, T, Idx, const N: usize, S> ISpatialGetViewMut<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for InfiniteGridViewMut<'s, T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    type ViewMut<'a>
        = InfiniteGridViewMut<'a, T, Idx, N, S>
    where
        Self: 'a,
        T: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
        InfiniteGridViewMut { grid: self.grid, rect: self.rect }
    }
}
