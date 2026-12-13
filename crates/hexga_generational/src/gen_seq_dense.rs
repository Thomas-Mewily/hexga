use super::*;
use std::{
    cell::UnsafeCell,
    collections::{HashMap, HashSet},
};
use crate::{
    gen_id::{GenIDOf, Generation, UntypedGenIDOf},
    gen_seq::{GenIDUpdate, GenIDUpdater, GenSeqError, GenSeqWrongGeneration, GenVecOf},
    storage::{GenDisjointMut, GenStorage},
};

// TODO: review it especially serde (currently mostly here to force havign generic trait over generational)

/// A generational collection with contiguous values and stable IDs.
///
/// A sparse slot table maps each ID to a dense position. Removing a value
/// moves the last value into the gap and repairs its slot mapping. Iteration
/// visits only live entries, in dense order, which can change on removal.
///
/// The layout follows the same sparse-to-dense idea as [`slotmap::DenseSlotMap`].
/// Its behavior shared with [`GenSeq`](crate::gen_seq::GenSeq) comes from the `hexga_core` collection traits
/// ([`Length`], [`Push`], [`Get`], [`Remove`]...) and [`GenStorage`].
///
/// [`slotmap::DenseSlotMap`]: https://docs.rs/slotmap/latest/slotmap/struct.DenseSlotMap.html
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct GenSeqDense<T, Gen: GenerationalIndex = Generation> {
    slots: GenVecOf<usize, Gen>,
    ids: Vec<GenIDOf<T, Gen>>,
    values: Vec<T>,
}

impl<T, Gen: GenerationalIndex> GenSeqDense<T, Gen> {
    pub fn new() -> Self {
        Self::default()
    }

    /// The live values, in dense order.
    pub fn values(&self) -> &[T] {
        &self.values
    }
    /// The live values, in dense order.
    pub fn values_mut(&mut self) -> &mut [T] {
        &mut self.values
    }
    /// The IDs of the live values, in dense order (the order of [`Self::values`]).
    pub fn ids(&self) -> &[GenIDOf<T, Gen>] {
        &self.ids
    }
}

#[cfg(feature = "serde")]
impl<'de, T, Gen> Deserialize<'de> for GenSeqDense<T, Gen>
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

impl<T, Gen: GenerationalIndex> Default for GenSeqDense<T, Gen> {
    fn default() -> Self {
        Self {
            slots: GenVecOf::new(),
            ids: Vec::new(),
            values: Vec::new(),
        }
    }
}

/// The same values with the same IDs, in any dense order.
impl<T: PartialEq, Gen: GenerationalIndex> PartialEq for GenSeqDense<T, Gen> {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.into_iter().all(|(id, value)| other.get(id) == Some(value))
    }
}
impl<T: Eq, Gen: GenerationalIndex> Eq for GenSeqDense<T, Gen> {}

impl<T, Gen: GenerationalIndex> Length for GenSeqDense<T, Gen> {
    #[inline(always)]
    fn len(&self) -> usize {
        self.values.len()
    }
}
impl<T, Gen: GenerationalIndex> Clear for GenSeqDense<T, Gen> {
    /// Removes all values and invalidates their IDs.
    fn clear(&mut self) {
        while let Some(&id) = self.ids.last() {
            self.remove(id);
        }
    }
}
impl<T, Gen: GenerationalIndex> Push<T> for GenSeqDense<T, Gen> {
    type Output = GenIDOf<T, Gen>;
    fn push(&mut self, value: T) -> Self::Output {
        self.ids.reserve(1);
        self.values.reserve(1);
        let id = self.slots.insert(self.values.len()).typed();
        self.ids.push(id);
        self.values.push(value);
        id
    }
}
impl<T, Gen: GenerationalIndex> Extend<T> for GenSeqDense<T, Gen> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for value in iter {
            self.push(value);
        }
    }
}
impl<T, Gen: GenerationalIndex> FromIterator<T> for GenSeqDense<T, Gen> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut dense = Self::new();
        dense.extend(iter);
        dense
    }
}

/// Moves all the values of `other` into `self`, after the ones already there, leaving `other` empty (its IDs are
/// invalid).
///
/// The values get new IDs: the returned map gives the new one of each old one (it is a [`GenIDUpdater`]), and the IDs
/// held by the moved values are already updated.
impl<T, Gen> Merge<&mut GenSeqDense<T, Gen>> for GenSeqDense<T, Gen>
where
    T: GenIDUpdate<T, Gen> + 'static,
    Gen: GenerationalIndex,
{
    type Output = HashMap<GenIDOf<T, Gen>, GenIDOf<T, Gen>>;

    fn merge(&mut self, other: &mut GenSeqDense<T, Gen>) -> Self::Output {
        let first_moved = self.values.len();
        let mut new_ids = HashMap::with_capacity(other.len());
        for (old_id, value) in other.ids.drain(..).zip(other.values.drain(..)) {
            other.slots.remove(old_id.typed());
            new_ids.insert(old_id, self.push(value));
        }
        for value in &mut self.values[first_moved..] {
            value.update_id(&new_ids);
        }
        new_ids
    }
}

impl<T, Gen: GenerationalIndex> Capacity<T> for GenSeqDense<T, Gen> {
    #[inline(always)]
    fn capacity(&self) -> usize {
        self.values.capacity()
    }
}
impl<T, Gen: GenerationalIndex> WithCapacity for GenSeqDense<T, Gen> {
    type Param = ();
    fn with_capacity_and_param(capacity: usize, _: Self::Param) -> Self {
        let mut dense = Self::new();
        dense.reserve(capacity);
        dense
    }
}
impl<T, Gen: GenerationalIndex> Reserve<T> for GenSeqDense<T, Gen> {
    type Error = std::collections::TryReserveError;

    fn try_reserve(&mut self, additional: usize) -> Result<(), Self::Error> {
        self.slots.try_reserve(additional)?;
        self.ids.try_reserve(additional)?;
        self.values.try_reserve(additional)
    }
    fn try_reserve_exact(&mut self, additional: usize) -> Result<(), Self::Error> {
        self.slots.try_reserve_exact(additional)?;
        self.ids.try_reserve_exact(additional)?;
        self.values.try_reserve_exact(additional)
    }
}
impl<T, Gen: GenerationalIndex> Shrink<T> for GenSeqDense<T, Gen> {
    fn shrink_to_fit(&mut self) {
        self.slots.shrink_to_fit();
        self.ids.shrink_to_fit();
        self.values.shrink_to_fit();
    }
    fn shrink_to(&mut self, min_capacity: usize) {
        self.slots.shrink_to(min_capacity);
        self.ids.shrink_to(min_capacity);
        self.values.shrink_to(min_capacity);
    }
}

impl<T, Gen: GenerationalIndex> Collection<T> for GenSeqDense<T, Gen> {
    type Ref<'a>
        = &'a T
    where
        Self: 'a,
        T: 'a;
}
impl<T, Gen: GenerationalIndex> CollectionMut<T> for GenSeqDense<T, Gen> {
    type RefMut<'a>
        = &'a mut T
    where
        Self: 'a,
        T: 'a;
}
impl<T, Gen: GenerationalIndex> CollectionBijective for GenSeqDense<T, Gen> {}
impl<T, Gen: GenerationalIndex> CollectionPushStableKey for GenSeqDense<T, Gen> {}
impl<T, Gen: GenerationalIndex> CollectionRemoveStableKey for GenSeqDense<T, Gen> {}
impl<T, Gen: GenerationalIndex> CollectionGetMutStableKey for GenSeqDense<T, Gen> {}

/// The error of a slot (a [`GenSeqError`] about `usize`), about `T`.
fn slot_error<T, Gen: GenerationalIndex>(error: GenSeqError<usize, Gen>) -> GenSeqError<T, Gen> {
    match error {
        GenSeqError::IndexOutOfBounds(error) => GenSeqError::IndexOutOfBounds(error),
        GenSeqError::WrongGeneration(error) => GenSeqError::WrongGeneration(GenSeqWrongGeneration::new(error.got, error.expected)),
        GenSeqError::Saturated(index) => GenSeqError::Saturated(index),
    }
}

/// Get, TryGet, GetMut, TryGetMut, GetManyMut and Remove by an id, typed or untyped (converted to a typed one).
macro_rules! impl_by_id {
    ($id:ty, |$i:ident| $typed:expr) => {
        impl<T, Gen: GenerationalIndex> CollectionIndex<$id> for GenSeqDense<T, Gen> {
            type Output = T;
            type Ref<'a>
                = &'a T
            where
                Self: 'a,
                T: 'a;
        }
        impl<T, Gen: GenerationalIndex> CollectionIndexMut<$id> for GenSeqDense<T, Gen> {
            type OutputMut = T;
            type RefMut<'a>
                = &'a mut T
            where
                Self: 'a,
                T: 'a;
        }
        impl<T, Gen: GenerationalIndex> Get<$id> for GenSeqDense<T, Gen> {
            fn get<'a>(&'a self, $i: $id) -> Option<&'a T>
            where
                T: 'a,
            {
                let id: GenIDOf<T, Gen> = $typed;
                self.values.get(*self.slots.get(id.typed())?)
            }
        }
        impl<T, Gen: GenerationalIndex> TryGet<$id> for GenSeqDense<T, Gen> {
            type Error = GenSeqError<T, Gen>;
            fn try_get<'a>(&'a self, $i: $id) -> Result<&'a T, Self::Error>
            where
                T: 'a,
            {
                let id: GenIDOf<T, Gen> = $typed;
                let position = *self.slots.try_get(id.typed()).map_err(slot_error)?;
                Ok(&self.values[position])
            }
        }
        impl<T, Gen: GenerationalIndex> GetMut<$id> for GenSeqDense<T, Gen> {
            fn get_mut<'a>(&'a mut self, $i: $id) -> Option<&'a mut T>
            where
                T: 'a,
            {
                let id: GenIDOf<T, Gen> = $typed;
                self.values.get_mut(*self.slots.get(id.typed())?)
            }
        }
        impl<T, Gen: GenerationalIndex> TryGetMut<$id> for GenSeqDense<T, Gen> {
            fn try_get_mut<'a>(&'a mut self, $i: $id) -> Result<&'a mut T, Self::Error>
            where
                T: 'a,
            {
                let id: GenIDOf<T, Gen> = $typed;
                let position = *self.slots.try_get(id.typed()).map_err(slot_error)?;
                Ok(&mut self.values[position])
            }
        }
        impl<T, Gen: GenerationalIndex> GetManyMut<$id> for GenSeqDense<T, Gen> {
            fn try_get_many_mut<'a, const N: usize>(&'a mut self, ids: [$id; N]) -> Result<[&'a mut T; N], ManyMutError>
            where
                T: 'a,
            {
                let mut positions = [0; N];
                for (position, $i) in positions.iter_mut().zip(ids) {
                    let id: GenIDOf<T, Gen> = $typed;
                    *position = *self.slots.get(id.typed()).ok_or(ManyMutError::IndexOutOfBounds)?;
                }
                self.values.as_mut_slice().get_disjoint_mut(positions)
            }
        }
        impl<T, Gen: GenerationalIndex> Remove<$id> for GenSeqDense<T, Gen> {
            type Output = T;
            fn remove(&mut self, $i: $id) -> Option<T> {
                let id: GenIDOf<T, Gen> = $typed;
                let position = self.slots.remove(id.typed())?;
                self.ids.swap_remove(position);
                let value = self.values.swap_remove(position);
                if let Some(&moved) = self.ids.get(position) {
                    *self.slots.get_mut(moved.typed()).expect("live dense value has a slot") = position;
                }
                Some(value)
            }
        }
        impl<T, Gen: GenerationalIndex> Index<$id> for GenSeqDense<T, Gen> {
            type Output = T;
            #[track_caller]
            fn index(&self, id: $id) -> &T {
                self.get(id).expect("invalid generational ID")
            }
        }
        impl<T, Gen: GenerationalIndex> IndexMut<$id> for GenSeqDense<T, Gen> {
            #[track_caller]
            fn index_mut(&mut self, id: $id) -> &mut T {
                self.get_mut(id).expect("invalid generational ID")
            }
        }
    };
}
impl_by_id!(GenIDOf<T, Gen>, |id| id);
impl_by_id!(UntypedGenIDOf<Gen>, |id| id.typed::<T>());

impl<T, Gen: GenerationalIndex> IntoIterator for GenSeqDense<T, Gen> {
    type Item = (GenIDOf<T, Gen>, T);
    type IntoIter = core::iter::Zip<std::vec::IntoIter<GenIDOf<T, Gen>>, std::vec::IntoIter<T>>;
    fn into_iter(self) -> Self::IntoIter {
        self.ids.into_iter().zip(self.values)
    }
}

impl<'a, T, Gen: GenerationalIndex> IntoIterator for &'a GenSeqDense<T, Gen> {
    type Item = (GenIDOf<T, Gen>, &'a T);
    type IntoIter = core::iter::Zip<core::iter::Copied<core::slice::Iter<'a, GenIDOf<T, Gen>>>, core::slice::Iter<'a, T>>;
    fn into_iter(self) -> Self::IntoIter {
        self.ids.iter().copied().zip(&self.values)
    }
}

impl<'a, T, Gen: GenerationalIndex> IntoIterator for &'a mut GenSeqDense<T, Gen> {
    type Item = (GenIDOf<T, Gen>, &'a mut T);
    type IntoIter = core::iter::Zip<core::iter::Copied<core::slice::Iter<'a, GenIDOf<T, Gen>>>, core::slice::IterMut<'a, T>>;
    fn into_iter(self) -> Self::IntoIter {
        self.ids.iter().copied().zip(&mut self.values)
    }
}

/// A disjoint borrow of a dense generational collection.
pub struct GenSeqDenseDisjointMut<'a, T, Gen: GenerationalIndex> {
    slots: &'a GenVecOf<usize, Gen>,
    ids: &'a [GenIDOf<T, Gen>],
    /// The exclusively borrowed values. Every access is bounds checked by the slice.
    values: &'a [UnsafeCell<T>],
    given: HashSet<usize>,
}

impl<'a, T, Gen: GenerationalIndex> GenSeqDenseDisjointMut<'a, T, Gen> {
    fn new(slots: &'a GenVecOf<usize, Gen>, ids: &'a [GenIDOf<T, Gen>], values: &'a mut [T]) -> Self {
        // SAFETY: `UnsafeCell<T>` is `repr(transparent)` over `T`, so `[T]` and `[UnsafeCell<T>]` have the same layout.
        // The `&'a mut` is consumed: nothing else can access the values while this borrow lives.
        let values = unsafe { &*(values as *mut [T] as *const [UnsafeCell<T>]) };
        Self {
            slots,
            ids,
            values,
            given: HashSet::new(),
        }
    }
}

impl<'a, T, Gen: GenerationalIndex> GenDisjointMut<'a, T, Gen> for GenSeqDenseDisjointMut<'a, T, Gen> {
    fn get_from_index(&self, slot: usize) -> Option<&T> {
        let position = *self.slots.get_from_index(slot)?;
        if self.given.contains(&position) {
            return None;
        }
        let cell = self.values.get(position)?;
        // SAFETY: this position was never given, so no `&mut` to it exists.
        // A later `get_mut_from_index` needs `&mut self`, so it can't be given while this `&T` lives.
        Some(unsafe { &*UnsafeCell::get(cell) })
    }

    fn get_id_from_index(&self, slot: usize) -> Option<GenIDOf<T, Gen>> {
        let position = *self.slots.get_from_index(slot)?;
        if self.given.contains(&position) {
            return None;
        }
        self.ids.get(position).copied()
    }

    fn get_mut_from_index(&mut self, slot: usize) -> Option<(GenIDOf<T, Gen>, &'a mut T)> {
        let position = *self.slots.get_from_index(slot)?;
        let cell = self.values.get(position)?;
        let id = *self.ids.get(position)?;
        if !self.given.insert(position) {
            return None;
        }
        // SAFETY: each position is given at most once (`given`), and a given position is never read again,
        // so this `&'a mut` is the only reference to the value for the rest of the borrow.
        Some((id, unsafe { &mut *UnsafeCell::get(cell) }))
    }
}

impl<T, Gen: GenerationalIndex> GenStorage<T, Gen> for GenSeqDense<T, Gen> {
    type Iter<'a>
        = <&'a Self as IntoIterator>::IntoIter
    where
        T: 'a;
    type IterMut<'a>
        = <&'a mut Self as IntoIterator>::IntoIter
    where
        T: 'a;
    type DisjointMut<'a>
        = GenSeqDenseDisjointMut<'a, T, Gen>
    where
        T: 'a;

    fn get_value(&self, id: GenIDOf<T, Gen>) -> Option<&T> {
        self.get(id)
    }
    fn get_value_mut(&mut self, id: GenIDOf<T, Gen>) -> Option<&mut T> {
        self.get_mut(id)
    }
    fn try_get_many_values_mut<const N: usize>(&mut self, ids: [GenIDOf<T, Gen>; N]) -> Result<[&mut T; N], ManyMutError> {
        self.try_get_many_mut(ids)
    }
    fn slot_count(&self) -> usize {
        self.slots.values.len()
    }
    fn get_from_index(&self, slot: usize) -> Option<&T> {
        self.values.get(*self.slots.get_from_index(slot)?)
    }
    fn index_to_id(&self, slot: usize) -> GenIDOf<T, Gen> {
        self.slots.index_to_id(slot).typed()
    }
    fn iter(&self) -> Self::Iter<'_> {
        self.into_iter()
    }
    fn iter_mut(&mut self) -> Self::IterMut<'_> {
        self.into_iter()
    }
    fn disjoint_mut(&mut self) -> Self::DisjointMut<'_> {
        GenSeqDenseDisjointMut::new(&self.slots, &self.ids, &mut self.values)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swap_remove_preserves_live_ids_and_reuses_vacant_slots() {
        let mut dense = GenSeqDense::<i32>::with_capacity(3);
        let first = dense.push(10);
        let removed = dense.push(20);
        let last = dense.push(30);

        assert_eq!(dense.remove(removed), Some(20));
        assert_eq!(dense.values(), &[10, 30]);
        assert_eq!(dense.get(last), Some(&30));
        let replacement = dense.push(40);
        assert_eq!(replacement.index(), removed.index());
        assert_ne!(replacement, removed);
        assert_eq!(dense.get(removed), None);
        assert!(dense.try_get(removed).is_err());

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
        let next = dense.push(50);
        assert!([first, removed, last, replacement].into_iter().all(|id| dense.get(id).is_none()));
        assert_eq!(dense.get(next), Some(&50));
    }

    /// A value that refers to another one.
    struct Node {
        value: u32,
        next: GenIDOf<Node>,
    }
    impl GenIDUpdate<Node, Generation> for Node {
        fn update_id<U: GenIDUpdater<Node, Generation>>(&mut self, updater: &U) {
            self.next.update_id(updater);
        }
    }

    #[test]
    fn merge_moves_the_values_and_updates_the_ids_they_hold() {
        let mut nodes = GenSeqDense::<Node>::new();
        let first = nodes.push(Node { value: 1, next: GenIDOf::NULL });
        let mut other = GenSeqDense::<Node>::new();
        let a = other.push(Node { value: 2, next: GenIDOf::NULL });
        let b = other.push(Node { value: 3, next: a });

        let new_ids = nodes.merge(&mut other);

        assert_eq!(nodes.values().iter().map(|node| node.value).collect::<Vec<_>>(), [1, 2, 3]);
        let (mut new_a, mut new_b) = (a, b);
        new_a.update_id(&new_ids);
        new_b.update_id(&new_ids);
        assert_eq!(nodes[first].value, 1);
        assert_eq!((nodes[new_a].value, nodes[new_b].value), (2, 3));
        assert_eq!(nodes[new_b].next, new_a);

        // The other one is empty, its old IDs stay invalid once it is used again.
        assert_eq!(other.len(), 0);
        other.push(Node { value: 4, next: GenIDOf::NULL });
        assert!(other.get(a).is_none() && other.get(b).is_none());
    }
}
