//! The spatial interface ([`ispatial`]) of the grids: a view and a mutable view.
//! A grid cell can't move, so a grid has no moving view.
use super::*;
use crate::ispatial::{ISpatialGetView, ISpatialGetViewMut};

/// The hitbox of a grid cell: the cell, a [`Rectangle`] of size one.
type Cell<Idx, const N: usize> = Rectangle<Idx, N>;

impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone> ISpatialGetView<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for GridOf<T, Idx, N, B, F, S, A>
where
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
impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone> ISpatialGetViewMut<Vector<Idx, N>, T, Cell<Idx, N>, Idx, N> for GridOf<T, Idx, N, B, F, S, A>
where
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
