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
/// let mut view = world.view();
/// view.crop(rect2i(-1, -1, 2, 2));
/// let found: Vec<_> = view.into_iter().map(|cell| (cell.key(), *cell.value())).collect();
/// assert_eq!(found, [(vec2i(0, 0), '@')]);
///
/// // Another storage: the same values, the same behavior.
/// let hash_map = world.clone().with_storage::<InfiniteStorageHashMap>();
/// assert_eq!(world, hash_map);
/// ```
///
/// `Edit` is stored: its [`EditPolicy`] is told what changes in the grid (`()` by default: nothing). It is not serialized, not
/// compared, and it is its [`Default`] in a grid built from scratch.
pub struct InfiniteGridOf<T, Idx, const N: usize, S = InfiniteStorageChunk, Edit = ()>
where
    Idx: Integer,
    S: InfiniteStorage,
{
    pub(super) store: S::Store<T, Idx, N>,
    pub(super) edit: Edit,
}

pub type InfiniteGrid<T, const N: usize, S = InfiniteStorageChunk, Edit = ()> = InfiniteGridOf<T, int, N, S, Edit>;
pub type InfiniteGrid1<T> = InfiniteGrid<T, 1>;
pub type InfiniteGrid2<T> = InfiniteGrid<T, 2>;
pub type InfiniteGrid3<T> = InfiniteGrid<T, 3>;
pub type InfiniteGrid4<T> = InfiniteGrid<T, 4>;

impl<T, Idx, const N: usize, S, Edit> InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    pub fn new() -> Self {
        Self { store: Default::default(), edit: Edit::default() }
    }

    /// The policy told what changes in the grid.
    pub fn policy(&self) -> &Edit {
        &self.edit
    }
    pub fn policy_mut(&mut self) -> &mut Edit {
        &mut self.edit
    }
    /// The same values, with another policy told what changes in them.
    pub fn with_policy<Edit2>(self, policy: Edit2) -> InfiniteGridOf<T, Idx, N, S, Edit2> {
        InfiniteGridOf { store: self.store, edit: policy }
    }

    /// Inserts the value and returns the previous one.
    ///
    /// `Err(value)` when the storage can't hold this position: only [`InfiniteStorageSpanningFromOrigin`], far from the origin.
    pub fn try_insert<P>(&mut self, pos: P, value: T) -> Result<Option<T>, T>
    where
        P: Into<Vector<Idx, N>>,
    {
        let pos = pos.into();
        let result = self.store.try_insert(pos, value);
        if result.is_ok() {
            self.edit.inserted(pos, &RectOf::new(pos, Vector::ONE));
        }
        result
    }

    /// The same values in another storage.
    ///
    /// Panics when the storage can't hold a position (only [`InfiniteStorageSpanningFromOrigin`], far from the origin).
    #[track_caller]
    pub fn with_storage<S2>(self) -> InfiniteGridOf<T, Idx, N, S2, Edit>
    where
        S2: InfiniteStorage,
    {
        // The policy stays the one of this grid.
        let edit = self.edit;
        let mut grid: InfiniteGridOf<T, Idx, N, S2, Edit> = self.store.into_iter().collect();
        grid.edit = edit;
        grid
    }
}

/// The entry of a cell of an infinite grid, moved out. Its hitbox (and its bounding box) is the cell, a [`RectOf`] of size one.
pub type InfiniteGridEntry<T, Idx, const N: usize> = SpatialEntry<Vector<Idx, N>, T, RectOf<Idx, N>, Idx, N>;
/// The entry of a cell of an infinite grid, borrowed.
pub type InfiniteGridEntryRef<'a, T, Idx, const N: usize> = SpatialEntryRef<'a, Vector<Idx, N>, T, RectOf<Idx, N>, Idx, N>;
/// The entry of a cell of an infinite grid, borrowed mutably.
pub type InfiniteGridEntryMut<'a, T, Idx, const N: usize> = SpatialEntryMut<'a, Vector<Idx, N>, T, RectOf<Idx, N>, Idx, N>;

type StoreOf<T, Idx, const N: usize, S> = <S as InfiniteStorage>::Store<T, Idx, N>;

/// Every value with its position, in any order.
impl<'a, T, Idx, const N: usize, S, Edit> IntoIterator for &'a InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    type Item = InfiniteGridEntryRef<'a, T, Idx, N>;
    type IntoIter = std::iter::Map<<StoreOf<T, Idx, N, S> as InfiniteStoreRef<T, Idx, N>>::Iter<'a>, fn((Vector<Idx, N>, &'a T)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.store.iter().map(crate::ispatial::cell_entry_ref as fn((Vector<Idx, N>, &'a T)) -> Self::Item)
    }
}
/// Every value with its position, in any order.
impl<'a, T, Idx, const N: usize, S, Edit> IntoIterator for &'a mut InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    type Item = InfiniteGridEntryMut<'a, T, Idx, N>;
    type IntoIter = std::iter::Map<<StoreOf<T, Idx, N, S> as InfiniteStoreMut<T, Idx, N>>::IterMut<'a>, fn((Vector<Idx, N>, &'a mut T)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        // The values can be changed through the entries.
        self.edit.changed_all();
        self.store.iter_mut().map(crate::ispatial::cell_entry_mut as fn((Vector<Idx, N>, &'a mut T)) -> Self::Item)
    }
}
/// Every value moved out, with its position, in any order.
impl<T, Idx, const N: usize, S, Edit> IntoIterator for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    type Item = InfiniteGridEntry<T, Idx, N>;
    type IntoIter = std::iter::Map<<StoreOf<T, Idx, N, S> as IntoIterator>::IntoIter, fn((Vector<Idx, N>, T)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.store.into_iter().map(crate::ispatial::cell_entry as fn((Vector<Idx, N>, T)) -> Self::Item)
    }
}

impl<T, Idx, const N: usize, S, Edit> Default for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<T, Idx, const N: usize, S, Edit> Clone for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default + Clone,
    Idx: Integer,
    S: InfiniteStorage,
    S::Store<T, Idx, N>: Clone,
{
    fn clone(&self) -> Self {
        Self { store: self.store.clone(), edit: self.edit.clone() }
    }
}

/// The same values at the same positions, whatever the storage.
impl<T, Idx, const N: usize, S, S2, Edit, Edit2> PartialEq<InfiniteGridOf<T, Idx, N, S2, Edit2>> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Edit2: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    T: PartialEq,
    Idx: Integer,
    S: InfiniteStorage,
    S2: InfiniteStorage,
{
    fn eq(&self, other: &InfiniteGridOf<T, Idx, N, S2, Edit2>) -> bool {
        self.store.len() == other.store.len() && self.store.iter().all(|(pos, value)| other.get(pos) == Some(value))
    }
}
impl<T, Idx, const N: usize, S, Edit> Eq for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    T: Eq,
    Idx: Integer,
    S: InfiniteStorage,
{
}

/// The values by position, sorted by position.
impl<T, Idx, const N: usize, S, Edit> fmt::Debug for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    T: fmt::Debug,
    Idx: Integer,
    S: InfiniteStorage,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut entries: Vec<_> = self.store.iter().collect();
        entries.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        f.debug_map().entries(entries).finish()
    }
}

/// Panics when the storage can't hold a position (see [`Insert::insert`]).
impl<P, T, Idx, const N: usize, S, Edit> FromIterator<(P, T)> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    P: Into<Vector<Idx, N>>,
    Idx: Integer,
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
impl<P, T, Idx, const N: usize, S, Edit> Extend<(P, T)> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    P: Into<Vector<Idx, N>>,
    Idx: Integer,
    S: InfiniteStorage,
{
    #[track_caller]
    fn extend<I: IntoIterator<Item = (P, T)>>(&mut self, iter: I) {
        for (pos, value) in iter {
            self.insert(pos, value);
        }
    }
}

impl<T, Idx, const N: usize, S, Edit> Length for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    fn len(&self) -> usize {
        self.store.len()
    }
}
impl<T, Idx, const N: usize, S, Edit> Clear for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    fn clear(&mut self) {
        self.store.clear();
        self.edit.changed_all();
    }
}

impl<T, Idx, const N: usize, S, Edit> Collection<T> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    type Ref<'a>
        = &'a T
    where
        Self: 'a,
        T: 'a;
}
impl<T, Idx, const N: usize, S, Edit> CollectionMut<T> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    type RefMut<'a>
        = &'a mut T
    where
        Self: 'a,
        T: 'a;
}

impl<P, T, Idx, const N: usize, S, Edit> CollectionIndex<P> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    P: Into<Vector<Idx, N>>,
    Idx: Integer,
    S: InfiniteStorage,
{
    type Output = T;
    type Ref<'a>
        = &'a T
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<P, T, Idx, const N: usize, S, Edit> CollectionIndexMut<P> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    P: Into<Vector<Idx, N>>,
    Idx: Integer,
    S: InfiniteStorage,
{
    type OutputMut = Self::Output;
    type RefMut<'a>
        = &'a mut T
    where
        Self: 'a,
        Self::OutputMut: 'a;
}

/// `None` for an empty position.
impl<P, T, Idx, const N: usize, S, Edit> Get<P> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    P: Into<Vector<Idx, N>>,
    Idx: Integer,
    S: InfiniteStorage,
{
    fn get<'a>(&'a self, pos: P) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.store.get(pos.into()).map(StoreOf::<T, Idx, N, S>::to_ref)
    }
}
impl<P, T, Idx, const N: usize, S, Edit> TryGet<P> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    P: Into<Vector<Idx, N>>,
    Idx: Integer,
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
impl<P, T, Idx, const N: usize, S, Edit> GetMut<P> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    P: Into<Vector<Idx, N>>,
    Idx: Integer,
    S: InfiniteStorage,
{
    fn get_mut<'a>(&'a mut self, pos: P) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        let pos = pos.into();
        let value = self.store.get_mut(pos)?;
        self.edit.edited(pos, &RectOf::new(pos, Vector::ONE));
        Some(StoreOf::<T, Idx, N, S>::to_mut(value))
    }
}
impl<P, T, Idx, const N: usize, S, Edit> TryGetMut<P> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    P: Into<Vector<Idx, N>>,
    Idx: Integer,
    S: InfiniteStorage,
{
    fn try_get_mut<'a>(&'a mut self, pos: P) -> Result<Self::RefMut<'a>, Self::Error>
    where
        Self::OutputMut: 'a,
    {
        let pos = pos.into();
        self.get_mut(pos).ok_or_else(|| MissingKey::new(pos))
    }
}
/// [`ManyMutError::IndexOutOfBounds`] for an empty position.
impl<P, T, Idx, const N: usize, S, Edit> GetManyMut<P> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    P: Into<Vector<Idx, N>>,
    Idx: Integer,
    S: InfiniteStorage,
{
    fn try_get_many_mut<'a, const K: usize>(&'a mut self, positions: [P; K]) -> Result<[Self::RefMut<'a>; K], ManyMutError>
    where
        Self::OutputMut: 'a,
    {
        let positions = positions.map(Into::into);
        let values = self.store.try_get_many_mut(positions)?;
        for pos in positions {
            self.edit.edited(pos, &RectOf::new(pos, Vector::ONE));
        }
        Ok(values.map(StoreOf::<T, Idx, N, S>::to_mut))
    }
}

/// Panics for an empty position.
impl<P, T, Idx, const N: usize, S, Edit> Index<P> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    P: Into<Vector<Idx, N>>,
    Idx: Integer,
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
impl<P, T, Idx, const N: usize, S, Edit> IndexMut<P> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    P: Into<Vector<Idx, N>>,
    Idx: Integer,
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
/// (see [`InfiniteGridOf::try_insert`]).
impl<P, T, Idx, const N: usize, S, Edit> Insert<P, T> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    P: Into<Vector<Idx, N>>,
    Idx: Integer,
    S: InfiniteStorage,
{
    #[track_caller]
    fn insert(&mut self, pos: P, value: T) -> Option<T> {
        let pos = pos.into();
        match self.try_insert(pos, value) {
            Ok(previous) => previous,
            Err(_) => panic!("this storage can't hold the position {pos:?}"),
        }
    }
}
impl<P, T, Idx, const N: usize, S, Edit> Remove<P> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    P: Into<Vector<Idx, N>>,
    Idx: Integer,
    S: InfiniteStorage,
{
    type Output = T;
    fn remove(&mut self, pos: P) -> Option<T> {
        let pos = pos.into();
        let removed = self.store.remove(pos);
        if removed.is_some() {
            self.edit.removed(pos, &RectOf::new(pos, Vector::ONE));
        }
        removed
    }
}

impl<T, Idx, const N: usize, S, Edit> InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    /// The smallest rectangle containing every value, `None` when there is none.
    pub fn bounding_box(&self) -> Option<RectOf<Idx, N>> {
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
        Some(RectOf::new(min, max - min + Vector::ONE))
    }
}

/// A sequence of `(position, value)`, sorted by position: the same for every storage.
#[cfg(feature = "serde")]
impl<T, Idx, const N: usize, S, Edit> Serialize for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    T: Serialize,
    Idx: Integer + Serialize,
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
impl<'de, T, Idx, const N: usize, S, Edit> Deserialize<'de> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    T: Deserialize<'de>,
    Idx: Integer + Deserialize<'de>,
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

/// [`Merge`]s the entries of another spatial structure: each value stored at its key, replacing the value already there.
/// Panics when the storage can't hold a position (see [`Insert::insert`]).
///
/// ```rust
/// use hexga_core::prelude::*;
/// use hexga_spatial::prelude::*;
/// use hexga_math::prelude::*;
///
/// let world: InfiniteGrid2<char> = [(vec2i(0, 0), '@')].into_iter().collect();
/// let other: InfiniteGrid2<char> = [(vec2i(0, 0), 'o'), (vec2i(3, 0), '=')].into_iter().collect();
/// let world = world.merged(other);
/// assert_eq!(world.get(vec2i(0, 0)), Some(&'o'));
/// assert_eq!(world.len(), 2);
/// ```
impl<O, H, T, Idx, const N: usize, S, Edit> Merge<O> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    O: IntoIterator<Item = SpatialEntry<Vector<Idx, N>, T, H, Idx, N>>,
    Self: Extend<SpatialEntry<Vector<Idx, N>, T, H, Idx, N>>,
    // The bounds of the struct.
    Idx: Integer,
    S: InfiniteStorage,
{
    type Output = ();
    fn merge(&mut self, other: O) {
        self.extend(other);
    }
}

/// Each value is stored at its key, replacing the value already there. Panics when the storage can't hold a position (see
/// [`Insert::insert`]).
impl<H, T, Idx, const N: usize, S, Edit> Extend<SpatialEntry<Vector<Idx, N>, T, H, Idx, N>> for InfiniteGridOf<T, Idx, N, S, Edit>
where
    Edit: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: InfiniteStorage,
{
    #[track_caller]
    fn extend<I: IntoIterator<Item = SpatialEntry<Vector<Idx, N>, T, H, Idx, N>>>(&mut self, iter: I) {
        self.extend(iter.into_iter().map(|entry| (entry.key, entry.value)));
    }
}
