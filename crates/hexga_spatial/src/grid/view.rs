use super::*;

/*
/// Just for [`GridView`] and [`GridViewMut`] that don't own the underlying grid
pub trait IGridViewNonOwned<G, T, Idx, const N : usize> :
      IRectangle<Idx,N>
    + Get<Vector<Idx,N>,Output=T>
    + Index<Vector<Idx,N>,Output=T>
    where
    G : IGrid<T, Idx, N>,
    Idx : Integer
{
}
*/

/// Trait to a view into an N-dimensional grid.
///
/// Can only shrink / be cropped.
pub trait IGridView<G, T, Idx, const N: usize>:
    GetRectangle<Idx, N> + Get<Vector<Idx, N>, Output = T> + TryGet<Vector<Idx, N>, Output = T> + Index<Vector<Idx, N>, Output = T>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    type WithLifetime<'a>: IGridView<G, T, Idx, N>
    where
        Self: 'a;
    fn view<'a, 'b>(&'a self) -> Self::WithLifetime<'b>
    where
        'a: 'b;

    fn subview<'a, 'b>(&'a self, mut rect: Rectangle<Idx, N>) -> Option<Self::WithLifetime<'b>>
    where
        'a: 'b,
    {
        rect.move_by(self.pos());
        if !self.rect().is_rect_inside(rect) {
            None
        } else {
            Some(unsafe { self.subview_from_translated_rect_unchecked(rect) })
        }
    }
    fn subview_intersect<'a, 'b>(&'a self, mut rect: Rectangle<Idx, N>) -> Self::WithLifetime<'b>
    where
        'a: 'b,
    {
        rect.move_by(self.pos());
        unsafe { self.subview_from_translated_rect_unchecked(self.rect().intersect_or_empty(rect)) }
    }

    fn cells(&self) -> GridViewIter<'_, G, T, Idx, N> {
        unsafe { GridViewIter::from_rect_unchecked(self.grid_unchecked(), self.rect()) }
    }
    fn for_each_cells<F>(&self, f: F)
    where
        F: FnMut((Vector<Idx, N>, &T)),
    {
        self.cells().for_each(f);
    }

    /// `self.crop_intersect(subrect).to_grid()`
    fn subgrid<'a, 'b>(&'a self, subrect: Rectangle<Idx, N>) -> G
    where
        T: Clone,
        Self: Crop<Idx, N>,
        Self::WithLifetime<'b>: ToGrid<T, Idx, N, Output = G>,
        'a: 'b,
    {
        self.subview_intersect(subrect).to_grid()
    }

    fn transform<Dest, F>(&self, mut f: F) -> <G as IGrid<T, Idx, N>>::WithType<Dest>
    where
        F: FnMut(&T) -> Dest,
    {
        let allocator = unsafe { self.grid_unchecked() }.allocator().clone();
        <G as IGrid<T, Idx, N>>::WithType::<Dest>::from_fn_in(self.size(), |idx| f(&*unsafe { self.get_unchecked(idx) }), allocator)
    }

    fn transform_par<Dest, F>(&self, f: F) -> <G as IGrid<T, Idx, N>>::WithType<Dest>
    where
        F: Fn(&T) -> Dest + Sync,
        T: Send + Sync,
        Dest: Send,
        Idx: Sync,
        G: Sync,
        Self: Sync,
    {
        let allocator = unsafe { self.grid_unchecked() }.allocator().clone();
        <G as IGrid<T, Idx, N>>::WithType::<Dest>::from_fn_par_in(self.size(), |idx| f(&*unsafe { self.get_unchecked(idx) }), allocator)
    }

    fn update_into_or_panic<O, G2>(&self, other: &mut O)
    where
        O: IGridViewMut<G2, T, Idx, N>,
        G2: IGrid<T, Idx, N>,
        T: Clone,
        Self: Sized,
    {
        self.update_into(other).unwrap()
    }
    fn update_into<O, G2>(&self, other: &mut O) -> Result<(), ()>
    where
        O: IGridViewMut<G2, T, Idx, N>,
        G2: IGrid<T, Idx, N>,
        T: Clone,
        Self: Sized,
    {
        other.update_from(self)
    }

    #[doc(hidden)]
    unsafe fn grid_unchecked(&self) -> &G;

    #[doc(hidden)]
    unsafe fn subview_from_translated_rect_unchecked<'a, 'b>(&'a self, rect: Rectangle<Idx, N>) -> Self::WithLifetime<'b>
    where
        'a: 'b;
}

/// A view to a N-dimensional grid.
///
/// Can only shrink / be cropped.
pub struct GridView<'a, G, T, Idx, const N: usize>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    grid: &'a G,
    rect: Rectangle<Idx, N>,
    phantom: std::marker::PhantomData<T>,
}

/*
impl<'c, G, T, Idx, const N : usize> IGridViewNonOwned<G, T, Idx, N> for GridView<'c, G, T, Idx, N> where
    G : IGrid<T, Idx, N>,
    Idx : Integer {}
*/

impl<'c, G, T, Idx, const N: usize> IGridView<G, T, Idx, N> for GridView<'c, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    type WithLifetime<'a>
        = GridView<'a, G, T, Idx, N>
    where
        Self: 'a;
    fn view<'a, 'b>(&'a self) -> Self::WithLifetime<'b>
    where
        'a: 'b,
    {
        unsafe { GridView::from_rect_unchecked(self.grid, self.rect) }
    }

    unsafe fn grid_unchecked(&self) -> &G {
        self.grid
    }
    unsafe fn subview_from_translated_rect_unchecked<'a, 'b>(&'a self, rect: Rectangle<Idx, N>) -> Self::WithLifetime<'b>
    where
        'a: 'b,
    {
        unsafe { GridView::from_rect_unchecked(self.grid, rect) }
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

impl<'a, P, G, T, Idx, const N: usize> CollectionIndex<P> for GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    P: Into<Vector<Idx, N>>,
{
    type Output = <G as CollectionIndex<Vector<Idx, N>>>::Output;
    type Ref<'b>
        = <G as CollectionIndex<Vector<Idx, N>>>::Ref<'b>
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
    #[inline(always)]
    fn get<'b>(&'b self, index: P) -> Option<Self::Ref<'b>>
    where
        Self::Output: 'b,
    {
        self.grid.get(index.into() + self.rect.pos)
    }
    #[inline(always)]
    #[track_caller]
    unsafe fn get_unchecked<'b>(&'b self, index: P) -> Self::Ref<'b>
    where
        Self::Output: 'b,
    {
        unsafe { self.grid.get_unchecked(index.into() + self.rect.pos) }
    }
}
impl<'a, P, G, T, Idx, const N: usize> TryGet<P> for GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    P: Into<Vector<Idx, N>>,
{
    type Error = <G as TryGet<Vector<Idx, N>>>::Error;
    fn try_get<'b>(&'b self, index: P) -> Result<Self::Ref<'b>, Self::Error>
    where
        Self::Output: 'b,
    {
        self.grid.try_get(index.into() + self.rect.pos)
    }
}

impl<'a, P, G, T, Idx, const N: usize> Index<P> for GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
    P: Into<Vector<Idx, N>>,
{
    type Output = <Self as CollectionIndex<Vector<Idx, N>>>::Output;

    #[track_caller]
    fn index(&self, index: P) -> &Self::Output {
        self.grid.index(index.into() + self.rect.pos)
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

    pub fn from_rect(grid: &'a G, rect: Rectangle<Idx, N>) -> Option<Self> {
        if !grid.rect().is_rect_inside(rect) {
            None
        } else {
            Some(unsafe { Self::from_rect_unchecked(grid, rect) })
        }
    }
    pub unsafe fn from_rect_unchecked(grid: &'a G, rect: Rectangle<Idx, N>) -> Self {
        Self {
            grid,
            rect,
            phantom: PhantomData,
        }
    }

    pub fn from_rect_intersect(grid: &'a G, rect: Rectangle<Idx, N>) -> Self {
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
        self.set_rect(Rectangle::new(pos, self.size()))
    }
}
/// Resizes the view from its start. Returns `false` (and does nothing) if it would go outside the grid.
impl<'a, G, T, Idx, const N: usize> SetSize<Idx, N> for GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    fn set_size(&mut self, size: Vector<Idx, N>) -> bool {
        self.set_rect(Rectangle::new(zero(), size))
    }
}
/// `rect` is relative to the view (its `pos` is zero).
/// Returns `false` (and does nothing) if `rect` would go outside the grid.
impl<'a, G, T, Idx, const N: usize> SetRectangle<Idx, N> for GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    fn set_rect(&mut self, rect: Rectangle<Idx, N>) -> bool {
        let rect = rect.moved_by(self.rect.pos);
        if !self.grid.rect().is_rect_inside(rect) {
            return false;
        }
        self.rect = rect;
        true
    }
    unsafe fn set_rect_unchecked(&mut self, rect: Rectangle<Idx, N>) {
        self.rect = rect.moved_by(self.rect.pos);
    }
}

impl<'a, G, T, Idx, const N: usize> Crop<Idx, N> for GridView<'a, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    /// `subrect` is relative to the view.
    unsafe fn crop_unchecked(&mut self, subrect: Rectangle<Idx, N>) {
        self.rect = Rectangle::new(self.rect.pos + subrect.pos, subrect.size);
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

/// The cells of the view, found by their position relative to the view (like [`Get`]).
impl<'s, G, T, Idx, const N: usize> ISpatialRef<Idx, N> for GridView<'s, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    type Key = Vector<Idx, N>;
    type Value = T;

    fn at<'a>(&'a self, pos: Vector<Idx, N>) -> impl Iterator<Item = GridEntry<&'a T, Idx, N>>
    where
        T: 'a,
    {
        self.iter_rect(Rectangle::new(pos, Vector::ONE))
    }
    fn rect_of(&self, pos: Vector<Idx, N>) -> Option<Rectangle<Idx, N>> {
        Rectangle::new(Vector::ZERO, self.rect.size).is_inside(pos).then(|| Rectangle::new(pos, Vector::ONE))
    }

    fn entries<'a>(&'a self) -> impl Iterator<Item = GridEntry<&'a T, Idx, N>>
    where
        T: 'a,
    {
        self.iter_rect(Rectangle::new(Vector::ZERO, self.rect.size))
    }

    fn iter_rect<'a>(&'a self, rect: Rectangle<Idx, N>) -> impl Iterator<Item = GridEntry<&'a T, Idx, N>>
    where
        T: 'a,
    {
        let origin = self.rect.pos;
        // The view is inside its grid.
        let rect = self.rect.intersect_or_empty(Rectangle::new(rect.pos + origin, rect.size));
        unsafe { GridViewIter::from_rect_unchecked(self.grid, rect) }.map(move |(pos, value)| cell_entry((pos - origin, value)))
    }

    fn bounding_box(&self) -> Option<Rectangle<Idx, N>> {
        (self.len() > 0).then(|| Rectangle::new(Vector::ZERO, self.rect.size))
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

/// The cells of the view, found by their position relative to the view (like [`Get`]).
impl<'s, G, T, Idx, const N: usize> ISpatialRef<Idx, N> for GridView<'s, G, T, Idx, N>
where
    G: IGrid<T, Idx, N>,
    Idx: Integer,
{
    type Key = Vector<Idx, N>;
    type Value = T;

    fn at<'a>(&'a self, pos: Vector<Idx, N>) -> impl Iterator<Item = GridEntry<&'a T, Idx, N>>
    where
        T: 'a,
    {
        self.iter_rect(Rectangle::new(pos, Vector::ONE))
    }
    fn rect_of(&self, pos: Vector<Idx, N>) -> Option<Rectangle<Idx, N>> {
        Rectangle::new(Vector::ZERO, self.rect.size).is_inside(pos).then(|| Rectangle::new(pos, Vector::ONE))
    }

    fn entries<'a>(&'a self) -> impl Iterator<Item = GridEntry<&'a T, Idx, N>>
    where
        T: 'a,
    {
        self.iter_rect(Rectangle::new(Vector::ZERO, self.rect.size))
    }

    fn iter_rect<'a>(&'a self, rect: Rectangle<Idx, N>) -> impl Iterator<Item = GridEntry<&'a T, Idx, N>>
    where
        T: 'a,
    {
        let origin = self.rect.pos;
        // The view is inside its grid.
        let rect = self.rect.intersect_or_empty(Rectangle::new(rect.pos + origin, rect.size));
        unsafe { GridViewIter::from_rect_unchecked(self.grid, rect) }.map(move |(pos, value)| cell_entry((pos - origin, value)))
    }

    fn bounding_box(&self) -> Option<Rectangle<Idx, N>> {
        (self.len() > 0).then(|| Rectangle::new(Vector::ZERO, self.rect.size))
    }
}
