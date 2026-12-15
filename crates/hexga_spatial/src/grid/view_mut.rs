use super::*;

/// A mutable view to a N-dimensional grid.
///
/// Can only shrink / be cropped.
pub struct GridViewMut<'a, G, T, Idx, const N: usize>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    grid: &'a mut G,
    rect: RectOf<Idx, N>,
    phantom: std::marker::PhantomData<T>,
}

impl<'a, G, T, Idx, const N: usize> GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    /// The grid, and the rectangle of the view in it.
    pub(crate) fn parts(&self) -> (&G, RectOf<Idx, N>) {
        (&*self.grid, self.rect)
    }
    /// The grid, and the rectangle of the view in it.
    pub(crate) fn parts_mut(&mut self) -> (&mut G, RectOf<Idx, N>) {
        (&mut *self.grid, self.rect)
    }

    /// A read only view of the same part of the grid.
    pub(crate) fn as_view(&self) -> GridView<'_, G, T, Idx, N> {
        // The rectangle of the view is always inside the grid.
        unsafe { GridView::from_rect_unchecked(&*self.grid, self.rect) }
    }

    /// A shorter mutable view of the same part of the grid.
    pub(crate) fn reborrow(&mut self) -> GridViewMut<'_, G, T, Idx, N> {
        // The rectangle of the view is always inside the grid.
        unsafe { GridViewMut::from_rect_unchecked(&mut *self.grid, self.rect) }
    }

    /// The part of the view inside `rect` (relative to the view), `None` if `rect` isn't inside the view.
    pub fn subview(&self, rect: RectOf<Idx, N>) -> Option<GridView<'_, G, T, Idx, N>> {
        self.as_view().subview(rect)
    }
    /// The part of the view inside `rect` (relative to the view), intersected with the view.
    pub fn subview_intersect(&self, rect: RectOf<Idx, N>) -> GridView<'_, G, T, Idx, N> {
        self.as_view().subview_intersect(rect)
    }

    /// The cells of the view, with their position in the grid.
    pub fn cells(&self) -> GridViewIter<'_, G, T, Idx, N> {
        self.as_view().cells()
    }
    pub fn for_each_cells<F>(&self, f: F)
    where
        F: FnMut((Vector<Idx, N>, &T)),
    {
        self.cells().for_each(f);
    }

    /// `self.subview_intersect(subrect).to_grid()`
    pub fn subgrid(&self, subrect: RectOf<Idx, N>) -> G
    where
        T: Clone,
        for<'b> GridView<'b, G, T, Idx, N>: ToGrid<T, Idx, N, Output = G>,
    {
        self.as_view().subgrid(subrect)
    }

    pub fn update_into_or_panic<G2>(&self, other: &mut GridViewMut<'_, G2, T, Idx, N>)
    where
        G2: IGrid<T, Idx, N>,
        T: Clone,
    {
        self.as_view().update_into_or_panic(other)
    }
    /// `Err` if the sizes are different.
    pub fn update_into<G2>(&self, other: &mut GridViewMut<'_, G2, T, Idx, N>) -> Result<(), ()>
    where
        G2: IGrid<T, Idx, N>,
        T: Clone,
    {
        self.as_view().update_into(other)
    }

    /// The cells of the view, with their position in the grid.
    pub fn cells_mut(&mut self) -> GridViewIterMut<'_, G, T, Idx, N> {
        // The rectangle of the view is always inside the grid.
        unsafe { GridViewIterMut::from_rect_unchecked(self.grid, self.rect) }
    }
    pub fn for_each_cells_mut<F>(&mut self, f: F)
    where
        F: FnMut((Vector<Idx, N>, &mut T)),
    {
        self.cells_mut().for_each(f);
    }

    pub fn fill_uniform(&mut self, value: T)
    where
        T: Clone,
    {
        self.for_each_cells_mut(|(_, v)| {
            *v = value.clone();
        });
    }

    pub fn update_from_or_panic<G2>(&mut self, other: &GridView<'_, G2, T, Idx, N>)
    where
        G2: IGrid<T, Idx, N>,
        T: Clone,
    {
        self.update_from(other).unwrap()
    }
    /// Copy the cells of the other view, matched by their place in the views (not by their position in the grids: the
    /// views can be at different places). `Err` if the sizes are different.
    pub fn update_from<G2>(&mut self, other: &GridView<'_, G2, T, Idx, N>) -> Result<(), ()>
    where
        G2: IGrid<T, Idx, N>,
        T: Clone,
    {
        if self.size() != other.size() {
            return Err(());
        }
        // The views are indexed by the positions in their grid.
        let (to, from) = (self.rect.pos, other.parts().1.pos);
        for idx in self.size().iter_index() {
            self[to + idx] = other[from + idx].clone();
        }
        Ok(())
    }

    /// The whole grid, also outside the view.
    #[doc(hidden)]
    pub unsafe fn grid_unchecked(&self) -> &G {
        self.grid
    }
    /// The whole grid, also outside the view.
    #[doc(hidden)]
    pub unsafe fn grid_mut_unchecked(&mut self) -> &mut G {
        self.grid
    }
}

impl<'a, G, T, Idx, const N: usize> PartialEq for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    T: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.rect == other.rect && self.cells().eq(other.cells())
    }
}

impl<'a, G, T, Idx, const N: usize> Eq for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    T: Eq,
{
}

impl<'a, G, T, Idx, const N: usize> Hash for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    T: Hash,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.rect.hash(state);
        for (_, v) in self.cells() {
            v.hash(state);
        }
    }
}

impl<'a, G, T, Idx, const N: usize> PartialOrd for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    T: PartialOrd,
{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if self.rect == other.rect {
            self.cells().partial_cmp(other.cells())
        } else {
            self.rect.partial_cmp(&other.rect)
        }
    }
}

impl<'a, G, T, Idx, const N: usize> Ord for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    T: Ord,
{
    fn cmp(&self, other: &Self) -> Ordering {
        if self.rect == other.rect {
            self.cells().cmp(other.cells())
        } else {
            self.rect.cmp(&other.rect)
        }
    }
}

impl<'a, G, T, Idx, const N: usize> GetPosition<Idx, N> for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    /// The view is relative to itself, so the position is zero
    #[inline(always)]
    fn pos(&self) -> Vector<Idx, N> {
        zero()
    }
}
impl<'a, G, T, Idx, const N: usize> GetSize<Idx, N> for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    #[inline(always)]
    fn size(&self) -> Vector<Idx, N> {
        self.rect.size
    }
}

impl<'a, G, T, Idx, const N: usize> CollectionBijective for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
}
impl<'s, G, T, Idx, const N: usize, Output: ?Sized> Collection<Output> for GridViewMut<'s, G, T, Idx, N>
where
    G: IGrid<T, Idx, N> + Collection<Output>,
    Idx: Integer,
{
    type Ref<'a>
        = <G as Collection<Output>>::Ref<'a>
    where
        Self: 'a,
        Output: 'a;
}
impl<'s, G, T, Idx, const N: usize, Output: ?Sized> CollectionMut<Output> for GridViewMut<'s, G, T, Idx, N>
where
    G: IGrid<T, Idx, N> + CollectionMut<Output>,
    Idx: Integer,
{
    type RefMut<'a>
        = <G as CollectionMut<Output>>::RefMut<'a>
    where
        Self: 'a,
        Output: 'a;
}

/// By the position in the grid (the key of a cell, not relative to the view), only the cells inside the view: the
/// reference is the entry of the cell ([`SpatialEntryRef`]), which derefs to the value.
impl<'a, P, G, T, Idx, const N: usize> CollectionIndex<P> for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    P: Into<Vector<Idx, N>>,
{
    type Output = T;
    type Ref<'b>
        = SpatialEntryRef<'b, Vector<Idx, N>, T, RectOf<Idx, N>, Idx, N>
    where
        Self: 'b,
        Self::Output: 'b;
}
impl<'a, P, G, T, Idx, const N: usize> Get<P> for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    P: Into<Vector<Idx, N>>,
{
    fn get<'b>(&'b self, index: P) -> Option<Self::Ref<'b>>
    where
        Self::Output: 'b,
    {
        let pos = index.into();
        pos.is_inside_rect(self.rect).then(|| crate::ispatial::cell_entry_ref((pos, &self.grid[pos])))
    }
}
impl<'a, P, G, T, Idx, const N: usize> TryGet<P> for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    P: Into<Vector<Idx, N>>,
{
    type Error = MissingKey<Vector<Idx, N>>;

    fn try_get<'b>(&'b self, index: P) -> Result<Self::Ref<'b>, Self::Error>
    where
        Self::Output: 'b,
    {
        let pos = index.into();
        self.get(pos).ok_or_else(|| MissingKey::new(pos))
    }
}

/// By the position in the grid (the key of a cell, not relative to the view). Panics outside of the view.
impl<'a, P, G, T, Idx, const N: usize> Index<P> for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    P: Into<Vector<Idx, N>>,
{
    type Output = T;

    #[track_caller]
    fn index(&self, index: P) -> &Self::Output {
        let pos = index.into();
        assert!(pos.is_inside_rect(self.rect), "{pos:?} is outside of the view {:?}", self.rect);
        &self.grid[pos]
    }
}

impl<'a, P, G, T, Idx, const N: usize> TryGetMut<P> for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    P: Into<Vector<Idx, N>>,
{
    fn try_get_mut<'b>(&'b mut self, index: P) -> Result<Self::RefMut<'b>, Self::Error>
    where
        Self::OutputMut: 'b,
    {
        let pos = index.into();
        self.get_mut(pos).ok_or_else(|| MissingKey::new(pos))
    }
}

/// By the position in the grid, only the cells inside the view: the reference is the entry of the cell
/// ([`SpatialEntryMut`]), which derefs to the value.
impl<'a, P, G, T, Idx, const N: usize> CollectionIndexMut<P> for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    P: Into<Vector<Idx, N>>,
{
    type OutputMut = T;
    type RefMut<'b>
        = SpatialEntryMut<'b, Vector<Idx, N>, T, RectOf<Idx, N>, Idx, N>
    where
        Self: 'b,
        Self::OutputMut: 'b;
}
impl<'a, P, G, T, Idx, const N: usize> GetMut<P> for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    P: Into<Vector<Idx, N>>,
{
    fn get_mut<'b>(&'b mut self, index: P) -> Option<Self::RefMut<'b>>
    where
        Self::OutputMut: 'b,
    {
        let pos = index.into();
        pos.is_inside_rect(self.rect).then(|| crate::ispatial::cell_entry_mut((pos, &mut self.grid[pos])))
    }
}

/// By the position in the grid (the key of a cell, not relative to the view). Panics outside of the view.
impl<'a, P, G, T, Idx, const N: usize> IndexMut<P> for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    P: Into<Vector<Idx, N>>,
{
    #[track_caller]
    fn index_mut(&mut self, index: P) -> &mut Self::Output {
        let pos = index.into();
        assert!(pos.is_inside_rect(self.rect), "{pos:?} is outside of the view {:?}", self.rect);
        &mut self.grid[pos]
    }
}

/// [`ManyMutError::IndexOutOfBounds`] for a position outside of the view.
impl<'a, P, G, T, Idx, const N: usize> GetManyMut<P> for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    P: Into<Vector<Idx, N>>,
{
    fn try_get_many_mut<'b, const N2: usize>(&'b mut self, indices: [P; N2]) -> Result<[Self::RefMut<'b>; N2], ManyMutError>
    where
        Self::OutputMut: 'b,
    {
        let positions: [Vector<Idx, N>; N2] = indices.map(Into::into);
        let rect = self.rect;
        if positions.iter().any(|pos| !pos.is_inside_rect(rect)) {
            return Err(ManyMutError::IndexOutOfBounds);
        }
        if (0..N2).any(|i| positions[..i].contains(&positions[i])) {
            return Err(ManyMutError::OverlappingIndices);
        }
        // Each cell is reached by its own `IndexMut`, not by the slice of every value: a grid that remembers what changes
        // (see `GpuImage`) knows which cells these are.
        let grid: *mut G = &mut *self.grid;
        // Safety: the positions are different, so the references are to different cells.
        Ok(positions.map(|pos| crate::ispatial::cell_entry_mut((pos, unsafe { &mut *grid }.index_mut(pos)))))
    }
}

impl<'a, G, T, Idx, const N: usize> GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    pub fn new(grid: &'a mut G) -> Self {
        unsafe { Self::from_rect_unchecked(grid, grid.rect()) }
    }

    pub fn from_rect(grid: &'a mut G, rect: RectOf<Idx, N>) -> Option<Self> {
        if !grid.rect().is_rect_inside(rect) {
            None
        } else {
            Some(unsafe { Self::from_rect_unchecked(grid, rect) })
        }
    }
    pub unsafe fn from_rect_unchecked(grid: &'a mut G, rect: RectOf<Idx, N>) -> Self {
        Self {
            grid,
            rect,
            phantom: PhantomData,
        }
    }

    pub fn from_rect_intersect(grid: &'a mut G, rect: RectOf<Idx, N>) -> Self {
        unsafe { Self::from_rect_unchecked(grid, grid.rect().intersect_or_empty(rect)) }
    }
}

/// The view is relative to itself (its `pos` stays zero): moves the view by `pos`.
/// Returns `false` (and does nothing) if it would go outside the grid.
impl<'a, G, T, Idx, const N: usize> SetPosition<Idx, N> for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    fn set_pos(&mut self, pos: Vector<Idx, N>) -> bool {
        self.set_rect(RectOf::new(pos, self.size()))
    }
}
/// Resizes the view from its start. Returns `false` (and does nothing) if it would go outside the grid.
impl<'a, G, T, Idx, const N: usize> SetSize<Idx, N> for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    fn set_size(&mut self, size: Vector<Idx, N>) -> bool {
        self.set_rect(RectOf::new(zero(), size))
    }
}
/// `rect` is relative to the view (its `pos` is zero).
/// Returns `false` (and does nothing) if `rect` would go outside the grid.
impl<'a, G, T, Idx, const N: usize> SetRectangle<Idx, N> for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    fn set_rect(&mut self, rect: RectOf<Idx, N>) -> bool {
        let rect = rect.moved_by(self.rect.pos);
        if !self.grid.rect().is_rect_inside(rect) {
            return false;
        }
        self.rect = rect;
        true
    }
    unsafe fn set_rect_unchecked(&mut self, rect: RectOf<Idx, N>) {
        self.rect = rect.moved_by(self.rect.pos);
    }
}


impl<'s, G, T, Idx, const N: usize> Length for GridViewMut<'s, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    #[inline(always)]
    fn len(&self) -> usize {
        self.rect.size.area_usize()
    }
}

/// The cells of the view, keyed by their position in the grid (not relative to the view).
/// Their hitbox is [`RectOf::SIZED_ONE`] (the shape of a cell), their bounding box the cell.
///
/// ```
/// use hexga_core::prelude::*;
/// use hexga_math::prelude::*;
/// use hexga_spatial::prelude::*;
///
/// let mut grid = Grid2::from_fn(vec2i(4, 4), |p| p.x + 10 * p.y);
/// {
///     let view = grid.view().subview(rect2i(1, 1, 2, 2)).unwrap();
///     assert_eq!(view.len(), 4);
///     // Indexed and iterated with the positions of the grid.
///     assert_eq!(view[vec2i(1, 1)], 11);
///     let first = view.into_iter().next().unwrap();
///     assert_eq!((first.key(), *first.value()), (vec2i(1, 1), 11));
/// }
/// let mut view = grid.view_mut();
/// view.crop_or_panic(rect2i(1, 1, 2, 2));
/// for mut entry in view {
///     *entry.value_mut() = -1;
/// }
/// assert_eq!(grid[vec2i(2, 2)], -1);
/// assert_eq!(grid[vec2i(3, 3)], 33);
/// ```
impl<'a, G, T, Idx, const N: usize> IntoIterator for GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    T: 'a,
{
    type Item = crate::ispatial::SpatialEntryMut<'a, Vector<Idx, N>, T, RectOf<Idx, N>, Idx, N>;
    type IntoIter = std::iter::Map<GridViewIterMut<'a, G, T, Idx, N>, fn((Vector<Idx, N>, &'a mut T)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        // The rectangle of the view is always inside the grid.
        unsafe { GridViewIterMut::from_rect_unchecked(self.grid, self.rect) }.map(crate::ispatial::cell_entry_mut as fn((Vector<Idx, N>, &'a mut T)) -> Self::Item)
    }
}

/// Maps the cells of the view, borrowed: see [`MapInto`] for [`GridView`].
impl<'a, 'b, G, T, Idx, const N: usize> MapInto for &'b GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    T: 'b,
    Idx: Integer,
{
    type Item = &'b T;
    type WithType<R> = <G as IGrid<T, Idx, N>>::WithType<R>;

    fn map_into<F, R>(self, f: F) -> Self::WithType<R>
    where
        F: FnMut(&'b T) -> R,
    {
        self.as_view().map_into(f)
    }
}
/// In parallel (with the `rayon` feature).
impl<'a, 'b, G, T, Idx, const N: usize> ParMapInto for &'b GridViewMut<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N> + Sync,
    T: Sync + 'b,
    Idx: Integer + Sync,
{
    fn par_map_into<F, R>(self, f: F) -> Self::WithType<R>
    where
        F: Fn(&'b T) -> R + Sync,
        R: Send,
    {
        self.as_view().par_map_into(f)
    }
}
