//! How an [`InfiniteGridOf`] stores its values: [`InfiniteStorage`] and [`InfiniteStore`] ([`InfiniteStoreRef`], [`InfiniteStoreMut`]).
use super::*;

/// The coordinates of an [`InfiniteGridOf`]: an integer that fits in an `i64`.
pub trait InfiniteGridIdx: Integer + CastInto<i64> + CastFrom<i64> {}
impl<Idx> InfiniteGridIdx for Idx where Idx: Integer + CastInto<i64> + CastFrom<i64> {}

/// How an [`InfiniteGridOf`] stores its values: a zero sized marker, with its [`InfiniteStore`].
///
/// The storage changes neither the behavior nor the serialization, only the performance:
///
/// - [`InfiniteStorageChunk`] (default): square chunks of cells, created when a value is stored in them.
/// - [`InfiniteStorageHashMap`]: a hash map by position.
/// - [`InfiniteStorageSpanningFromOrigin`]: one vector growing from the origin.
pub trait InfiniteStorage {
    type Store<T, Idx, const N: usize>: InfiniteStore<T, Idx, N>
    where
        Idx: InfiniteGridIdx;
}

/// The reference returned by [`Get`] on a store.
pub type StoreRef<'a, S, Idx, const N: usize> = <S as CollectionIndex<Vector<Idx, N>>>::Ref<'a>;
/// The mutable reference returned by [`GetMut`] on a store.
pub type StoreRefMut<'a, S, Idx, const N: usize> = <S as CollectionIndexMut<Vector<Idx, N>>>::RefMut<'a>;

/// Reads the values of an [`InfiniteGridOf`] by position: [`Get`] and [`Length`], plus the iteration and the queries.
pub trait InfiniteStoreRef<T, Idx, const N: usize>: Length + Get<Vector<Idx, N>, Output = T> {
    /// Every value with its position, in any order.
    type Iter<'a>: Iterator<Item = (Vector<Idx, N>, &'a T)>
    where
        Self: 'a,
        T: 'a;

    /// The reference returned by [`Get::get`] as a plain reference: the identity, since it is one.
    ///
    /// A bound `for<'a> Get<.., Ref<'a> = &'a T>` would say the same, but Rust then requires `Self: 'static`
    /// (the `where Self: 'a` of the reference type has to hold for every `'a`).
    fn to_ref<'a>(value: StoreRef<'a, Self, Idx, N>) -> &'a T
    where
        Self: 'a;

    fn iter<'a>(&'a self) -> Self::Iter<'a>
    where
        T: 'a;

    /// The values inside the rectangle (its end excluded), in any order.
    fn query<'a>(&'a self, rect: Rectangle<Idx, N>) -> impl Iterator<Item = (Vector<Idx, N>, &'a T)>
    where
        T: 'a;
}

/// Changes the values of an [`InfiniteGridOf`] by position: [`GetMut`], [`GetManyMut`], [`Insert`],
/// [`Remove`] and [`Clear`], plus the iteration and the queries.
///
/// When the store can't hold the position (only [`InfiniteStorageSpanningFromOrigin`], far from the origin),
/// [`InfiniteStoreMut::try_insert`] gives the value back in `Err`, and [`Insert::insert`] drops it and returns `None`.
pub trait InfiniteStoreMut<T, Idx, const N: usize>:
    InfiniteStoreRef<T, Idx, N> + GetManyMut<Vector<Idx, N>> + Insert<Vector<Idx, N>, T> + Remove<Vector<Idx, N>, Output = T> + Clear
{
    /// Inserts the value and returns the previous one, or gives the value back in `Err` when the store can't hold
    /// the position. Never fails by default: only a store that can't hold every position overrides it.
    fn try_insert(&mut self, pos: Vector<Idx, N>, value: T) -> Result<Option<T>, T> {
        Ok(self.insert(pos, value))
    }

    /// Every value with its position, in any order.
    type IterMut<'a>: Iterator<Item = (Vector<Idx, N>, &'a mut T)>
    where
        Self: 'a,
        T: 'a;

    /// The reference returned by [`GetMut::get_mut`] as a plain mutable reference: the identity, since it is one
    /// (see [`InfiniteStoreRef::to_ref`]).
    fn to_mut<'a>(value: StoreRefMut<'a, Self, Idx, N>) -> &'a mut T
    where
        Self: 'a;

    fn iter_mut<'a>(&'a mut self) -> Self::IterMut<'a>
    where
        T: 'a;

    /// The values inside the rectangle (its end excluded), in any order.
    fn query_mut<'a>(&'a mut self, rect: Rectangle<Idx, N>) -> impl Iterator<Item = (Vector<Idx, N>, &'a mut T)>
    where
        T: 'a;
}

/// The values of an [`InfiniteGridOf`] by position, made by an [`InfiniteStorage`]: read ([`InfiniteStoreRef`]),
/// changed ([`InfiniteStoreMut`]) and moved out with their position ([`IntoIterator`], in any order).
pub trait InfiniteStore<T, Idx, const N: usize>: InfiniteStoreMut<T, Idx, N> + IntoIterator<Item = (Vector<Idx, N>, T)> + Default {}
impl<S, T, Idx, const N: usize> InfiniteStore<T, Idx, N> for S where S: InfiniteStoreMut<T, Idx, N> + IntoIterator<Item = (Vector<Idx, N>, T)> + Default {}

/// The coordinates of a position, as `i64`.
pub(crate) fn pos_to_i64<Idx, const N: usize>(pos: Vector<Idx, N>) -> [i64; N]
where
    Idx: InfiniteGridIdx,
{
    std::array::from_fn(|axis| pos[axis].cast_into())
}

/// The position of coordinates that came from an `Idx`.
pub(crate) fn pos_from_i64<Idx, const N: usize>(coords: [i64; N]) -> Vector<Idx, N>
where
    Idx: InfiniteGridIdx,
{
    Vector::from(coords.map(Idx::cast_from))
}
