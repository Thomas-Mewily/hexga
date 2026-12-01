//! [`InfiniteGridOf`]: a grid without bounds.
use super::*;

/// A grid without bounds: a value can be stored at any position (negative ones included), and a position can be empty.
///
/// `S` chooses how the values are stored, a zero sized marker (see [`InfiniteStorage`]):
///
/// - [`InfiniteStorageChunk`] (default): square chunks of cells, created when a value is stored in them.
///   Good for values close to each other (a tile map...), anywhere.
/// - [`InfiniteStorageHashMap`]: a hash map by position. Good for values far from each other.
/// - [`InfiniteStorageSpanningFromOrigin`]: one vector growing from the origin. Only good for values packed around the origin.
///
/// The storage changes neither the behavior nor the serialization: a sequence of `(position, value)`, sorted by position.
///
/// ```
/// use hexga_core::prelude::*;
/// use hexga_math::prelude::*;
/// use hexga_spatial::prelude::*;
///
/// let mut world = InfiniteGrid2::<char>::new();
/// world.insert(vec2i(0, 0), '@');
/// world.insert(vec2i(-1_000_000, 42), '$');
/// assert_eq!(world.get(vec2i(-1_000_000, 42)), Some(&'$'));
/// assert_eq!(world.get(vec2i(1, 1)), None);
/// assert_eq!(world.len(), 2);
///
/// // The values inside a rectangle (its end excluded).
/// let found: Vec<_> = world.iter_rect(rect2i(-1, -1, 2, 2)).map(|cell| (cell.id, *cell.value)).collect();
/// assert_eq!(found, [(vec2i(0, 0), '@')]);
///
/// // Another storage: the same values, the same behavior.
/// let hash_map = world.clone().with_storage::<InfiniteStorageHashMap>();
/// assert_eq!(world, hash_map);
/// ```
pub struct InfiniteGridOf<T, Idx, const N: usize, S = InfiniteStorageChunk>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    store: S::Store<T, Idx, N>,
}

pub type InfiniteGrid<T, const N: usize, S = InfiniteStorageChunk> = InfiniteGridOf<T, int, N, S>;
pub type InfiniteGrid1<T> = InfiniteGrid<T, 1>;
pub type InfiniteGrid2<T> = InfiniteGrid<T, 2>;
pub type InfiniteGrid3<T> = InfiniteGrid<T, 3>;
pub type InfiniteGrid4<T> = InfiniteGrid<T, 4>;

impl<T, Idx, const N: usize, S> InfiniteGridOf<T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    pub fn new() -> Self {
        Self { store: Default::default() }
    }

    /// The value at `pos`, stored with `f` first when the position is empty.
    #[track_caller]
    pub fn get_or_insert_with<P, F>(&mut self, pos: P, f: F) -> &mut T
    where
        P: Into<Vector<Idx, N>>,
        F: FnOnce() -> T,
    {
        let pos = pos.into();
        if self.get(pos).is_none() {
            self.insert(pos, f());
        }
        self.get_mut(pos).expect("the value was just stored")
    }

    /// The same values in another storage.
    ///
    /// Panics when the storage can't hold a position (only [`InfiniteStorageSpanningFromOrigin`], far from the origin).
    #[track_caller]
    pub fn with_storage<S2>(self) -> InfiniteGridOf<T, Idx, N, S2>
    where
        S2: InfiniteStorage,
    {
        self.store.into_iter().collect()
    }
}

/// The entry of a cell of an infinite grid.
pub type InfiniteGridEntry<T, Idx, const N: usize> = SpatialEntry<Idx, Vector<Idx, N>, T, N>;

type StoreOf<T, Idx, const N: usize, S> = <S as InfiniteStorage>::Store<T, Idx, N>;

/// Every value with its position, in any order.
impl<'a, T, Idx, const N: usize, S> IntoIterator for &'a InfiniteGridOf<T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    type Item = InfiniteGridEntry<&'a T, Idx, N>;
    type IntoIter = std::iter::Map<<StoreOf<T, Idx, N, S> as InfiniteStoreRef<T, Idx, N>>::Iter<'a>, fn((Vector<Idx, N>, &'a T)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.store.iter().map(cell_entry as fn((Vector<Idx, N>, &'a T)) -> Self::Item)
    }
}
/// Every value with its position, in any order.
impl<'a, T, Idx, const N: usize, S> IntoIterator for &'a mut InfiniteGridOf<T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    type Item = InfiniteGridEntry<&'a mut T, Idx, N>;
    type IntoIter = std::iter::Map<<StoreOf<T, Idx, N, S> as InfiniteStoreMut<T, Idx, N>>::IterMut<'a>, fn((Vector<Idx, N>, &'a mut T)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.store.iter_mut().map(cell_entry as fn((Vector<Idx, N>, &'a mut T)) -> Self::Item)
    }
}
/// Every value moved out, with its position, in any order.
impl<T, Idx, const N: usize, S> IntoIterator for InfiniteGridOf<T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    type Item = InfiniteGridEntry<T, Idx, N>;
    type IntoIter = std::iter::Map<<StoreOf<T, Idx, N, S> as IntoIterator>::IntoIter, fn((Vector<Idx, N>, T)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.store.into_iter().map(cell_entry as fn((Vector<Idx, N>, T)) -> Self::Item)
    }
}

impl<T, Idx, const N: usize, S> Default for InfiniteGridOf<T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<T, Idx, const N: usize, S> Clone for InfiniteGridOf<T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
    S::Store<T, Idx, N>: Clone,
{
    fn clone(&self) -> Self {
        Self { store: self.store.clone() }
    }
}

/// The same values at the same positions, whatever the storage.
impl<T, Idx, const N: usize, S, S2> PartialEq<InfiniteGridOf<T, Idx, N, S2>> for InfiniteGridOf<T, Idx, N, S>
where
    T: PartialEq,
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
    S2: InfiniteStorage,
{
    fn eq(&self, other: &InfiniteGridOf<T, Idx, N, S2>) -> bool {
        self.store.len() == other.store.len() && self.store.iter().all(|(pos, value)| other.get(pos) == Some(value))
    }
}
impl<T, Idx, const N: usize, S> Eq for InfiniteGridOf<T, Idx, N, S>
where
    T: Eq,
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
}

/// The values by position, sorted by position.
impl<T, Idx, const N: usize, S> fmt::Debug for InfiniteGridOf<T, Idx, N, S>
where
    T: fmt::Debug,
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut entries: Vec<_> = self.store.iter().collect();
        entries.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        f.debug_map().entries(entries).finish()
    }
}

/// Panics when the storage can't hold a position (see [`Insert::insert`]).
impl<P, T, Idx, const N: usize, S> FromIterator<(P, T)> for InfiniteGridOf<T, Idx, N, S>
where
    P: Into<Vector<Idx, N>>,
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    #[track_caller]
    fn from_iter<I: IntoIterator<Item = (P, T)>>(iter: I) -> Self {
        let mut grid = Self::new();
        grid.extend(iter);
        grid
    }
}
/// Panics when the storage can't hold a position (see [`Insert::insert`]).
impl<P, T, Idx, const N: usize, S> Extend<(P, T)> for InfiniteGridOf<T, Idx, N, S>
where
    P: Into<Vector<Idx, N>>,
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    #[track_caller]
    fn extend<I: IntoIterator<Item = (P, T)>>(&mut self, iter: I) {
        for (pos, value) in iter {
            self.insert(pos, value);
        }
    }
}

impl<T, Idx, const N: usize, S> Length for InfiniteGridOf<T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    fn len(&self) -> usize {
        self.store.len()
    }
}
impl<T, Idx, const N: usize, S> Clear for InfiniteGridOf<T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    fn clear(&mut self) {
        self.store.clear();
    }
}

impl<T, Idx, const N: usize, S> Collection<T> for InfiniteGridOf<T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    type Ref<'a>
        = &'a T
    where
        Self: 'a,
        T: 'a;
}
impl<T, Idx, const N: usize, S> CollectionMut<T> for InfiniteGridOf<T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    type RefMut<'a>
        = &'a mut T
    where
        Self: 'a,
        T: 'a;
}

impl<P, T, Idx, const N: usize, S> CollectionIndex<P> for InfiniteGridOf<T, Idx, N, S>
where
    P: Into<Vector<Idx, N>>,
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    type Output = T;
    type Ref<'a>
        = &'a T
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<P, T, Idx, const N: usize, S> CollectionIndexMut<P> for InfiniteGridOf<T, Idx, N, S>
where
    P: Into<Vector<Idx, N>>,
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    type RefMut<'a>
        = &'a mut T
    where
        Self: 'a,
        Self::Output: 'a;
}

/// `None` for an empty position.
impl<P, T, Idx, const N: usize, S> Get<P> for InfiniteGridOf<T, Idx, N, S>
where
    P: Into<Vector<Idx, N>>,
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    fn get<'a>(&'a self, pos: P) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.store.get(pos.into()).map(StoreOf::<T, Idx, N, S>::to_ref)
    }
}
impl<P, T, Idx, const N: usize, S> TryGet<P> for InfiniteGridOf<T, Idx, N, S>
where
    P: Into<Vector<Idx, N>>,
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    type Error = MissingKey<Vector<Idx, N>>;

    fn try_get<'a>(&'a self, pos: P) -> Result<Self::Ref<'a>, Self::Error>
    where
        Self::Output: 'a,
    {
        let pos = pos.into();
        self.get(pos).ok_or_else(|| MissingKey::new(pos))
    }
}
impl<P, T, Idx, const N: usize, S> GetMut<P> for InfiniteGridOf<T, Idx, N, S>
where
    P: Into<Vector<Idx, N>>,
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    fn get_mut<'a>(&'a mut self, pos: P) -> Option<Self::RefMut<'a>>
    where
        Self::Output: 'a,
    {
        self.store.get_mut(pos.into()).map(StoreOf::<T, Idx, N, S>::to_mut)
    }
}
impl<P, T, Idx, const N: usize, S> TryGetMut<P> for InfiniteGridOf<T, Idx, N, S>
where
    P: Into<Vector<Idx, N>>,
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    fn try_get_mut<'a>(&'a mut self, pos: P) -> Result<Self::RefMut<'a>, Self::Error>
    where
        Self::Output: 'a,
    {
        let pos = pos.into();
        self.get_mut(pos).ok_or_else(|| MissingKey::new(pos))
    }
}
/// [`ManyMutError::IndexOutOfBounds`] for an empty position.
impl<P, T, Idx, const N: usize, S> GetManyMut<P> for InfiniteGridOf<T, Idx, N, S>
where
    P: Into<Vector<Idx, N>>,
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    fn try_get_many_mut<'a, const K: usize>(&'a mut self, positions: [P; K]) -> Result<[Self::RefMut<'a>; K], ManyMutError>
    where
        Self::Output: 'a,
    {
        self.store.try_get_many_mut(positions.map(Into::into)).map(|values| values.map(StoreOf::<T, Idx, N, S>::to_mut))
    }
}

/// Panics for an empty position.
impl<P, T, Idx, const N: usize, S> Index<P> for InfiniteGridOf<T, Idx, N, S>
where
    P: Into<Vector<Idx, N>>,
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    type Output = T;
    #[track_caller]
    fn index(&self, pos: P) -> &T {
        let pos = pos.into();
        self.get(pos).unwrap_or_else(|| panic!("no value at {pos:?}"))
    }
}
/// Panics for an empty position.
impl<P, T, Idx, const N: usize, S> IndexMut<P> for InfiniteGridOf<T, Idx, N, S>
where
    P: Into<Vector<Idx, N>>,
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    #[track_caller]
    fn index_mut(&mut self, pos: P) -> &mut T {
        let pos = pos.into();
        self.get_mut(pos).unwrap_or_else(|| panic!("no value at {pos:?}"))
    }
}

/// Returns the previous value.
///
/// Panics when the storage can't hold this position: only [`InfiniteStorageSpanningFromOrigin`], far from the origin
/// (see [`TryInsert::try_insert`]).
impl<P, T, Idx, const N: usize, S> Insert<P, T> for InfiniteGridOf<T, Idx, N, S>
where
    P: Into<Vector<Idx, N>>,
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    #[track_caller]
    fn insert(&mut self, pos: P, value: T) -> Option<T> {
        let pos = pos.into();
        match self.store.try_insert(pos, value) {
            Ok(previous) => previous,
            Err(_) => panic!("this storage can't hold the position {pos:?}"),
        }
    }
}
/// Returns the previous value.
///
/// `Err(value)` when the storage can't hold this position: only [`InfiniteStorageSpanningFromOrigin`], far from the origin.
impl<P, T, Idx, const N: usize, S> TryInsert<P, T> for InfiniteGridOf<T, Idx, N, S>
where
    P: Into<Vector<Idx, N>>,
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    type Error = T;
    fn try_insert(&mut self, pos: P, value: T) -> Result<Option<T>, T> {
        self.store.try_insert(pos.into(), value)
    }
}
impl<P, T, Idx, const N: usize, S> Remove<P> for InfiniteGridOf<T, Idx, N, S>
where
    P: Into<Vector<Idx, N>>,
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    type Output = T;
    fn remove(&mut self, pos: P) -> Option<T> {
        self.store.remove(pos.into())
    }
}

/// The values are in cells, found by their position.
impl<T, Idx, const N: usize, S> ISpatialRef<Idx, N> for InfiniteGridOf<T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    type Key = Vector<Idx, N>;
    type Value = T;

    fn at<'a>(&'a self, pos: Vector<Idx, N>) -> impl Iterator<Item = InfiniteGridEntry<&'a T, Idx, N>>
    where
        T: 'a,
    {
        self.get(pos).map(|value| cell_entry((pos, value))).into_iter()
    }
    fn rect_of(&self, pos: Vector<Idx, N>) -> Option<Rectangle<Idx, N>> {
        self.get(pos).map(|_| Rectangle::new(pos, Vector::ONE))
    }

    fn entries<'a>(&'a self) -> impl Iterator<Item = InfiniteGridEntry<&'a T, Idx, N>>
    where
        T: 'a,
    {
        self.into_iter()
    }

    fn iter_rect<'a>(&'a self, rect: Rectangle<Idx, N>) -> impl Iterator<Item = InfiniteGridEntry<&'a T, Idx, N>>
    where
        T: 'a,
    {
        self.store.query(rect).map(cell_entry)
    }

    fn bounding_box(&self) -> Option<Rectangle<Idx, N>> {
        let mut positions = self.store.iter().map(|(pos, _)| pos);
        let first = positions.next()?;
        let (min, max) = positions.fold((first, first), |(mut min, mut max), pos| {
            for axis in 0..N {
                if pos[axis] < min[axis] {
                    min[axis] = pos[axis];
                }
                if pos[axis] > max[axis] {
                    max[axis] = pos[axis];
                }
            }
            (min, max)
        });
        Some(Rectangle::new(min, max - min + Vector::ONE))
    }
}

impl<T, Idx, const N: usize, S> ISpatialMut<Idx, N> for InfiniteGridOf<T, Idx, N, S>
where
    Idx: InfiniteGridIdx,
    S: InfiniteStorage,
{
    fn at_mut<'a>(&'a mut self, pos: Vector<Idx, N>) -> impl Iterator<Item = InfiniteGridEntry<&'a mut T, Idx, N>>
    where
        T: 'a,
    {
        self.get_mut(pos).map(|value| cell_entry((pos, value))).into_iter()
    }

    fn entries_mut<'a>(&'a mut self) -> impl Iterator<Item = InfiniteGridEntry<&'a mut T, Idx, N>>
    where
        T: 'a,
    {
        self.into_iter()
    }

    fn iter_rect_mut<'a>(&'a mut self, rect: Rectangle<Idx, N>) -> impl Iterator<Item = InfiniteGridEntry<&'a mut T, Idx, N>>
    where
        T: 'a,
    {
        self.store.query_mut(rect).map(cell_entry)
    }
}

/// A sequence of `(position, value)`, sorted by position: the same for every storage.
#[cfg(feature = "serde")]
impl<T, Idx, const N: usize, S> Serialize for InfiniteGridOf<T, Idx, N, S>
where
    T: Serialize,
    Idx: InfiniteGridIdx + Serialize,
    S: InfiniteStorage,
{
    fn serialize<Ser>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error>
    where
        Ser: Serializer,
    {
        let mut entries: Vec<_> = self.store.iter().collect();
        entries.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        serializer.collect_seq(entries)
    }
}

#[cfg(feature = "serde")]
impl<'de, T, Idx, const N: usize, S> Deserialize<'de> for InfiniteGridOf<T, Idx, N, S>
where
    T: Deserialize<'de>,
    Idx: InfiniteGridIdx + Deserialize<'de>,
    S: InfiniteStorage,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let mut grid = Self::new();
        for (pos, value) in Vec::<(Vector<Idx, N>, T)>::deserialize(deserializer)? {
            if grid.store.try_insert(pos, value).is_err() {
                return Err(serde::de::Error::custom(format_args!("this storage can't hold the position {pos:?}")));
            }
        }
        Ok(grid)
    }
}
