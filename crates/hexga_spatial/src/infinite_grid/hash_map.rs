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

impl<T, Idx, const N: usize> InfiniteStore<T, Idx, N> for HashMapStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    fn len(&self) -> usize {
        self.values.len()
    }
    fn get(&self, pos: Vector<Idx, N>) -> Option<&T> {
        self.values.get(&pos)
    }
    fn get_mut(&mut self, pos: Vector<Idx, N>) -> Option<&mut T> {
        self.values.get_mut(&pos)
    }
    fn get_many_mut<const K: usize>(&mut self, positions: [Vector<Idx, N>; K]) -> Result<[&mut T; K], ManyMutError> {
        if have_duplicates(&positions) {
            return Err(ManyMutError::OverlappingIndices);
        }
        let values = self.values.get_disjoint_mut(positions.each_ref());
        if values.iter().any(Option::is_none) {
            return Err(ManyMutError::IndexOutOfBounds);
        }
        Ok(values.map(Option::unwrap))
    }
    fn insert(&mut self, pos: Vector<Idx, N>, value: T) -> Result<Option<T>, T> {
        Ok(self.values.insert(pos, value))
    }
    fn remove(&mut self, pos: Vector<Idx, N>) -> Option<T> {
        self.values.remove(&pos)
    }
    fn clear(&mut self) {
        self.values.clear();
    }

    fn iter<'a>(&'a self) -> impl Iterator<Item = (Vector<Idx, N>, &'a T)>
    where
        T: 'a,
    {
        self.values.iter().map(|(pos, value)| (*pos, value))
    }
    fn iter_mut<'a>(&'a mut self) -> impl Iterator<Item = (Vector<Idx, N>, &'a mut T)>
    where
        T: 'a,
    {
        self.values.iter_mut().map(|(pos, value)| (*pos, value))
    }
    fn into_entries(self) -> impl Iterator<Item = (Vector<Idx, N>, T)> {
        self.values.into_iter()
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
    fn query_mut<'a>(&'a mut self, rect: Rectangle<Idx, N>) -> impl Iterator<Item = (Vector<Idx, N>, &'a mut T)>
    where
        T: 'a,
    {
        self.iter_mut().filter(move |(pos, _)| rect.is_inside(*pos))
    }
}
