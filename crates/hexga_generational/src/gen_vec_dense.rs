use super::*;
use crate::{
    gen_id::{GenIDOf, Generation},
    gen_seq::GenVecOf,
    storage::{GenDisjointMut, GenStorage},
};


// TODO: review it

/// A generational collection with contiguous values and stable IDs.
///
/// A sparse slot table maps each ID to a dense position. Removing a value
/// moves the last value into the gap and repairs its slot mapping. Iteration
/// visits only live entries, in dense order, which can change on removal.
///
/// The layout follows the same sparse-to-dense idea as [`slotmap::DenseSlotMap`].
///
/// [`slotmap::DenseSlotMap`]: https://docs.rs/slotmap/latest/slotmap/struct.DenseSlotMap.html
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct GenVecDense<T, Gen: GenerationalIndex = Generation> {
    slots: GenVecOf<usize, Gen>,
    ids: Vec<GenIDOf<T, Gen>>,
    values: Vec<T>,
}

impl<T, Gen: GenerationalIndex> GenVecDense<T, Gen> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_capacity(capacity: usize) -> Self {
        let mut dense = Self::new();
        dense.slots.values.reserve(capacity);
        dense.ids.reserve(capacity);
        dense.values.reserve(capacity);
        dense
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn insert(&mut self, value: T) -> GenIDOf<T, Gen> {
        self.ids.reserve(1);
        self.values.reserve(1);
        let id = self.slots.insert(self.values.len()).typed();
        self.ids.push(id);
        self.values.push(value);
        id
    }

    pub fn remove(&mut self, id: GenIDOf<T, Gen>) -> Option<T> {
        let position = self.slots.remove(id.typed())?;
        self.ids.swap_remove(position);
        let value = self.values.swap_remove(position);
        if let Some(&moved) = self.ids.get(position) {
            *self.slots.get_mut(moved.typed()).expect("live dense value has a slot") = position;
        }
        Some(value)
    }

    /// Removes all values and invalidates their IDs.
    pub fn clear(&mut self) {
        while let Some(&id) = self.ids.last() {
            self.remove(id);
        }
    }

    pub fn get(&self, id: GenIDOf<T, Gen>) -> Option<&T> {
        self.values.get(*self.slots.get(id.typed())?)
    }

    pub fn get_mut(&mut self, id: GenIDOf<T, Gen>) -> Option<&mut T> {
        self.values.get_mut(*self.slots.get(id.typed())?)
    }

    pub fn contains_key(&self, id: GenIDOf<T, Gen>) -> bool {
        self.get(id).is_some()
    }

    pub fn get_from_index(&self, slot: usize) -> Option<&T> {
        self.values.get(*self.slots.get_from_index(slot)?)
    }

    pub fn index_to_id(&self, slot: usize) -> GenIDOf<T, Gen> {
        self.slots.index_to_id(slot).typed()
    }

    pub fn ids(&self) -> impl ExactSizeIterator<Item = GenIDOf<T, Gen>> + '_ {
        self.ids.iter().copied()
    }

    pub fn values(&self) -> core::slice::Iter<'_, T> {
        self.values.iter()
    }

    pub fn values_mut(&mut self) -> core::slice::IterMut<'_, T> {
        self.values.iter_mut()
    }

    pub fn values_as_slice(&self) -> &[T] {
        &self.values
    }

    pub fn values_as_mut_slice(&mut self) -> &mut [T] {
        &mut self.values
    }

    pub fn iter(&self) -> <&Self as IntoIterator>::IntoIter {
        self.into_iter()
    }

    pub fn iter_mut(&mut self) -> <&mut Self as IntoIterator>::IntoIter {
        self.into_iter()
    }

    pub fn try_get_many_mut<const N: usize>(&mut self, ids: [GenIDOf<T, Gen>; N]) -> Result<[&mut T; N], ManyMutError> {
        let mut positions = [0; N];
        for (position, id) in positions.iter_mut().zip(ids) {
            *position = *self.slots.get(id.typed()).ok_or(ManyMutError::IndexOutOfBounds)?;
        }
        self.values.as_mut_slice().get_disjoint_mut(positions)
    }

    pub fn get_many_mut<const N: usize>(&mut self, ids: [GenIDOf<T, Gen>; N]) -> Option<[&mut T; N]> {
        self.try_get_many_mut(ids).ok()
    }

    pub fn disjoint_mut(&mut self) -> GenVecDenseDisjointMut<'_, T, Gen> {
        GenVecDenseDisjointMut {
            slots: &self.slots,
            ids: &self.ids,
            values: self.values.as_mut_ptr(),
            given: Default::default(),
            borrow: PhantomData,
        }
    }
}

#[cfg(feature = "serde")]
impl<'de, T, Gen> Deserialize<'de> for GenVecDense<T, Gen>
where
    T: Deserialize<'de>,
    Gen: GenerationalIndex + Deserialize<'de>,
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Storage<T, Gen: GenerationalIndex> {
            slots: GenVecOf<usize, Gen>,
            ids: Vec<GenIDOf<T, Gen>>,
            values: Vec<T>,
        }

        let Storage { slots, ids, values } = Storage::deserialize(deserializer)?;
        if ids.len() != values.len() || slots.len() != values.len() || ids.iter().enumerate().any(|(position, id)| slots.get(id.typed()) != Some(&position)) {
            return Err(serde::de::Error::custom("inconsistent dense generational slot mapping"));
        }
        Ok(Self { slots, ids, values })
    }
}

impl<T, Gen: GenerationalIndex> Default for GenVecDense<T, Gen> {
    fn default() -> Self {
        Self {
            slots: GenVecOf::new(),
            ids: Vec::new(),
            values: Vec::new(),
        }
    }
}

impl<T, Gen: GenerationalIndex> Index<GenIDOf<T, Gen>> for GenVecDense<T, Gen> {
    type Output = T;
    fn index(&self, id: GenIDOf<T, Gen>) -> &T {
        self.get(id).expect("invalid generational ID")
    }
}

impl<T, Gen: GenerationalIndex> IndexMut<GenIDOf<T, Gen>> for GenVecDense<T, Gen> {
    fn index_mut(&mut self, id: GenIDOf<T, Gen>) -> &mut T {
        self.get_mut(id).expect("invalid generational ID")
    }
}

impl<T, Gen: GenerationalIndex> IntoIterator for GenVecDense<T, Gen> {
    type Item = (GenIDOf<T, Gen>, T);
    type IntoIter = core::iter::Zip<std::vec::IntoIter<GenIDOf<T, Gen>>, std::vec::IntoIter<T>>;
    fn into_iter(self) -> Self::IntoIter {
        self.ids.into_iter().zip(self.values)
    }
}

impl<'a, T, Gen: GenerationalIndex> IntoIterator for &'a GenVecDense<T, Gen> {
    type Item = (GenIDOf<T, Gen>, &'a T);
    type IntoIter = core::iter::Zip<core::iter::Copied<core::slice::Iter<'a, GenIDOf<T, Gen>>>, core::slice::Iter<'a, T>>;
    fn into_iter(self) -> Self::IntoIter {
        self.ids.iter().copied().zip(&self.values)
    }
}

impl<'a, T, Gen: GenerationalIndex> IntoIterator for &'a mut GenVecDense<T, Gen> {
    type Item = (GenIDOf<T, Gen>, &'a mut T);
    type IntoIter = core::iter::Zip<core::iter::Copied<core::slice::Iter<'a, GenIDOf<T, Gen>>>, core::slice::IterMut<'a, T>>;
    fn into_iter(self) -> Self::IntoIter {
        self.ids.iter().copied().zip(&mut self.values)
    }
}

/// A disjoint borrow of a dense generational collection.
pub struct GenVecDenseDisjointMut<'a, T, Gen: GenerationalIndex> {
    slots: &'a GenVecOf<usize, Gen>,
    ids: &'a [GenIDOf<T, Gen>],
    values: *mut T,
    given: std::collections::HashSet<usize>,
    borrow: PhantomData<&'a mut [T]>,
}

impl<'a, T, Gen: GenerationalIndex> GenDisjointMut<'a, T, Gen> for GenVecDenseDisjointMut<'a, T, Gen> {
    fn get_from_index(&self, slot: usize) -> Option<&T> {
        let position = *self.slots.get_from_index(slot)?;
        if self.given.contains(&position) {
            return None;
        }
        // SAFETY: the live slot maps into the borrowed vector and has not been yielded.
        Some(unsafe { &*self.values.add(position) })
    }

    fn get_mut_from_index(&mut self, slot: usize) -> Option<(GenIDOf<T, Gen>, &'a mut T)> {
        let position = *self.slots.get_from_index(slot)?;
        if !self.given.insert(position) {
            return None;
        }
        // SAFETY: the live slot maps into the exclusively borrowed vector, and this position is yielded once.
        Some((self.ids[position], unsafe { &mut *self.values.add(position) }))
    }
}

impl<T, Gen: GenerationalIndex> GenStorage<T, Gen> for GenVecDense<T, Gen> {
    type Iter<'a>
        = <&'a Self as IntoIterator>::IntoIter
    where
        T: 'a;
    type IterMut<'a>
        = <&'a mut Self as IntoIterator>::IntoIter
    where
        T: 'a;
    type DisjointMut<'a>
        = GenVecDenseDisjointMut<'a, T, Gen>
    where
        T: 'a;

    fn len(&self) -> usize {
        Self::len(self)
    }
    fn slot_count(&self) -> usize {
        self.slots.values.len()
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
        Self::try_get_many_mut(self, ids)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swap_remove_preserves_live_ids_and_reuses_vacant_slots() {
        let mut dense = GenVecDense::<i32>::with_capacity(3);
        let first = dense.insert(10);
        let removed = dense.insert(20);
        let last = dense.insert(30);

        assert_eq!(dense.remove(removed), Some(20));
        assert_eq!(dense.values_as_slice(), &[10, 30]);
        assert_eq!(dense.get(last), Some(&30));
        let replacement = dense.insert(40);
        assert_eq!(replacement.index(), removed.index());
        assert_ne!(replacement, removed);
        assert_eq!(dense.get(removed), None);

        let [last_value, first_value] = dense.try_get_many_mut([last, first]).unwrap();
        *last_value = 31;
        *first_value = 11;
        assert!(dense.get_many_mut([last, last]).is_none());

        let mut disjoint = dense.disjoint_mut();
        let (_, last_value) = disjoint.get_mut_from_index(last.index()).unwrap();
        assert!(disjoint.get_mut_from_index(last.index()).is_none());
        assert!(disjoint.get_from_index(last.index()).is_none());
        assert_eq!(*last_value, 31);
        assert_eq!(disjoint.get_from_index(first.index()), Some(&11));

        dense.clear();
        let next = dense.insert(50);
        assert!([first, removed, last, replacement].into_iter().all(|id| dense.get(id).is_none()));
        assert_eq!(dense.get(next), Some(&50));
    }
}
