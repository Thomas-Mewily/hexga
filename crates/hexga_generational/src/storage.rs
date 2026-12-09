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
    /// The id of the value in this slot. `None` for a free slot, or a value already given.
    fn get_id_from_index(&self, slot: usize) -> Option<GenIDOf<T, Gen>>;
}

/// A generational collection: stable, versioned IDs for live values. The behavior shared by
/// [`GenSeq`] (values in their slot) and [`GenSeqDense`](crate::gen_seq_dense::GenSeqDense) (values contiguous).
///
/// Built on the `hexga_core` collection traits: [`Length`], [`Clear`], [`Push`] (gives the ID), [`Remove`],
/// [`Get`], [`GetMut`] and [`GetManyMut`] by ID. Adds what is specific to the slots of the IDs.
///
/// The slot in an ID remains independent of the value's position in memory.
/// Iteration order is determined by the storage.
pub trait GenStorage<T, Gen: GenerationalIndex = Generation>:
    Default
    + Length
    + Clear
    + Push<T, Output = GenIDOf<T, Gen>>
    + Remove<GenIDOf<T, Gen>, Output = T>
    + GetManyMut<GenIDOf<T, Gen>, Output = T, OutputMut = T>
    + IntoIterator<Item = (GenIDOf<T, Gen>, T)>
{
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

    /// The value of this ID: [`Get::get`] as a plain reference, for generic code.
    fn get_value(&self, id: GenIDOf<T, Gen>) -> Option<&T>;
    /// The value of this ID: [`GetMut::get_mut`] as a plain reference, for generic code.
    fn get_value_mut(&mut self, id: GenIDOf<T, Gen>) -> Option<&mut T>;
    /// The values of these IDs: [`GetManyMut::try_get_many_mut`] as plain references, for generic code.
    fn try_get_many_values_mut<const N: usize>(&mut self, ids: [GenIDOf<T, Gen>; N]) -> Result<[&mut T; N], ManyMutError>;
    /// The number of allocated slots, including vacant slots.
    fn slot_count(&self) -> usize;
    /// The value in this slot, whatever the generation.
    fn get_from_index(&self, slot: usize) -> Option<&T>;
    /// The ID of this slot, with its current generation.
    fn index_to_id(&self, slot: usize) -> GenIDOf<T, Gen>;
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
    fn get_id_from_index(&self, slot: usize) -> Option<GenIDOf<T, Gen>> {
        Self::get_id_from_index(self, slot)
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

    fn get_value(&self, id: GenIDOf<T, Gen>) -> Option<&T> {
        Self::get(self, id)
    }
    fn get_value_mut(&mut self, id: GenIDOf<T, Gen>) -> Option<&mut T> {
        Self::get_mut(self, id)
    }
    fn try_get_many_values_mut<const N: usize>(&mut self, ids: [GenIDOf<T, Gen>; N]) -> Result<[&mut T; N], ManyMutError> {
        GetManyMut::try_get_many_mut(self, ids)
    }
    fn slot_count(&self) -> usize {
        self.values.as_ref().len()
    }
    fn get_from_index(&self, slot: usize) -> Option<&T> {
        Self::get_from_index(self, slot)
    }
    fn index_to_id(&self, slot: usize) -> GenIDOf<T, Gen> {
        Self::index_to_id(self, slot)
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
