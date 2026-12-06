use super::*;
use crate::{
    gen_id::{GenIDOf, Generation},
    gen_seq::{Entry, GenSeq, GenSeqDisjointMut},
};

// TODO: review it

/// A borrow that can yield mutable references to distinct slots in any order.
///
/// A slot already yielded is unavailable for both reads and writes for the
/// rest of the borrow, even if the caller still holds its mutable reference.
pub trait GenDisjointMut<'a, T, Gen: GenerationalIndex = Generation> {
    fn get_from_index(&self, slot: usize) -> Option<&T>;
    fn get_mut_from_index(&mut self, slot: usize) -> Option<(GenIDOf<T, Gen>, &'a mut T)>;
}

/// Storage with stable, versioned IDs for live values.
///
/// The slot in an ID remains independent of the value's position in memory.
/// Iteration order is determined by the storage.
pub trait GenStorage<T, Gen: GenerationalIndex = Generation>: Default + IntoIterator<Item = (GenIDOf<T, Gen>, T)> {
    type Iter<'a>: Iterator<Item = (GenIDOf<T, Gen>, &'a T)>
    where
        Self: 'a,
        T: 'a;
    type IterMut<'a>: Iterator<Item = (GenIDOf<T, Gen>, &'a mut T)>
    where
        Self: 'a,
        T: 'a;
    type DisjointMut<'a>: GenDisjointMut<'a, T, Gen>
    where
        Self: 'a,
        T: 'a;

    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// The number of allocated slots, including vacant slots.
    fn slot_count(&self) -> usize;
    fn clear(&mut self);
    fn insert(&mut self, value: T) -> GenIDOf<T, Gen>;
    fn remove(&mut self, id: GenIDOf<T, Gen>) -> Option<T>;
    fn get(&self, id: GenIDOf<T, Gen>) -> Option<&T>;
    fn get_mut(&mut self, id: GenIDOf<T, Gen>) -> Option<&mut T>;
    fn get_from_index(&self, slot: usize) -> Option<&T>;
    fn index_to_id(&self, slot: usize) -> GenIDOf<T, Gen>;
    fn try_get_many_values_mut<const N: usize>(&mut self, ids: [GenIDOf<T, Gen>; N]) -> Result<[&mut T; N], ManyMutError>;
    fn iter(&self) -> Self::Iter<'_>;
    fn iter_mut(&mut self) -> Self::IterMut<'_>;
    fn disjoint_mut(&mut self) -> Self::DisjointMut<'_>;
}

impl<'a, T, Gen: GenerationalIndex> GenDisjointMut<'a, T, Gen> for GenSeqDisjointMut<'a, T, Gen> {
    fn get_from_index(&self, slot: usize) -> Option<&T> {
        Self::get_from_index(self, slot)
    }
    fn get_mut_from_index(&mut self, slot: usize) -> Option<(GenIDOf<T, Gen>, &'a mut T)> {
        Self::get_mut_from_index(self, slot)
    }
}

impl<T, Gen, C> GenStorage<T, Gen> for GenSeq<T, Gen, C>
where
    Gen: GenerationalIndex,
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]> + Default + Clear + Push<Entry<T, Gen>> + IntoIterator<Item = Entry<T, Gen>>,
{
    type Iter<'a>
        = crate::gen_seq::Iter<'a, T, Gen>
    where
        Self: 'a,
        T: 'a;
    type IterMut<'a>
        = crate::gen_seq::IterMut<'a, T, Gen>
    where
        Self: 'a,
        T: 'a;
    type DisjointMut<'a>
        = GenSeqDisjointMut<'a, T, Gen>
    where
        Self: 'a,
        T: 'a;

    fn len(&self) -> usize {
        Self::len(self)
    }
    fn slot_count(&self) -> usize {
        self.values.as_ref().len()
    }
    fn clear(&mut self) {
        Self::clear(self);
    }
    fn insert(&mut self, value: T) -> GenIDOf<T, Gen> {
        Self::insert(self, value)
    }
    fn remove(&mut self, id: GenIDOf<T, Gen>) -> Option<T> {
        Self::remove(self, id)
    }
    fn get(&self, id: GenIDOf<T, Gen>) -> Option<&T> {
        Self::get(self, id)
    }
    fn get_mut(&mut self, id: GenIDOf<T, Gen>) -> Option<&mut T> {
        Self::get_mut(self, id)
    }
    fn get_from_index(&self, slot: usize) -> Option<&T> {
        Self::get_from_index(self, slot)
    }
    fn index_to_id(&self, slot: usize) -> GenIDOf<T, Gen> {
        Self::index_to_id(self, slot)
    }
    fn try_get_many_values_mut<const N: usize>(&mut self, ids: [GenIDOf<T, Gen>; N]) -> Result<[&mut T; N], ManyMutError> {
        GetManyMut::try_get_many_mut(self, ids)
    }
    fn iter(&self) -> Self::Iter<'_> {
        Self::iter(self)
    }
    fn iter_mut(&mut self) -> Self::IterMut<'_> {
        Self::iter_mut(self)
    }
    fn disjoint_mut(&mut self) -> Self::DisjointMut<'_> {
        Self::disjoint_mut(self)
    }
}
