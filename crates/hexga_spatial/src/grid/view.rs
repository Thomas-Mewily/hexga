use super::*;

/// A view to a N-dimensional grid.
///
/// Can only shrink / be cropped.
pub struct GridView<'a, G, T, Idx, const N: usize>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    grid: &'a G,
    rect: RectOf<Idx, N>,
    phantom: std::marker::PhantomData<T>,
}


impl<'a, G, T, Idx, const N: usize> GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    /// The part of the view inside `rect` (relative to the view), `None` if `rect` isn't inside the view.
    pub fn subview(&self, rect: RectOf<Idx, N>) -> Option<Self> {
        (*self).try_crop(rect).ok()
    }
    /// The part of the view inside `rect` (relative to the view), intersected with the view.
    pub fn subview_intersect(&self, rect: RectOf<Idx, N>) -> Self {
        let mut view = *self;
        view.crop(rect);
        view
    }

    /// The cells of the view, with their position in the grid.
    pub fn cells(&self) -> GridViewIter<'a, G, T, Idx, N> {
        // The rectangle of the view is always inside the grid.
        unsafe { GridViewIter::from_rect_unchecked(self.grid, self.rect) }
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
        Self: ToGrid<T, Idx, N, Output = G>,
    {
        self.subview_intersect(subrect).to_grid()
    }

    pub fn update_into_or_panic<G2>(&self, other: &mut GridViewMut<'_, G2, T, Idx, N>)
    where
        G2: IGrid<T, Idx, N>,
        T: Clone,
    {
        self.update_into(other).unwrap()
    }
    /// `Err` if the sizes are different.
    pub fn update_into<G2>(&self, other: &mut GridViewMut<'_, G2, T, Idx, N>) -> Result<(), ()>
    where
        G2: IGrid<T, Idx, N>,
        T: Clone,
    {
        other.update_from(self)
    }

    /// The whole grid, also outside the view.
    #[doc(hidden)]
    pub unsafe fn grid_unchecked(&self) -> &'a G {
        self.grid
    }

    /// The grid, and the rectangle of the view in it.
    pub(crate) fn parts(&self) -> (&'a G, RectOf<Idx, N>) {
        (self.grid, self.rect)
    }
}

/// Maps the cells of the view, borrowed: the grid is kept. The result is a new grid of the size of the view.
impl<'a, G, T, Idx, const N: usize> MapInto for GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    T: 'a,
    Idx: Integer,
{
    type Item = &'a T;
    type WithType<R> = <G as IGrid<T, Idx, N>>::WithType<R>;

    fn map_into<F, R>(self, mut f: F) -> Self::WithType<R>
    where
        F: FnMut(&'a T) -> R,
    {
        let grid: &'a G = self.grid;
        let allocator = grid.allocator().clone();
        <G as IGrid<T, Idx, N>>::WithType::<R>::from_fn_in(self.size(), |idx| f(&grid[self.rect.pos + idx]), allocator)
    }
}
/// In parallel (with the `rayon` feature, see [`IGrid::par_from_fn_in`]).
impl<'a, G, T, Idx, const N: usize> ParMapInto for GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N> + Sync,
    T: Sync + 'a,
    Idx: Integer + Sync,
{
    fn par_map_into<F, R>(self, f: F) -> Self::WithType<R>
    where
        F: Fn(&'a T) -> R + Sync,
        R: Send,
    {
        let grid: &'a G = self.grid;
        let allocator = grid.allocator().clone();
        <G as IGrid<T, Idx, N>>::WithType::<R>::par_from_fn_in(self.size(), |idx| f(&grid[self.rect.pos + idx]), allocator)
    }
}

impl<'a, G, T, Idx, const N: usize> Copy for GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
}
impl<'a, G, T, Idx, const N: usize> Clone for GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    fn clone(&self) -> Self {
        Self {
            grid: self.grid,
            rect: self.rect,
            phantom: std::marker::PhantomData,
        }
    }
}

impl<'a, G, T, Idx, const N: usize> PartialEq for GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    T: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.rect == other.rect && self.cells().eq(other.cells())
    }
}

impl<'a, G, T, Idx, const N: usize> Eq for GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    T: Eq,
{
}

impl<'a, G, T, Idx, const N: usize> Hash for GridView<'a, G, T, Idx, N>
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

impl<'a, G, T, Idx, const N: usize> PartialOrd for GridView<'a, G, T, Idx, N>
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

impl<'a, G, T, Idx, const N: usize> Ord for GridView<'a, G, T, Idx, N>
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

impl<'a, G, T, Idx, const N: usize> GetPosition<Idx, N> for GridView<'a, G, T, Idx, N>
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
impl<'a, G, T, Idx, const N: usize> GetSize<Idx, N> for GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    #[inline(always)]
    fn size(&self) -> Vector<Idx, N> {
        self.rect.size
    }
}

impl<'a, G, T, Idx, const N: usize> CollectionBijective for GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
}

impl<'s, G, T, Idx, const N: usize, Output: ?Sized> Collection<Output> for GridView<'s, G, T, Idx, N>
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

/// By the position in the grid (the key of a cell, not relative to the view), only the cells inside the view: the
/// reference is the entry of the cell ([`SpatialEntryRef`]), which derefs to the value.
impl<'a, P, G, T, Idx, const N: usize> CollectionIndex<P> for GridView<'a, G, T, Idx, N>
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
impl<'a, P, G, T, Idx, const N: usize> Get<P> for GridView<'a, G, T, Idx, N>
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
impl<'a, P, G, T, Idx, const N: usize> TryGet<P> for GridView<'a, G, T, Idx, N>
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
impl<'a, P, G, T, Idx, const N: usize> Index<P> for GridView<'a, G, T, Idx, N>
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

impl<'a, G, T, Idx, const N: usize> GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    pub fn new(grid: &'a G) -> Self {
        unsafe { Self::from_rect_unchecked(grid, grid.rect()) }
    }

    pub fn from_rect(grid: &'a G, rect: RectOf<Idx, N>) -> Option<Self> {
        if !grid.rect().is_rect_inside(rect) {
            None
        } else {
            Some(unsafe { Self::from_rect_unchecked(grid, rect) })
        }
    }
    pub unsafe fn from_rect_unchecked(grid: &'a G, rect: RectOf<Idx, N>) -> Self {
        Self {
            grid,
            rect,
            phantom: PhantomData,
        }
    }

    pub fn from_rect_intersect(grid: &'a G, rect: RectOf<Idx, N>) -> Self {
        unsafe { Self::from_rect_unchecked(grid, grid.rect().intersect_or_empty(rect)) }
    }
}

/// The view is relative to itself (its `pos` stays zero): moves the view by `pos`.
/// Returns `false` (and does nothing) if it would go outside the grid.
impl<'a, G, T, Idx, const N: usize> SetPosition<Idx, N> for GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    fn set_pos(&mut self, pos: Vector<Idx, N>) -> bool {
        self.set_rect(RectOf::new(pos, self.size()))
    }
}
/// Resizes the view from its start. Returns `false` (and does nothing) if it would go outside the grid.
impl<'a, G, T, Idx, const N: usize> SetSize<Idx, N> for GridView<'a, G, T, Idx, N>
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
impl<'a, G, T, Idx, const N: usize> SetRectangle<Idx, N> for GridView<'a, G, T, Idx, N>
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


impl<'s, G, T, Idx, const N: usize> Length for GridView<'s, G, T, Idx, N>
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
impl<'a, G, T, Idx, const N: usize> IntoIterator for GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    T: 'a,
{
    type Item = crate::ispatial::SpatialEntryRef<'a, Vector<Idx, N>, T, RectOf<Idx, N>, Idx, N>;
    type IntoIter = std::iter::Map<GridViewIter<'a, G, T, Idx, N>, fn((Vector<Idx, N>, &'a T)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        // The rectangle of the view is always inside the grid.
        unsafe { GridViewIter::from_rect_unchecked(self.grid, self.rect) }.map(crate::ispatial::cell_entry_ref as fn((Vector<Idx, N>, &'a T)) -> Self::Item)
    }
}

#[cfg(test)]
mod map_test {
    use super::*;

    #[test]
    fn a_view_maps_its_cells_to_a_new_grid_and_keeps_the_source() {
        let grid = Grid2::from_fn(vec2i(4, 3), |p| p.x + 10 * p.y);
        let view = grid.view().subview(Rect2i::new(vec2i(1, 1), vec2i(2, 2))).unwrap();

        let mapped = view.map_into(|v| v * 2);
        assert_eq!(mapped.size(), vec2i(2, 2));
        assert_eq!(mapped[vec2i(0, 0)], 22);
        assert_eq!(mapped[vec2i(1, 1)], 2 * 22);
        assert_eq!(grid[vec2i(1, 1)], 11);
    }

    #[test]
    fn par_map_into_gives_the_same_grid_as_map_into() {
        let grid = Grid2::from_fn(vec2i(5, 4), |p| p.x * p.y);
        let view = grid.view();
        assert_eq!(view.par_map_into(|v| v + 1), view.map_into(|v| v + 1));
    }
}
