use super::*;

/// A collection with a bijection applied to its keys: the value at `source` is the value of the wrapped collection at `B::to_target(&ctx, source)`.
///
/// - `C`: the wrapped collection (a `Vec`...).
/// - `B`: the bijection, a zero sized [`BijectionFn`] marker from the keys of this collection (`B::Source`) to the keys of `C` (`B::Target`).
/// - `Ctx`: the context of the bijection, like the size of a grid. `()` when the bijection doesn't need one.
///
/// Can be used for N-dimensional grids, with a finite or infinite size.
///
/// ```
/// use hexga_math::prelude::*;
/// use hexga_math::bijection::*;
///
/// // The keys are reversed: the key `0` is the last value.
/// struct Reverse3;
/// unsafe impl BijectionFn<()> for Reverse3 {
///     type Source = usize;
///     type Target = usize;
///     fn to_target(_: &(), src: usize) -> Option<usize> { (src < 3).then(|| 2 - src) }
///     fn to_source(_: &(), target: usize) -> Option<usize> { Self::to_target(&(), target) }
/// }
///
/// let reversed = BijectiveCollection::<_, Reverse3>::from_values(vec!['a', 'b', 'c']);
/// assert_eq!(reversed[0usize], 'c');
/// assert_eq!(reversed[2usize], 'a');
/// assert_eq!(reversed.iter().collect::<Vec<_>>(), [(2, &'a'), (1, &'b'), (0, &'c')]);
/// ```
pub struct BijectiveCollection<C, B, Ctx = ()> {
    values: C,
    ctx: Ctx,
    marker: PhantomData<B>,
}

impl<C, B, Ctx> BijectiveCollection<C, B, Ctx> {
    pub const fn new(values: C, ctx: Ctx) -> Self {
        Self {
            values,
            ctx,
            marker: PhantomData,
        }
    }
    pub fn from_values(values: C) -> Self
    where
        Ctx: Default,
    {
        Self::new(values, Ctx::default())
    }

    /// The wrapped collection, in the order of its own keys (the targets of the bijection).
    pub fn values(&self) -> &C {
        &self.values
    }
    pub fn values_mut(&mut self) -> &mut C {
        &mut self.values
    }
    pub fn ctx(&self) -> &Ctx {
        &self.ctx
    }
    pub fn into_values(self) -> C {
        self.values
    }
    pub fn into_parts(self) -> (C, Ctx) {
        (self.values, self.ctx)
    }

    /// The key of the wrapped collection for `source`. `None` when the bijection doesn't map it.
    pub fn to_target(&self, source: B::Source) -> Option<B::Target>
    where
        B: BijectionFn<Ctx>,
    {
        B::to_target(&self.ctx, source)
    }
    /// The key of this collection for `target`, a key of the wrapped collection.
    pub fn to_source(&self, target: B::Target) -> Option<B::Source>
    where
        B: BijectionFn<Ctx>,
    {
        B::to_source(&self.ctx, target)
    }
}

impl<C, B, Ctx> Default for BijectiveCollection<C, B, Ctx>
where
    C: Default,
    Ctx: Default,
{
    fn default() -> Self {
        Self::new(C::default(), Ctx::default())
    }
}

// Manual impls: the bijection marker must not require anything.
impl<C, B, Ctx> Clone for BijectiveCollection<C, B, Ctx>
where
    C: Clone,
    Ctx: Clone,
{
    fn clone(&self) -> Self {
        Self::new(self.values.clone(), self.ctx.clone())
    }
}
impl<C, B, Ctx> Copy for BijectiveCollection<C, B, Ctx>
where
    C: Copy,
    Ctx: Copy,
{
}
impl<C, B, Ctx> PartialEq for BijectiveCollection<C, B, Ctx>
where
    C: PartialEq,
    Ctx: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.values == other.values && self.ctx == other.ctx
    }
}
impl<C, B, Ctx> Eq for BijectiveCollection<C, B, Ctx>
where
    C: Eq,
    Ctx: Eq,
{
}
impl<C, B, Ctx> Hash for BijectiveCollection<C, B, Ctx>
where
    C: Hash,
    Ctx: Hash,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.values.hash(state);
        self.ctx.hash(state);
    }
}
impl<C, B, Ctx> fmt::Debug for BijectiveCollection<C, B, Ctx>
where
    C: fmt::Debug,
    Ctx: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BijectiveCollection").field("values", &self.values).field("ctx", &self.ctx).finish()
    }
}

impl<C, B, Ctx> Length for BijectiveCollection<C, B, Ctx>
where
    C: Length,
{
    #[inline(always)]
    fn len(&self) -> usize {
        self.values.len()
    }
}
impl<C, B, Ctx> Clear for BijectiveCollection<C, B, Ctx>
where
    C: Clear,
{
    fn clear(&mut self) {
        self.values.clear()
    }
}
impl<C, B, Ctx> CollectionBijective for BijectiveCollection<C, B, Ctx> where C: CollectionBijective {}

impl<Output: ?Sized, C, B, Ctx> Collection<Output> for BijectiveCollection<C, B, Ctx>
where
    C: Collection<Output>,
{
    type Ref<'a>
        = C::Ref<'a>
    where
        Self: 'a,
        Output: 'a;
}
impl<Output: ?Sized, C, B, Ctx> CollectionMut<Output> for BijectiveCollection<C, B, Ctx>
where
    C: CollectionMut<Output>,
{
    type RefMut<'a>
        = C::RefMut<'a>
    where
        Self: 'a,
        Output: 'a;
}

impl<I, C, B, Ctx> CollectionIndex<I> for BijectiveCollection<C, B, Ctx>
where
    B: BijectionFn<Ctx>,
    C: CollectionIndex<B::Target>,
    I: Into<B::Source>,
{
    type Output = C::Output;
    type Ref<'a>
        = C::Ref<'a>
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<I, C, B, Ctx> CollectionIndexMut<I> for BijectiveCollection<C, B, Ctx>
where
    B: BijectionFn<Ctx>,
    C: CollectionIndexMut<B::Target>,
    I: Into<B::Source>,
{
    type OutputMut = C::OutputMut;
    type RefMut<'a>
        = C::RefMut<'a>
    where
        Self: 'a,
        Self::OutputMut: 'a;
}

impl<I, C, B, Ctx> Get<I> for BijectiveCollection<C, B, Ctx>
where
    B: BijectionFn<Ctx>,
    C: Get<B::Target>,
    I: Into<B::Source>,
{
    #[inline(always)]
    fn get<'a>(&'a self, index: I) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.values.get(B::to_target(&self.ctx, index.into())?)
    }

    #[inline(always)]
    #[track_caller]
    unsafe fn get_unchecked<'a>(&'a self, index: I) -> Self::Ref<'a>
    where
        Self::Output: 'a,
    {
        unsafe { self.values.get_unchecked(B::to_target_unchecked(&self.ctx, index.into())) }
    }
}

impl<I, C, B, Ctx> GetMut<I> for BijectiveCollection<C, B, Ctx>
where
    B: BijectionFn<Ctx>,
    C: GetMut<B::Target>,
    I: Into<B::Source>,
{
    #[inline(always)]
    fn get_mut<'a>(&'a mut self, index: I) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        let target = B::to_target(&self.ctx, index.into())?;
        self.values.get_mut(target)
    }

    #[inline(always)]
    #[track_caller]
    unsafe fn get_unchecked_mut<'a>(&'a mut self, index: I) -> Self::RefMut<'a>
    where
        Self::OutputMut: 'a,
    {
        let target = unsafe { B::to_target_unchecked(&self.ctx, index.into()) };
        unsafe { self.values.get_unchecked_mut(target) }
    }
}

impl<I, C, B, Ctx> Index<I> for BijectiveCollection<C, B, Ctx>
where
    B: BijectionFn<Ctx>,
    C: Index<B::Target>,
    I: Into<B::Source>,
{
    type Output = C::Output;
    #[inline(always)]
    #[track_caller]
    fn index(&self, index: I) -> &Self::Output {
        &self.values[B::to_target(&self.ctx, index.into()).expect("invalid index")]
    }
}
impl<I, C, B, Ctx> IndexMut<I> for BijectiveCollection<C, B, Ctx>
where
    B: BijectionFn<Ctx>,
    C: IndexMut<B::Target>,
    I: Into<B::Source>,
{
    #[inline(always)]
    #[track_caller]
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        let target = B::to_target(&self.ctx, index.into()).expect("invalid index");
        &mut self.values[target]
    }
}

/// A `Vec` that grows when a value is set at a key past its end, like an infinite grid.
impl<T, A: Allocator, B, Ctx> BijectiveCollection<Vec<T, A>, B, Ctx>
where
    B: BijectionFn<Ctx, Target = usize>,
{
    /// The value at `source`, growing the vector when needed: the new places are filled with `fill`.
    ///
    /// `None` when the bijection doesn't map `source`.
    pub fn get_mut_or_grow_with<F>(&mut self, source: impl Into<B::Source>, fill: F) -> Option<&mut T>
    where
        F: FnMut() -> T,
    {
        let index = B::to_target(&self.ctx, source.into())?;
        if index >= self.values.len() {
            self.values.resize_with(index + 1, fill);
        }
        Some(&mut self.values[index])
    }

    /// The value at `source`, growing the vector with default values when needed.
    ///
    /// `None` when the bijection doesn't map `source`.
    pub fn get_mut_or_grow(&mut self, source: impl Into<B::Source>) -> Option<&mut T>
    where
        T: Default,
    {
        self.get_mut_or_grow_with(source, T::default)
    }
}

/// Grows the vector with default values when needed.
///
/// Returns the previous value when it was stored (a default value filling the vector counts as stored).
///
/// # Panics
///
/// When the bijection doesn't map the key.
impl<I, T, A: Allocator, B, Ctx> Insert<I, T> for BijectiveCollection<Vec<T, A>, B, Ctx>
where
    B: BijectionFn<Ctx, Target = usize>,
    I: Into<B::Source>,
    T: Default,
{
    #[track_caller]
    fn insert(&mut self, key: I, value: T) -> Option<T> {
        let index = B::to_target(&self.ctx, key.into()).expect("the bijection doesn't map this key");
        if index < self.values.len() {
            Some(std::mem::replace(&mut self.values[index], value))
        } else {
            self.values.resize_with(index, T::default);
            self.values.push(value);
            None
        }
    }
}


impl<C, B, Ctx> BijectiveCollection<C, B, Ctx>
where
    B: BijectionFn<Ctx, Target = usize>,
{
    /// The values with their key, in the order of the wrapped collection.
    pub fn iter<'a>(&'a self) -> Iter<'a, <&'a C as IntoIterator>::IntoIter, B, Ctx>
    where
        &'a C: IntoIterator,
    {
        self.into_iter()
    }
    /// The values with their key, in the order of the wrapped collection.
    pub fn iter_mut<'a>(&'a mut self) -> Iter<'a, <&'a mut C as IntoIterator>::IntoIter, B, Ctx>
    where
        &'a mut C: IntoIterator,
    {
        self.into_iter()
    }
}

/// Iterates the values of a [`BijectiveCollection`] with their key, `(B::Source, value)`, borrowing the context.
///
/// The `i`-th value of the wrapped collection has the key `B::to_source(ctx, i)`.
pub struct Iter<'a, It, B, Ctx> {
    it: It,
    ctx: &'a Ctx,
    index: usize,
    marker: PhantomData<B>,
}

/// Iterates the values of a [`BijectiveCollection`] with their key, `(B::Source, value)`, owning the context.
pub struct IntoIter<It, B, Ctx> {
    it: It,
    ctx: Ctx,
    index: usize,
    marker: PhantomData<B>,
}

/// The key of the `index`-th value of the wrapped collection.
#[track_caller]
fn source_of<B, Ctx>(ctx: &Ctx, index: usize) -> B::Source
where
    B: BijectionFn<Ctx, Target = usize>,
{
    B::to_source(ctx, index).expect("the wrapped collection has more values than the bijection maps")
}

macro_rules! impl_bijection_iter {
    ($name:ident $(<$lt:lifetime>)?) => {
        impl<$($lt,)? It, B, Ctx> Iterator for $name<$($lt,)? It, B, Ctx>
        where
            It: Iterator,
            B: BijectionFn<Ctx, Target = usize>,
        {
            type Item = (B::Source, It::Item);

            fn next(&mut self) -> Option<Self::Item> {
                let value = self.it.next()?;
                let source = source_of::<B, Ctx>(&self.ctx, self.index);
                self.index += 1;
                Some((source, value))
            }
            fn size_hint(&self) -> (usize, Option<usize>) {
                self.it.size_hint()
            }
        }

        impl<$($lt,)? It, B, Ctx> DoubleEndedIterator for $name<$($lt,)? It, B, Ctx>
        where
            It: DoubleEndedIterator + ExactSizeIterator,
            B: BijectionFn<Ctx, Target = usize>,
        {
            fn next_back(&mut self) -> Option<Self::Item> {
                let value = self.it.next_back()?;
                // The values left are before this one.
                let source = source_of::<B, Ctx>(&self.ctx, self.index + self.it.len());
                Some((source, value))
            }
        }

        impl<$($lt,)? It, B, Ctx> ExactSizeIterator for $name<$($lt,)? It, B, Ctx>
        where
            It: ExactSizeIterator,
            B: BijectionFn<Ctx, Target = usize>,
        {
        }
        impl<$($lt,)? It, B, Ctx> FusedIterator for $name<$($lt,)? It, B, Ctx>
        where
            It: FusedIterator,
            B: BijectionFn<Ctx, Target = usize>,
        {
        }

        impl<$($lt,)? It, B, Ctx> fmt::Debug for $name<$($lt,)? It, B, Ctx>
        where
            It: fmt::Debug,
            Ctx: fmt::Debug,
        {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.debug_struct(stringify!($name)).field("it", &self.it).field("ctx", &self.ctx).field("index", &self.index).finish()
            }
        }
    };
}
impl_bijection_iter!(Iter<'a>);
impl_bijection_iter!(IntoIter);

impl<'a, It, B, Ctx> Clone for Iter<'a, It, B, Ctx>
where
    It: Clone,
{
    fn clone(&self) -> Self {
        Self {
            it: self.it.clone(),
            ctx: self.ctx,
            index: self.index,
            marker: PhantomData,
        }
    }
}
impl<It, B, Ctx> Clone for IntoIter<It, B, Ctx>
where
    It: Clone,
    Ctx: Clone,
{
    fn clone(&self) -> Self {
        Self {
            it: self.it.clone(),
            ctx: self.ctx.clone(),
            index: self.index,
            marker: PhantomData,
        }
    }
}

impl<C, B, Ctx> IntoIterator for BijectiveCollection<C, B, Ctx>
where
    C: IntoIterator,
    B: BijectionFn<Ctx, Target = usize>,
{
    type Item = (B::Source, C::Item);
    type IntoIter = IntoIter<C::IntoIter, B, Ctx>;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter {
            it: self.values.into_iter(),
            ctx: self.ctx,
            index: 0,
            marker: PhantomData,
        }
    }
}
impl<'a, C, B, Ctx> IntoIterator for &'a BijectiveCollection<C, B, Ctx>
where
    &'a C: IntoIterator,
    B: BijectionFn<Ctx, Target = usize>,
{
    type Item = (B::Source, <&'a C as IntoIterator>::Item);
    type IntoIter = Iter<'a, <&'a C as IntoIterator>::IntoIter, B, Ctx>;

    fn into_iter(self) -> Self::IntoIter {
        Iter {
            it: (&self.values).into_iter(),
            ctx: &self.ctx,
            index: 0,
            marker: PhantomData,
        }
    }
}
impl<'a, C, B, Ctx> IntoIterator for &'a mut BijectiveCollection<C, B, Ctx>
where
    &'a mut C: IntoIterator,
    B: BijectionFn<Ctx, Target = usize>,
{
    type Item = (B::Source, <&'a mut C as IntoIterator>::Item);
    type IntoIter = Iter<'a, <&'a mut C as IntoIterator>::IntoIter, B, Ctx>;

    fn into_iter(self) -> Self::IntoIter {
        Iter {
            it: (&mut self.values).into_iter(),
            ctx: &self.ctx,
            index: 0,
            marker: PhantomData,
        }
    }
}

/// Serialized as `{ values, ctx }`: the wrapped collection in its own order, and the context.
#[cfg(feature = "serde")]
impl<C, B, Ctx> Serialize for BijectiveCollection<C, B, Ctx>
where
    C: Serialize,
    Ctx: Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("BijectiveCollection", 2)?;
        state.serialize_field("values", &self.values)?;
        state.serialize_field("ctx", &self.ctx)?;
        state.end()
    }
}

#[cfg(feature = "serde")]
impl<'de, C, B, Ctx> Deserialize<'de> for BijectiveCollection<C, B, Ctx>
where
    C: Deserialize<'de>,
    Ctx: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(rename = "BijectiveCollection")]
        struct Raw<C, Ctx> {
            values: C,
            ctx: Ctx,
        }
        let Raw { values, ctx } = Raw::deserialize(deserializer)?;
        Ok(Self::new(values, ctx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `0, -1, 1, -2, 2...` to the indices `0, 1, 2, 3, 4...`.
    struct ZigZag;
    unsafe impl BijectionFn<()> for ZigZag {
        type Source = i32;
        type Target = usize;
        fn to_target(_: &(), src: i32) -> Option<usize> {
            Some(if src >= 0 { 2 * src as usize } else { 2 * (-(src as i64)) as usize - 1 })
        }
        fn to_source(_: &(), target: usize) -> Option<i32> {
            Some(if target % 2 == 0 { (target / 2) as i32 } else { -(((target + 1) / 2) as i32) })
        }
    }

    #[test]
    fn get_goes_through_the_bijection() {
        let mut values = BijectiveCollection::<_, ZigZag>::from_values(vec!['a', 'b', 'c']);
        assert_eq!(values.get(0).copied(), Some('a'));
        assert_eq!(values.get(-1).copied(), Some('b'));
        assert_eq!(values.get(1).copied(), Some('c'));
        assert_eq!(values.get(-2), None);

        *values.get_mut(-1).unwrap() = 'B';
        values[1] = 'C';
        assert_eq!(values.values(), &['a', 'B', 'C']);
        assert_eq!(values.len(), 3);
    }

    #[test]
    fn a_vec_grows_on_insert() {
        let mut values = BijectiveCollection::<Vec<u8>, ZigZag>::default();
        assert_eq!(values.insert(-2, 7), None);
        // -2 is the index 3: the indices before it are filled with the default value.
        assert_eq!(values.values(), &[0, 0, 0, 7]);
        assert_eq!(values.insert(0, 1), Some(0));
        *values.get_mut_or_grow(2).unwrap() += 5;
        assert_eq!(values.values(), &[1, 0, 0, 7, 5]);
    }

    #[test]
    fn iteration_gives_the_keys() {
        let values = BijectiveCollection::<_, ZigZag>::from_values(vec![10, 11, 12]);
        assert_eq!(values.iter().collect::<Vec<_>>(), [(0, &10), (-1, &11), (1, &12)]);
        assert_eq!(values.iter().rev().collect::<Vec<_>>(), [(1, &12), (-1, &11), (0, &10)]);
        assert_eq!(values.into_iter().map(|(key, _)| key).collect::<Vec<_>>(), [0, -1, 1]);
    }
}
