//! How an [`InfiniteGridOf`] stores its values: [`InfiniteStorage`] and [`InfiniteStore`].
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

/// The values of an [`InfiniteGridOf`] by position, made by an [`InfiniteStorage`].
pub trait InfiniteStore<T, Idx, const N: usize>: Default {
    /// The number of values.
    fn len(&self) -> usize;
    fn get(&self, pos: Vector<Idx, N>) -> Option<&T>;
    fn get_mut(&mut self, pos: Vector<Idx, N>) -> Option<&mut T>;
    /// The values at different positions: [`ManyMutError::OverlappingIndices`] when two positions are equal,
    /// [`ManyMutError::IndexOutOfBounds`] when one is empty.
    fn get_many_mut<const K: usize>(&mut self, positions: [Vector<Idx, N>; K]) -> Result<[&mut T; K], ManyMutError>;
    /// Stores the value, and returns the previous one. `Err(value)` when this position can't be stored.
    fn insert(&mut self, pos: Vector<Idx, N>, value: T) -> Result<Option<T>, T>;
    fn remove(&mut self, pos: Vector<Idx, N>) -> Option<T>;
    fn clear(&mut self);

    /// Every value with its position, in any order.
    fn iter<'a>(&'a self) -> impl Iterator<Item = (Vector<Idx, N>, &'a T)>
    where
        T: 'a;
    /// Every value with its position, in any order.
    fn iter_mut<'a>(&'a mut self) -> impl Iterator<Item = (Vector<Idx, N>, &'a mut T)>
    where
        T: 'a;
    /// Every value with its position, in any order.
    fn into_entries(self) -> impl Iterator<Item = (Vector<Idx, N>, T)>;

    /// The values inside the rectangle (its end excluded), in any order.
    fn query<'a>(&'a self, rect: Rectangle<Idx, N>) -> impl Iterator<Item = (Vector<Idx, N>, &'a T)>
    where
        T: 'a;
    /// The values inside the rectangle (its end excluded), in any order.
    fn query_mut<'a>(&'a mut self, rect: Rectangle<Idx, N>) -> impl Iterator<Item = (Vector<Idx, N>, &'a mut T)>
    where
        T: 'a;
}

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
