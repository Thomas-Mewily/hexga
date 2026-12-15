use super::*;

/// A N-dimensional grid.
///
/// The zero-sized markers customize it without being stored:
///
/// - `B`: the memory layout, a [`GridBijection`] between a position and the index of its value.
/// - `F`: how the grid is formatted, see [`FmtPolicy`].
/// - `S`: how the grid is serialized, saved and loaded, see [`SerializeAs`], [`SaveAs`] and [`LoadAs`].
///
/// Every trait impl only requires what it uses, so the markers don't need to implement anything by themselves.
///
/// `E` is stored: its [`EditPolicy`] is told what changes in the grid (`()` by default: nothing). It is not serialized, not
/// compared, and it is its [`Default`] in a grid built from scratch.
pub struct GridOf<T, Idx, const N: usize, B = BijectionVectorToUsize, E = (), F = FmtGrid, S = SerdeGrid, A: Allocator = AllocGlobal>
where
    Idx: Integer,
{
    pub(crate) size: Vector<Idx, N>,
    pub(crate) values: Vec<T, A>,
    pub(crate) marker: PhantomData<(B, F, S)>,
    pub(crate) policy: E,
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> Clone for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: Clone,
    Idx: Integer,
    T: Clone,
{
    fn clone(&self) -> Self {
        Self {
            size: self.size,
            values: self.values.clone(),
            marker: PhantomData,
            policy: self.policy.clone(),
        }
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator, A2: Allocator, E> PartialEq<GridOf<T, Idx, N, B, E, F, S, A2>> for GridOf<T, Idx, N, B, E, F, S, A>
where
    Idx: Integer,
    T: PartialEq,
{
    fn eq(&self, other: &GridOf<T, Idx, N, B, E, F, S, A2>) -> bool {
        self.size == other.size && self.values.as_slice() == other.values.as_slice()
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator, E> Eq for GridOf<T, Idx, N, B, E, F, S, A>
where
    Idx: Integer,
    T: Eq,
{
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator, E> PartialOrd for GridOf<T, Idx, N, B, E, F, S, A>
where
    Idx: Integer,
    T: PartialOrd,
{
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        (&self.size, self.values.as_slice()).partial_cmp(&(&other.size, other.values.as_slice()))
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator, E> Ord for GridOf<T, Idx, N, B, E, F, S, A>
where
    Idx: Integer,
    T: Ord,
{
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        (&self.size, self.values.as_slice()).cmp(&(&other.size, other.values.as_slice()))
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator, E> core::hash::Hash for GridOf<T, Idx, N, B, E, F, S, A>
where
    Idx: Integer,
    T: core::hash::Hash,
{
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.size.hash(state);
        self.values.as_slice().hash(state);
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator + Default, E> Default for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: Default,
    Idx: Integer,
{
    fn default() -> Self {
        Self {
            size: ___(),
            values: Vec::new_in(A::default()),
            marker: PhantomData,
            policy: E::default(),
        }
    }
}

macro_rules! impl_grid_fmt_method {
    ($trait_name :ident) => {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            writeln!(f)?;

            const SEP: &'static str = " ";
            let size = self.size();

            use ::core::fmt::Write;

            let strings = self
                .cells()
                .map(|(_, v)| {
                    let mut s = String::new();
                    let wrapper = fmt::from_fn(|f| ::core::fmt::$trait_name::fmt(v, f));
                    write!(s, "{}", wrapper)?;
                    Ok(s)
                })
                .collect::<Result<Vec<_>, _>>()?;

            match N {
                2 => {
                    let width = strings.iter().map(|s| s.len()).max().unwrap_or(0);
                    let g = unsafe { GridOf::<_, _, N>::from_vec_unchecked(size, strings) };

                    for y in (0..size[1].to_usize()).rev() {
                        for x in 0..size[0].to_usize() {
                            let mut idx = Vector::<Idx, N>::ZERO;
                            idx[0] = Idx::cast_from(x);
                            idx[1] = Idx::cast_from(y);
                            write!(f, "{:>width$}", g[idx], width = width)?;
                            f.write_str(SEP)?;
                        }
                        writeln!(f)?;
                    }
                }
                _ => {
                    for v in &strings {
                        write!(f, "{}", v)?;
                        f.write_str(SEP)?;
                    }
                }
            }
            writeln!(f, "size: {:?}", size)
        }
    };
}

// The grid itself is formatted through its `F` marker (see `details.rs`).
// `FmtGrid`, the default marker, formats the grid through its view.
map_on_std_fmt!(
    ($trait_name :ident) =>
    {
        impl<'a, G, T, Idx, const N : usize> std::fmt::$trait_name for GridView<'a, G, T, Idx, N> where G : IGrid<T, Idx, N>, Idx : Integer, T: std::fmt::$trait_name
        {
            impl_grid_fmt_method!($trait_name);
        }

        impl<'a, G, T, Idx, const N : usize> std::fmt::$trait_name for GridViewMut<'a, G, T, Idx, N> where G : IGrid<T, Idx, N>, Idx : Integer, T: std::fmt::$trait_name
        {
            impl_grid_fmt_method!($trait_name);
        }
    }
);

impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> Map for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
{
    type Item = T;
    fn map<Func>(mut self, f: Func) -> Self
    where
        Func: FnMut(T) -> T,
    {
        self.values = self.values.map(f);
        self.policy.changed_all();
        self
    }
}
impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> MapInto for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
{
    type Item = T;
    type WithType<R> = GridOf<R, Idx, N, B, E, F, S, A>;
    fn map_into<Func, R>(self, f: Func) -> Self::WithType<R>
    where
        Func: FnMut(T) -> R,
    {
        GridOf {
            size: self.size,
            values: self.values.map_into(f),
            marker: PhantomData,
            policy: {
                let mut policy = self.policy;
                policy.changed_all();
                policy
            },
        }
    }
}
/// Maps a borrowed grid: the source is kept.
impl<T: Copy, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> MapInto for &GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
{
    type Item = T;
    type WithType<R> = GridOf<R, Idx, N, B, E, F, S, A>;
    fn map_into<Func, R>(self, f: Func) -> Self::WithType<R>
    where
        Func: FnMut(T) -> R,
    {
        GridOf {
            size: self.size,
            values: MapInto::map_into(&self.values, f),
            marker: PhantomData,
            policy: E::default(),
        }
    }
}
/// Zips over the intersection of the grids: the result size is the component-wise min of all the sizes.
///
/// Zipping no grid (`M == 0`) doesn't compile: there is no allocator to give to an empty grid.
impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> MapZip for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    fn map_zip<Func, const M: usize>(this: [Self; M], f: Func) -> Self
    where
        Func: FnMut([T; M]) -> T,
    {
        Self::map_zip_into(this, f)
    }
}
/// Zips over the intersection of the grids: the result size is the component-wise min of all the sizes.
///
/// Zipping no grid (`M == 0`) doesn't compile: there is no allocator to give to an empty grid.
impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> MapZipInto for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    fn map_zip_into<Func, R, const M: usize>(this: [Self; M], mut f: Func) -> Self::WithType<R>
    where
        Func: FnMut([T; M]) -> R,
    {
        let (size, sizes) = Self::zip_size(&this);
        if sizes.iter().all(|s| *s == size) {
            // Same layout everywhere: zip the storage directly.
            let allocator = this[0].values.allocator().clone();
            let mut iters = this.map(|g| g.values.into_iter());
            let mut values = Vec::with_capacity_in(size.area_usize(), allocator);
            for _ in 0..size.area_usize() {
                values.push(f(core::array::from_fn(|i| iters[i].next().expect("the grids have the same size"))));
            }
            return GridOf {
                size,
                values,
                marker: PhantomData,
                policy: E::default(),
            };
        }
        Self::zip_different_sizes(this, size, sizes, f)
    }
}

/// Like [`MapZip`], the storage of the grids is zipped on many threads when the grids have the same size.
impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> ParMap for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
{
    fn par_map<Func>(mut self, f: Func) -> Self
    where
        Func: Fn(T) -> T + Sync,
        T: Send,
    {
        self.values = self.values.par_map(f);
        self.policy.changed_all();
        self
    }
}
impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> ParMapInto for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
{
    fn par_map_into<Func, R>(self, f: Func) -> Self::WithType<R>
    where
        Func: Fn(T) -> R + Sync,
        R: Send,
        T: Send,
    {
        GridOf {
            size: self.size,
            values: self.values.par_map_into(f),
            marker: PhantomData,
            policy: {
                let mut policy = self.policy;
                policy.changed_all();
                policy
            },
        }
    }
}
impl<T: Copy + Sync, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> ParMapInto for &GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
{
    fn par_map_into<Func, R>(self, f: Func) -> Self::WithType<R>
    where
        Func: Fn(T) -> R + Sync,
        R: Send,
        T: Send,
    {
        GridOf {
            size: self.size,
            values: (&self.values).par_map_into(f),
            marker: PhantomData,
            policy: E::default(),
        }
    }
}
impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> ParMapZip for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    fn par_map_zip<Func, const M: usize>(this: [Self; M], f: Func) -> Self
    where
        Func: Fn([T; M]) -> T + Sync,
        T: Send,
    {
        Self::par_map_zip_into(this, f)
    }
}
impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> ParMapZipInto for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    fn par_map_zip_into<Func, R, const M: usize>(this: [Self; M], f: Func) -> Self::WithType<R>
    where
        Func: Fn([T; M]) -> R + Sync,
        R: Send,
        T: Send,
    {
        let (size, sizes) = Self::zip_size(&this);
        if sizes.iter().all(|s| *s == size) {
            let allocator = this[0].values.allocator().clone();
            return GridOf {
                size,
                values: par_map_zip_into_vec_in(this.map(|g| g.values), f, allocator),
                marker: PhantomData,
                policy: E::default(),
            };
        }
        // The bijection reads each source once, in the order of the result: not worth many threads.
        Self::zip_different_sizes(this, size, sizes, f)
    }
}
impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    /// The size of the intersection of the grids, and the size of each one.
    fn zip_size<const M: usize>(this: &[Self; M]) -> (Vector<Idx, N>, [Vector<Idx, N>; M]) {
        const { assert!(M > 0, "can't zip no grid: there is no allocator for the empty one") };
        let sizes = this.each_ref().map(|g| g.size);
        let size = sizes.iter().fold(sizes[0], |a, b| a.map_with(*b, |a, b| if b < a { b } else { a }));
        (size, sizes)
    }

    /// The grids don't have the same layout: the value at each position of the intersection is moved from each grid.
    fn zip_different_sizes<R, Func, const M: usize>(this: [Self; M], size: Vector<Idx, N>, sizes: [Vector<Idx, N>; M], mut f: Func) -> GridOf<R, Idx, N, B, E, F, S, A>
    where
        Func: FnMut([T; M]) -> R,
    {
        let allocator = this[0].values.allocator().clone();
        let mut values = this.map(|g| g.values.map_into(Some));
        let area = size.area_usize();
        let mut result = Vec::with_capacity_in(area, allocator);
        for index in 0..area {
            // Safety: `index < area`, and `pos` is inside every grid since `size` is the min of their sizes.
            let pos = unsafe { B::to_source_unchecked(&size, index) };
            result.push(f(core::array::from_fn(|i| {
                let source_index = unsafe { B::to_target_unchecked(&sizes[i], pos) };
                values[i][source_index].take().expect("bijection hit the same index twice")
            })));
        }
        GridOf {
            size,
            values: result,
            marker: PhantomData,
            policy: E::default(),
        }
    }
}
impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> GridOf<T, Idx, N, B, E, F, S, A>
where
    Idx: Integer,
{
    impl_number_basic_trait!();
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> GridOf<T, Idx, N, B, E, F, S, A>
where
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    /// The same grid with another memory layout `B2`. The value at each position stays the same.
    ///
    /// Always reuses the storage: the values are permuted in place, following the cycles of the permutation `B -> B2`.
    pub fn with_bijection<B2>(self) -> GridOf<T, Idx, N, B2, E, F, S, A>
    where
        B2: GridBijection<Idx, N>,
    {
        let size = self.size;
        let mut values = self.values;
        // Where the value stored at `index` (layout `B`) goes in the layout `B2`.
        // Safety: `B` and `B2` are bijections over `0..len`.
        let dest = |index: usize| unsafe { B2::to_target_unchecked(&size, B::to_source_unchecked(&size, index)) };

        use hexga_bit_set::BitSet;

        // The indices whose value was already moved to its destination.
        let mut placed = BitSet::<Vec<u64>>::with_capacity(values.len());
        for start in 0..values.len() {
            if placed[start] {
                continue;
            }
            // Each swap puts the value at `start` at its destination, and brings the next value of the cycle to `start`.
            let mut next = dest(start);
            while next != start {
                values.swap(start, next);
                placed.set(next, true);
                next = dest(next);
            }
        }
        GridOf { size, values, marker: PhantomData, policy: self.policy }
    }
}

/// A [`RowMajor`] grid into a [`RowMajorYDown`] one (like an image). Reuses the storage: the rows are reversed in place.
impl<T, Idx, F, S, A: Allocator + Clone, E> From<GridOf<T, Idx, 2, RowMajor, E, FmtGrid, SerdeGrid, A>> for GridOf<T, Idx, 2, RowMajorYDown, E, F, S, A>
where
    Idx: Integer,
{
    fn from(grid: GridOf<T, Idx, 2, RowMajor, E, FmtGrid, SerdeGrid, A>) -> Self {
        grid.with_bijection::<RowMajorYDown>().with_fmt::<F>().with_serde::<S>()
    }
}

/// A [`RowMajorYDown`] grid (like an image) into a [`RowMajor`] one. Reuses the storage: the rows are reversed in place.
impl<T, Idx, F, S, A: Allocator + Clone, E> From<GridOf<T, Idx, 2, RowMajorYDown, E, F, S, A>> for GridOf<T, Idx, 2, RowMajor, E, FmtGrid, SerdeGrid, A>
where
    Idx: Integer,
{
    fn from(grid: GridOf<T, Idx, 2, RowMajorYDown, E, F, S, A>) -> Self {
        grid.with_bijection::<RowMajor>().with_fmt::<FmtGrid>().with_serde::<SerdeGrid>()
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator, E> GridOf<T, Idx, N, B, E, F, S, A>
where
    Idx: Integer,
{
    /// The policy told what changes in the grid.
    pub fn policy(&self) -> &E {
        &self.policy
    }
    pub fn policy_mut(&mut self) -> &mut E {
        &mut self.policy
    }
    /// The same grid, with another policy told what changes in it.
    pub fn with_policy<E2>(self, policy: E2) -> GridOf<T, Idx, N, B, E2, F, S, A> {
        GridOf {
            size: self.size,
            values: self.values,
            marker: PhantomData,
            policy,
        }
    }

    /// The same grid with another formatting `F2`. Free: the markers are not stored.
    pub fn with_fmt<F2>(self) -> GridOf<T, Idx, N, B, E, F2, S, A> {
        GridOf {
            size: self.size,
            values: self.values,
            marker: PhantomData,
            policy: self.policy,
        }
    }

    /// The same grid with another encoding `S2`. Free: the markers are not stored.
    pub fn with_serde<S2>(self) -> GridOf<T, Idx, N, B, E, F, S2, A> {
        GridOf {
            size: self.size,
            values: self.values,
            marker: PhantomData,
            policy: self.policy,
        }
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> IGrid<T, Idx, N> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
{
    type WithType<U> = GridOf<U, Idx, N, B, E, F, S, A>;
    type Allocator = A;
    type Bijection = B;

    fn allocator(&self) -> &A {
        self.values.allocator()
    }

    fn values(&self) -> &[T] {
        &self.values
    }
    /// The change can be anywhere: the policy is told everything changed.
    fn values_mut(&mut self) -> &mut [T] {
        self.policy.changed_all();
        &mut self.values
    }

    fn into_size_and_values(self) -> (Vector<Idx, N>, Vec<T, A>) {
        (self.size, self.values)
    }
    unsafe fn from_vec_unchecked<P>(size: P, values: Vec<T, A>) -> Self
    where
        P: Into<Vector<Idx, N>>,
    {
        let size = size.into();
        debug_assert_eq!(size.area_usize_checked(), Some(values.len()));
        Self {
            size,
            values,
            marker: PhantomData,
            policy: E::default(),
        }
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> GetPosition<Idx, N> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
{
    #[inline(always)]
    fn pos(&self) -> Vector<Idx, N> {
        zero()
    }
}
impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> GetSize<Idx, N> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
{
    #[inline(always)]
    fn size(&self) -> Vector<Idx, N> {
        self.size
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> CollectionBijective for GridOf<T, Idx, N, B, E, F, S, A> where Idx: Integer {}
impl<T, Idx: Integer, const N: usize, B, F, S, A: Allocator + Clone, E> Collection<T> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
{
    type Ref<'a>
        = &'a T
    where
        Self: 'a,
        T: 'a;
}
impl<T, Idx: Integer, const N: usize, B, F, S, A: Allocator + Clone, E> CollectionMut<T> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
{
    type RefMut<'a>
        = &'a mut T
    where
        Self: 'a,
        T: 'a;
}

impl<P, T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> CollectionIndex<P> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    P: Into<Vector<Idx, N>>,
{
    type Output = <Self as Index<Vector<Idx, N>>>::Output;
    type Ref<'a>
        = &'a Self::Output
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<P, T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> Get<P> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    P: Into<Vector<Idx, N>>,
{
    #[inline(always)]
    fn get<'a>(&'a self, pos: P) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.position_to_index(pos.into()).map(|idx| unsafe { self.values().get_unchecked(idx) })
    }
    #[inline(always)]
    #[track_caller]
    unsafe fn get_unchecked<'a>(&'a self, pos: P) -> Self::Ref<'a>
    where
        Self::Output: 'a,
    {
        unsafe {
            let idx = self.position_to_index_unchecked(pos.into());
            self.values().get_unchecked(idx)
        }
    }
}
impl<P, T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> TryGet<P> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    P: Into<Vector<Idx, N>>,
{
    type Error = IndexOutOfBounds<Vector<Idx, N>, Vector<Idx, N>>;

    fn try_get<'a>(&'a self, index: P) -> Result<Self::Ref<'a>, Self::Error>
    where
        Self::Output: 'a,
    {
        let i = index.into();
        self.get(i).ok_or_else(|| IndexOutOfBounds::new(i, self.size()))
    }
}

impl<P, T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> TryGetMut<P> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    P: Into<Vector<Idx, N>>,
{
    fn try_get_mut<'a>(&'a mut self, index: P) -> Result<Self::RefMut<'a>, Self::Error>
    where
        Self::OutputMut: 'a,
    {
        let i = index.into();
        let size = self.size();
        self.get_mut(i).ok_or_else(|| IndexOutOfBounds::new(i, size))
    }
}
impl<P, T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> CollectionIndexMut<P> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    P: Into<Vector<Idx, N>>,
{
    type OutputMut = Self::Output;
    type RefMut<'a>
        = &'a mut Self::Output
    where
        Self: 'a,
        Self::OutputMut: 'a;
}
impl<P, T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> GetMut<P> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    P: Into<Vector<Idx, N>>,
{
    #[inline(always)]
    fn get_mut<'a>(&'a mut self, pos: P) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        let pos = pos.into();
        let index = self.position_to_index(pos)?;
        self.policy.edited(pos, &RectOf::new(pos, Vector::ONE));
        Some(unsafe { self.values.get_unchecked_mut(index) })
    }
    #[track_caller]
    #[inline(always)]
    unsafe fn get_unchecked_mut<'a>(&'a mut self, pos: P) -> Self::RefMut<'a>
    where
        Self::OutputMut: 'a,
    {
        unsafe {
            let pos = pos.into();
            let idx = self.position_to_index_unchecked(pos);
            self.policy.edited(pos, &RectOf::new(pos, Vector::ONE));
            self.values.get_unchecked_mut(idx)
        }
    }
}

impl<P, T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> GetManyMut<P> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    P: Into<Vector<Idx, N>>,
{
    #[inline(always)]
    fn try_get_many_mut<'a, const N2: usize>(&'a mut self, indices: [P; N2]) -> Result<[Self::RefMut<'a>; N2], ManyMutError>
    where
        Self::OutputMut: 'a,
    {
        // Use try_map https://doc.rust-lang.org/std/primitive.array.html#method.try_map when #stabilized
        let positions = indices.map(Into::into);
        let indices = positions.map(|pos| self.position_to_index(pos));
        if indices.any(|x| x.is_none()) {
            Err(ManyMutError::IndexOutOfBounds)
        } else {
            let values = self.values.as_mut_slice().try_get_many_mut(indices.map(|idx| idx.unwrap()))?;
            for pos in positions {
                self.policy.edited(pos, &RectOf::new(pos, Vector::ONE));
            }
            Ok(values)
        }
    }

    fn get_many_mut<'a, const N2: usize>(&'a mut self, indices: [P; N2]) -> Option<[Self::RefMut<'a>; N2]>
    where
        Self::OutputMut: 'a,
    {
        // Use try_map https://doc.rust-lang.org/std/primitive.array.html#method.try_map when #stabilized
        let positions = indices.map(Into::into);
        let indices = positions.map(|pos| self.position_to_index(pos));
        if indices.any(|x| x.is_none()) {
            None
        } else {
            let values = self.values.as_mut_slice().get_many_mut(indices.map(|idx| idx.unwrap()))?;
            for pos in positions {
                self.policy.edited(pos, &RectOf::new(pos, Vector::ONE));
            }
            Some(values)
        }
    }
}

impl<P, T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> Index<P> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    P: Into<Vector<Idx, N>>,
{
    type Output = T;
    #[inline(always)]
    fn index(&self, index: P) -> &Self::Output {
        self.get_or_panic(index)
    }
}
impl<P, T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> IndexMut<P> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    P: Into<Vector<Idx, N>>,
{
    #[inline(always)]
    fn index_mut(&mut self, index: P) -> &mut Self::Output {
        self.get_mut_or_panic(index)
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> Length for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
{
    #[inline(always)]
    fn len(&self) -> usize {
        self.values.len()
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    T: Clone,
{
    /// Only keeps the cells inside `rect`, moved so `rect` starts at zero: the policy is told everything changed.
    ///
    /// # Safety
    /// `rect` must be inside the grid.
    unsafe fn keep_rect_unchecked(&mut self, rect: RectOf<Idx, N>) {
        if rect != self.rect() {
            let mut kept: Self = unsafe { GridView::from_rect_unchecked(self, rect) }.to_grid();
            // The policy stays the one of this grid.
            core::mem::swap(&mut kept.policy, &mut self.policy);
            *self = kept;
            self.policy.changed_all();
        }
    }
}

/// The grid always starts at zero: keeps the cells from `pos` to the end (they move to zero).
/// Can only shrink the grid: returns `false` (and does nothing) if `pos` is outside the grid.
impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> SetPosition<Idx, N> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    T: Clone,
{
    fn set_pos(&mut self, pos: Vector<Idx, N>) -> bool {
        self.set_rect(RectOf::new(pos, self.size - pos))
    }
}
/// Keeps the cells from zero to `size`.
/// Can only shrink the grid: returns `false` (and does nothing) if `size` is bigger.
impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> SetSize<Idx, N> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    T: Clone,
{
    fn set_size(&mut self, size: Vector<Idx, N>) -> bool {
        self.set_rect(RectOf::new(zero(), size))
    }
}
/// Keeps the cells inside `rect`, moved so `rect` starts at zero.
/// Can only shrink the grid: returns `false` (and does nothing) if `rect` goes outside the grid.
impl<T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> SetRectangle<Idx, N> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    T: Clone,
{
    fn set_rect(&mut self, rect: RectOf<Idx, N>) -> bool {
        if !self.rect().is_rect_inside(rect) {
            return false;
        }
        unsafe { self.keep_rect_unchecked(rect) };
        true
    }
    unsafe fn set_rect_unchecked(&mut self, rect: RectOf<Idx, N>) {
        unsafe { self.keep_rect_unchecked(rect) }
    }
}

#[cfg(test)]
mod grid_test {
    use super::*;

    #[test]
    fn the_parallel_maps_give_the_regular_ones() {
        let a = Grid2::from_fn(vec2i(30, 20), |p| p.x + 100 * p.y);
        let b = Grid2::from_fn(vec2i(30, 20), |p| p.x * p.y);

        assert_eq!(ParMap::par_map(a.clone(), |v| v + 1), Map::map(a.clone(), |v| v + 1));
        assert_eq!(a.clone().par_map_into(|v| v as f32), a.clone().map_into(|v| v as f32));
        assert_eq!((&a).par_map_into(|v| v * 2), (&a).map_into(|v| v * 2));
        assert_eq!(a.clone().par_map_with(b.clone(), |x, y| x + y), a.clone().map_with(b.clone(), |x, y| x + y));
        assert_eq!(a.clone().par_map_with_into(b.clone(), |x, y| x * y), a.clone().map_with_into(b.clone(), |x, y| x * y));
    }

    #[test]
    fn the_parallel_zip_of_different_sizes_keeps_the_intersection() {
        let a = Grid2::from_fn(vec2i(30, 20), |p| p.x + 100 * p.y);
        let c = Grid2::from_fn(vec2i(10, 25), |p| p.x - p.y);

        let par = Grid2::par_map_zip_into([a.clone(), c.clone()], |[x, y]| x + y);
        assert_eq!(par.size(), vec2i(10, 20));
        assert_eq!(par, Grid2::map_zip_into([a.clone(), c.clone()], |[x, y]| x + y));
        assert_eq!(par[vec2i(3, 4)], (3 + 400) + (3 - 4));
    }

    #[test]
    fn index_order() {
        use super::*;
        //let x = Grid::<char>::new(vec2i(2, 4));
        let size = vec2i(2, 3);

        let grid = Grid2::from_fn(size, |p| p.x + 10 * p.y);

        /*
        dbg!(&grid);
        for y in (0..size.y).rev()
        {
            for x in 0..size.x
            {
                print!("{:2} ", grid[vec2i(x, y)]);
            }
            println!()
        }
        */

        let mut indice = 0;
        assert_eq!(grid.values()[indice], grid[vec2i(0, 0)]);
        assert_eq!(grid.values()[indice], 0);

        indice += 1;
        assert_eq!(grid.values()[indice], grid[vec2i(1, 0)]);
        assert_eq!(grid.values()[indice], 1);

        indice += 1;
        assert_eq!(grid.values()[indice], grid[vec2i(0, 1)]);
        assert_eq!(grid.values()[indice], 10);

        indice += 1;
        assert_eq!(grid.values()[indice], grid[vec2i(1, 1)]);
        assert_eq!(grid.values()[indice], 11);

        indice += 1;
        assert_eq!(grid.values()[indice], grid[vec2i(0, 2)]);
        assert_eq!(grid.values()[indice], 20);

        indice += 1;
        assert_eq!(grid.values()[indice], grid[vec2i(1, 2)]);
        assert_eq!(grid.values()[indice], 21);
    }

    #[test]
    fn out_of_range() {
        use super::*;
        let grid = Grid2::from_fn(vec2i(2, 3), |_| 42);

        assert_eq!(grid.get(vec2i(0, 0)), Some(&42));
        assert_eq!(grid.get(vec2i(-1, 0)), None);
        assert_eq!(grid.get(vec2i(1, 0)), Some(&42));
        assert_eq!(grid.get(vec2i(2, 0)), None);

        assert_eq!(grid.get(vec2i(0, 0)), Some(&42));
        assert_eq!(grid.get(vec2i(0, -1)), None);
        assert_eq!(grid.get(vec2i(0, 2)), Some(&42));
        assert_eq!(grid.get(vec2i(0, 3)), None);
    }

    #[test]
    fn slice_cmp() {
        use super::*;

        let size = vec2i(2, 3);
        let grid = Grid2::from_fn(size, |p| p.x + 10 * p.y);

        assert_eq!(grid.size(), grid.view().size());

        let subgrid = grid.view().subgrid(size.to_rect());

        assert_eq!(grid, subgrid);

        let smaller_size = vec2i(1, 2);
        let smaller_grid = Grid2::from_fn(smaller_size, |p| p.x + 10 * p.y);
        let smaller_grid_from_bigger_grid = grid.view().subgrid(smaller_size.to_rect());
        assert_eq!(smaller_grid, smaller_grid_from_bigger_grid);

        let top_right_grid_size = vec2i(1, 2);
        let offset = Vector2::ONE;
        let top_right_grid = Grid2::from_fn(smaller_size, |p| {
            let p = p + offset;
            p.x + 10 * p.y
        });

        assert_eq!(top_right_grid, grid.view().subgrid(top_right_grid_size.to_rect().moved_by(offset)));
    }

    #[test]
    fn subslice() {
        use super::*;

        let size = vec2i(2, 3);

        let mut grid1 = Grid2::from_fn(size, |p| p.x + 10 * p.y);
        let mut grid2 = Grid2::from_fn(size, |p| p.x + 10 * p.y);

        assert_eq!(grid1, grid2);
        assert_eq!(grid1.view(), grid2.view());
        assert_eq!(grid1.view_mut(), grid2.view_mut());

        grid2[vec2i(1, 0)] = 42;

        assert_ne!(grid1, grid2);
        assert_ne!(grid1.view(), grid2.view());
        assert_ne!(grid1.view_mut(), grid2.view_mut());

        let rect = rect2i(0, 0, 1, size.y);
        let (mut v1, mut v2) = (grid1.view(), grid2.view());
        v1.crop(rect);
        v2.crop(rect);
        assert_eq!(v1, v2);
        let (mut v1, mut v2) = (grid1.view_mut(), grid2.view_mut());
        v1.crop(rect);
        v2.crop(rect);
        assert_eq!(v1, v2);
        assert_eq!(grid1.view_mut().subview(rect), grid2.view_mut().subview(rect));
    }

    #[test]
    fn update_from_views_at_different_places() {
        let source = Grid2::from_fn(vec2i(4, 4), |p| p.x + 10 * p.y);
        let mut grid = Grid2::new_uniform(vec2i(4, 4), -1);
        // The 2x2 at (2, 1) of the source, copied at (0, 2)
        let from = source.view().subview(rect2i(2, 1, 2, 2)).unwrap();
        GridViewMut::from_rect(&mut grid, rect2i(0, 2, 2, 2)).unwrap().update_from(&from).unwrap();
        assert_eq!(grid[vec2i(0, 2)], 12);
        assert_eq!(grid[vec2i(1, 3)], 23);
        assert_eq!(grid[vec2i(2, 2)], -1);
        assert!(grid.view_mut().update_from(&from).is_err());
    }

    #[test]
    fn crop_grid_and_views() {
        let grid = Grid2::from_fn(vec2i(4, 4), |p| p.x + 10 * p.y);

        let mut cropped = grid.clone();
        cropped.crop(rect2i(1, 1, 2, 2));
        assert_eq!(cropped, Grid2::from_fn(vec2i(2, 2), |p| (p.x + 1) + 10 * (p.y + 1)));

        // Relative to the view, clipped to the grid.
        let mut view = grid.view();
        view.crop(rect2i(1, 1, 10, 10));
        assert_eq!(view.size(), vec2i(3, 3));
        view.crop(rect2i(1, 0, 1, 1));
        assert_eq!(view.to_grid(), Grid2::from_fn(vec2i(1, 1), |_| 12));

        assert!(grid.view().try_crop(rect2i(3, 3, 2, 2)).is_err());

        let mut grid = grid;
        let mut view = grid.view_mut();
        view.crop_or_panic(rect2i(2, 2, 2, 2));
        assert!(!view.set_pos(vec2i(1, 1))); // would go half outside: refused
        assert!(!view.move_by(vec2i(-10, -10)));
        assert_eq!(view.size(), vec2i(2, 2));
        assert!(view.set_pos(vec2i(-1, -1))); // now at (1, 1) in the grid
        assert!(view.set_size(vec2i(3, 3)));
        let view = view.with_pos(vec2i(1, 0)); // would go outside: silently ignored
        assert_eq!(view.size(), vec2i(3, 3));

        // set_rect / set_size refuse to go outside the grid.
        let mut view = grid.view_mut();
        assert!(view.set_rect(rect2i(1, 1, 2, 2)));
        assert!(!view.set_size(vec2i(4, 4)));
        assert_eq!(view.size(), vec2i(2, 2));
        assert!(view.set_size(vec2i(3, 3)));

        let mut small = grid.clone();
        assert!(!small.set_size(vec2i(5, 5)));
        assert!(small.set_rect(rect2i(1, 2, 2, 2)));
        assert_eq!(small, Grid2::from_fn(vec2i(2, 2), |p| (p.x + 1) + 10 * (p.y + 2)));

        let mut from = grid.clone();
        assert!(!from.set_pos(vec2i(5, 0)));
        assert!(from.set_pos(vec2i(3, 1)));
        assert_eq!(from, Grid2::from_fn(vec2i(1, 3), |p| (p.x + 3) + 10 * (p.y + 1)));
    }

    #[test]
    fn map_zip_uses_the_min_size() {
        let a = Grid2::from_fn(vec2i(3, 2), |p| p.x + 10 * p.y);
        let b = Grid2::from_fn(vec2i(2, 4), |p| 100 * (p.x + 10 * p.y));
        let sum = a.clone().map_with(b.clone(), |a, b| a + b);
        assert_eq!(sum.size(), vec2i(2, 2));
        for pos in sum.size().iter_index() {
            assert_eq!(sum[pos], a[pos] + b[pos]);
        }

        let flipped = a.clone().with_bijection::<RowMajorYDown>();
        let other = b.clone().with_bijection::<RowMajorYDown>();
        let sum2 = flipped.map_with(other, |a, b| a + b);
        assert_eq!(sum2.with_bijection::<RowMajor>(), sum);
    }

    #[test]
    fn with_bijection_keeps_every_value_at_its_position() {
        let size = vec2i(3, 4);
        let grid = Grid2::from_fn(size, |p| p.x + 10 * p.y);
        let flipped = grid.clone().with_bijection::<RowMajorYDown>();

        for pos in size.iter_index() {
            assert_eq!(grid[pos], flipped[pos]);
        }
        // The top row is stored first.
        assert_eq!(&flipped.values()[0..3], &[30, 31, 32]);
        assert_eq!(flipped.with_bijection::<RowMajor>(), grid);
    }

    #[test]
    fn from_fn_follows_the_bijection() {
        let size = vec2i(3, 4);
        let grid = GridOf::<int, int, 2, RowMajorYDown>::from_fn(size, |p| p.x + 10 * p.y);
        for pos in size.iter_index() {
            assert_eq!(grid[pos], pos.x + 10 * pos.y);
        }
        assert_eq!(&grid.values()[0..3], &[30, 31, 32]);
    }
}
