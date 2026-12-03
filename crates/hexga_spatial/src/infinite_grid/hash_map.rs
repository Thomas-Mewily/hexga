//! [`InfiniteStorageHashMap`]: the values in a hash map, by position.
use super::*;

/// Stores the values in a hash map by position: good for values far from each other.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct InfiniteStorageHashMap;

impl InfiniteStorage for InfiniteStorageHashMap {
    type Store<T, Idx, const N: usize>
        = HashMapStore<T, Idx, N>
    where
        Idx: InfiniteGridIdx;
}

/// The [`InfiniteStore`] of [`InfiniteStorageHashMap`].
#[derive(Clone)]
pub struct HashMapStore<T, Idx, const N: usize> {
    values: HashMap<Vector<Idx, N>, T>,
}

impl<T, Idx, const N: usize> Default for HashMapStore<T, Idx, N> {
    fn default() -> Self {
        Self { values: HashMap::new() }
    }
}

impl<T, Idx, const N: usize> CollectionIndex<Vector<Idx, N>> for HashMapStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    type Output = T;
    type Ref<'a>
        = &'a T
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<T, Idx, const N: usize> CollectionIndexMut<Vector<Idx, N>> for HashMapStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    type RefMut<'a>
        = &'a mut T
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<T, Idx, const N: usize> Length for HashMapStore<T, Idx, N> {
    fn len(&self) -> usize {
        self.values.len()
    }
}
impl<T, Idx, const N: usize> Get<Vector<Idx, N>> for HashMapStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    fn get<'a>(&'a self, pos: Vector<Idx, N>) -> Option<Self::Ref<'a>>
    where
        T: 'a,
    {
        self.values.get(&pos)
    }
}
impl<T, Idx, const N: usize> GetMut<Vector<Idx, N>> for HashMapStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    fn get_mut<'a>(&'a mut self, pos: Vector<Idx, N>) -> Option<Self::RefMut<'a>>
    where
        T: 'a,
    {
        self.values.get_mut(&pos)
    }
}
impl<T, Idx, const N: usize> GetManyMut<Vector<Idx, N>> for HashMapStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    fn try_get_many_mut<'a, const K: usize>(&'a mut self, positions: [Vector<Idx, N>; K]) -> Result<[Self::RefMut<'a>; K], ManyMutError>
    where
        T: 'a,
    {
        if have_duplicates(&positions) {
            return Err(ManyMutError::OverlappingIndices);
        }
        let values = self.values.get_disjoint_mut(positions.each_ref());
        if values.iter().any(Option::is_none) {
            return Err(ManyMutError::IndexOutOfBounds);
        }
        Ok(values.map(Option::unwrap))
    }
}
impl<T, Idx, const N: usize> Insert<Vector<Idx, N>, T> for HashMapStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    fn insert(&mut self, pos: Vector<Idx, N>, value: T) -> Option<T> {
        self.values.insert(pos, value)
    }
}
/// Never fails.
impl<T, Idx, const N: usize> TryInsert<Vector<Idx, N>, T> for HashMapStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    type Error = T;
    fn try_insert(&mut self, pos: Vector<Idx, N>, value: T) -> Result<Option<T>, T> {
        Ok(self.values.insert(pos, value))
    }
}
impl<T, Idx, const N: usize> Remove<Vector<Idx, N>> for HashMapStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    type Output = T;
    fn remove(&mut self, pos: Vector<Idx, N>) -> Option<T> {
        self.values.remove(&pos)
    }
}
impl<T, Idx, const N: usize> Clear for HashMapStore<T, Idx, N> {
    fn clear(&mut self) {
        self.values.clear();
    }
}
impl<T, Idx, const N: usize> IntoIterator for HashMapStore<T, Idx, N> {
    type Item = (Vector<Idx, N>, T);
    type IntoIter = std::collections::hash_map::IntoIter<Vector<Idx, N>, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.values.into_iter()
    }
}

impl<T, Idx, const N: usize> InfiniteStoreRef<T, Idx, N> for HashMapStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    type Iter<'a>
        = std::iter::Map<std::collections::hash_map::Iter<'a, Vector<Idx, N>, T>, fn((&'a Vector<Idx, N>, &'a T)) -> (Vector<Idx, N>, &'a T)>
    where
        Self: 'a,
        T: 'a;

    fn to_ref<'a>(value: StoreRef<'a, Self, Idx, N>) -> &'a T
    where
        Self: 'a,
    {
        value
    }

    fn iter<'a>(&'a self) -> Self::Iter<'a>
    where
        T: 'a,
    {
        let entry: fn((&'a Vector<Idx, N>, &'a T)) -> (Vector<Idx, N>, &'a T) = |(pos, value)| (*pos, value);
        self.values.iter().map(entry)
    }
    fn query<'a>(&'a self, rect: Rectangle<Idx, N>) -> impl Iterator<Item = (Vector<Idx, N>, &'a T)>
    where
        T: 'a,
    {
        let positions = rect_to_range(rect).map_or(0, |(min, max)| range_count(min, max));
        if positions <= self.values.len() as u64 {
            // Fewer positions than values: looks each position up.
            Either::Left(rect.iter_index().filter_map(move |pos| Some((pos, self.values.get(&pos)?))))
        } else {
            Either::Right(self.iter().filter(move |(pos, _)| rect.is_inside(*pos)))
        }
    }
}

impl<T, Idx, const N: usize> InfiniteStoreMut<T, Idx, N> for HashMapStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    type IterMut<'a>
        = std::iter::Map<std::collections::hash_map::IterMut<'a, Vector<Idx, N>, T>, fn((&'a Vector<Idx, N>, &'a mut T)) -> (Vector<Idx, N>, &'a mut T)>
    where
        Self: 'a,
        T: 'a;

    fn to_mut<'a>(value: StoreRefMut<'a, Self, Idx, N>) -> &'a mut T
    where
        Self: 'a,
    {
        value
    }

    fn iter_mut<'a>(&'a mut self) -> Self::IterMut<'a>
    where
        T: 'a,
    {
        let entry: fn((&'a Vector<Idx, N>, &'a mut T)) -> (Vector<Idx, N>, &'a mut T) = |(pos, value)| (*pos, value);
        self.values.iter_mut().map(entry)
    }
    fn query_mut<'a>(&'a mut self, rect: Rectangle<Idx, N>) -> impl Iterator<Item = (Vector<Idx, N>, &'a mut T)>
    where
        T: 'a,
    {
        self.iter_mut().filter(move |(pos, _)| rect.is_inside(*pos))
    }
}
