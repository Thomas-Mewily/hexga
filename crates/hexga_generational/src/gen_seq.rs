use super::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{GenVec, GenVecOf, GenView, GenViewMut};
}

pub mod traits {
    pub use super::{CollectToGenVec, GenIDUpdate, GenIDUpdater, GenSeqEntryIntoValue};
}

pub type GenVec<T, A = AllocGlobal> = GenVecOf<T, Generation, A>;
/// A [`GenVec`] with any generation type.
pub type GenVecOf<T, Gen = Generation, A = AllocGlobal> = GenSeq<T, Gen, Vec<Entry<T, Gen>, A>>;
pub type GenView<'a, T> = GenSeq<T, Generation, &'a [Entry<T, Generation>]>;
pub type GenViewMut<'a, T> = GenSeq<T, Generation, &'a mut [Entry<T, Generation>]>;

#[cfg(feature = "serde")]
pub type GenArrayVec<T, const N: usize> = GenSeq<T, Generation, hexga_array_vec::ArrayVec<Entry<T, Generation>, N>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum EntryValue<T> {
    Occupied(T),
    /// Next free entry.
    ///
    /// All Vacant entries form a linked list, where the last one point to usize::MAX.
    Vacant(usize),
}

impl<T> EntryValue<T> {
    pub fn get(&self) -> Option<&T> {
        if let Self::Occupied(v) = self { Some(v) } else { None }
    }
    pub fn get_mut(&mut self) -> Option<&mut T> {
        if let Self::Occupied(v) = self { Some(v) } else { None }
    }

    /// Panic is the entry is free
    pub(crate) fn take_and_set_vacant_unchecked(&mut self, free_head: usize) -> T {
        match std::mem::replace(self, EntryValue::Vacant(free_head)) {
            EntryValue::Occupied(value) => value,
            EntryValue::Vacant(_) => panic!("Entry was already free"),
        }
    }

    pub fn is_vacant(&self) -> bool {
        matches!(self, Self::Vacant(_))
    }
    pub fn is_occupied(&self) -> bool {
        matches!(self, Self::Occupied(_))
    }

    pub fn into_value(self) -> Option<T> {
        match self {
            EntryValue::Occupied(v) => Some(v),
            EntryValue::Vacant(_) => None,
        }
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Entry<T, Gen = Generation>
where
    Gen: GenerationalIndex,
{
    pub(crate) value: EntryValue<T>,
    #[cfg_attr(feature = "serde", serde(rename = "gen"))]
    generation: Gen,
}

impl<T, Gen> std::fmt::Debug for Entry<T, Gen>
where
    T: std::fmt::Debug,
    Gen: GenerationalIndex + std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut tuple = f.debug_tuple("");
        match self.value() {
            Some(value) => tuple.field(value),
            None => tuple.field(&"_"),
        };
        tuple.field(&gen_id::GenerationDebug(self.generation)).finish()
    }
}

impl<T, Gen> From<(EntryValue<T>, Gen)> for Entry<T, Gen>
where
    Gen: GenerationalIndex,
{
    fn from((value, generation): (EntryValue<T>, Gen)) -> Self {
        Self::new(value, generation)
    }
}
impl<T, Gen> From<Entry<T, Gen>> for (EntryValue<T>, Gen)
where
    Gen: GenerationalIndex,
{
    fn from(entry: Entry<T, Gen>) -> Self {
        (entry.value, entry.generation)
    }
}

impl<T, Gen> Entry<T, Gen>
where
    Gen: GenerationalIndex,
{
    pub(crate) fn new(value: EntryValue<T>, generation: Gen) -> Self {
        Self { value, generation }
    }
    pub fn generation(&self) -> Gen {
        self.generation
    }

    pub fn have_value(&self) -> bool {
        self.value().is_some()
    }

    pub fn value(&self) -> Option<&T> {
        self.value.get()
    }
    pub fn value_mut(&mut self) -> Option<&mut T> {
        self.value.get_mut()
    }

    pub fn is_vacant(&self) -> bool {
        self.value.is_vacant()
    }
    pub fn is_occupied(&self) -> bool {
        self.value.is_occupied()
    }

    pub fn into_value(self) -> Option<T> {
        self.value.into_value()
    }
    pub fn into_value_and_gen(self) -> (Option<T>, Gen) {
        (self.value.into_value(), self.generation)
    }

    pub fn get_id(&self, index: usize) -> GenIDOf<T, Gen> {
        GenIDOf::from_index_and_generation(index, self.generation())
    }

    pub fn increment_generation(&mut self) -> bool {
        if self.can_increment_generation() {
            self.generation.increment();
            true
        } else {
            false
        }
    }
    pub fn can_increment_generation(&self) -> bool {
        self.generation.can_increment()
    }

    pub fn decrement_generation(&mut self) -> bool {
        if self.can_decrement_generation() {
            self.generation.decrement();
            true
        } else {
            false
        }
    }
    pub fn can_decrement_generation(&self) -> bool {
        self.generation.can_decrement()
    }

    pub fn is_generation_saturated(&self) -> bool {
        !self.can_increment_generation()
    }
}

#[derive(Clone, Copy)]
pub struct GenSeq<T, Gen = Generation, C = Vec<Entry<T, Gen>>>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    pub(crate) values: C,
    /// The first index of the slot that is None.
    /// usize::MAX if all slot are used
    free: usize,
    len: usize,
    phantom: PhantomData<(T, Gen)>,
}

impl<T, C, Gen> Debug for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    T: Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.entries()).finish()
    }
}

impl<T, C, Gen> Eq for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    T: PartialEq,
{
}

impl<T, C, Gen> Hash for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    T: Hash,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.len.hash(state);

        if !Gen::OVERFLOW_BEHAVIOR.is_wrapping() {
            self.values.as_ref().hash(state);
            self.free.hash(state);
        } else {
            for (id, value) in self.iter() {
                id.generation().hash(state);
                value.hash(state);
            }
        }
    }
}

impl<T, C, C2, Gen> PartialEq<GenSeq<T, Gen, C2>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    C2: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    T: PartialEq,
{
    fn eq(&self, other: &GenSeq<T, Gen, C2>) -> bool {
        let view = self.values.as_ref();
        let other_view = other.values.as_ref();

        if !Gen::OVERFLOW_BEHAVIOR.is_wrapping() {
            self.len == other.len && view == other_view && self.free == other.free
        } else {
            /*
                We can't know if the gen vec is new or if the gen vec just wrapped arround.

                Those two are equal: (Assuming Gen::MIN value is 0)
                A: GenSeq { entry: [Entry { value: Next(18446744073709551615), generation: 0 }], free: 0, len: 0 }
                B: GenSeq { entry: [], free: 18446744073709551615, len: 0 }

                Both can represent unused wrapped gen vec.

                doing :

                let id = B.insert(10);
                B.rollback_insert(id);

                will put A in the same equal state/representation as B.


                But these 2 are different, because that generation was already used.

                X: GenSeq { entry: [Entry { value: Next(18446744073709551615), generation: 1 }], free: 0, len: 0 }
                Y: GenSeq { entry: [], free: 18446744073709551615, len: 0 }
            */

            if self.len != other.len {
                return false;
            }
            if self.free == other.free {
                return *view == *other_view;
            }
            if !(self.free.is_max() ^ other.free.is_max()) {
                return false;
            }

            if self.free.is_max() {
                if view.len() + 1 != other_view.len() {
                    return false;
                }
                let mid = other.free;
                debug_assert!(!mid.is_max());

                let entry = other.get_entry_from_index(mid).unwrap();
                let EntryValue::Vacant(f) = entry.value else {
                    return false;
                };
                if !f.is_max() || !entry.generation().is_min() {
                    return false;
                }

                let self_left = &view[0..mid];
                let self_right = &view[mid..];

                let other_left = &other_view[0..mid];
                let other_right = &other_view[mid + 1..];

                self_left == other_left && self_right == other_right
            } else if other.free.is_max() {
                if other_view.len() + 1 != view.len() {
                    return false;
                }
                let mid = self.free;
                debug_assert!(!mid.is_max());

                let entry = self.get_entry_from_index(mid).unwrap();
                let EntryValue::Vacant(f) = entry.value else {
                    return false;
                };
                if !f.is_max() || !entry.generation().is_min() {
                    return false;
                }

                let other_left = &other_view[0..mid];
                let other_right = &other_view[mid..];

                let self_left = &view[0..mid];
                let self_right = &view[mid + 1..];

                other_left == self_left && other_right == self_right
            } else {
                unreachable!()
            }
        }
    }
}

impl<T, C, Gen> GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    pub fn try_from_raw_parts(values: C, free: usize) -> Result<Self, String>
    where
        C: AsRef<[Entry<T, Gen>]>,
    {
        let view = values.as_ref();
        let len = view.iter().filter(|s| s.have_value()).count();

        if view.len() == usize::MAX {
            return Err("GenSeq: the last usize value is used for null in a GenSeq and cannot be used".to_owned());
        }

        let nb_use = len;
        let mut nb_free = view.len() - nb_use;
        let mut cur_free = free;

        if nb_free != 0 {
            loop {
                let Some(next_entry) = view.get(cur_free) else {
                    return Err(format!("GenSeq: entry {:?} is out of range", cur_free));
                };
                let EntryValue::Vacant(f) = next_entry.value else {
                    return Err(format!("GenSeq: entry {:?} was not free", cur_free));
                };

                // This is super important to check if there is no cycle in the free list.
                // Any invalid EntryValue::Free(index) can lead to crash

                if f == usize::MAX {
                    if nb_free == 1
                    // last free index, should point to nothings/usize::MAX
                    {
                        break;
                    }
                    // not the last free index, should point to the next one
                    return Err(format!("GenSeq: invalid free head {:?} at {:?}", f, cur_free));
                }
                cur_free = f;
                nb_free -= 1;

                if nb_free == 0 {
                    return Err(format!("GenSeq: last value at index {cur_free} should point to nothings and not {f}"));
                }
            }
        } else {
            if free.is_not_max() {
                return Err(format!("GenSeq: invalid next {free} in a fully used genseq")); // should be max value
            }
        }

        Ok(unsafe { Self::from_raw_parts_unchecked(values, free, len) })
    }

    pub unsafe fn from_raw_parts_unchecked(values: C, free: usize, len: usize) -> Self {
        Self {
            values,
            free,
            len,
            phantom: PhantomData,
        }
    }
}

impl<T, Gen, C> Default for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    C: Default,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<T, Gen, C> GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    pub fn new() -> Self
    where
        C: Default,
    {
        Self {
            values: ___(),
            free: usize::MAX,
            len: 0,
            phantom: PhantomData,
        }
    }
    /*
    pub fn with_capacity(capacity: usize) -> Self { Self { values: Vec::with_capacity(capacity), free: usize::MAX, len: 0 }}

    pub fn capacity(&self) -> usize { self.values.capacity() }
    pub fn shrink_to_fit(mut self) { self.values.shrink_to_fit(); }
    */

    /// Clears the [`GenSeq`], removing all elements and resetting all [`GenID`] values.
    ///
    /// After calling this method, any previous [`GenID`] is no longer valid (not enforced) and
    /// **must** not be used, as doing so may lead to undefined behavior.
    pub fn clear(&mut self)
    where
        C: Clear,
    {
        self.free = usize::MAX;
        self.len = 0;
        self.values.clear();
    }
}

impl<T, Gen, C> GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    #[inline(always)]
    pub fn as_ref(&self) -> GenSeq<T, Gen, &[Entry<T, Gen>]> {
        self.into()
    }

    #[inline(always)]
    pub fn get_entry_from_index(&self, index: usize) -> Option<&Entry<T, Gen>> {
        self.values.as_ref().get(index)
    }

    #[inline(always)]
    pub fn get_from_index(&self, index: usize) -> Option<&T> {
        self.get_entry_from_index(index).and_then(|s| s.value())
    }

    #[inline(always)]
    pub fn get_entry(&self, id: GenIDOf<T, Gen>) -> Option<&Entry<T, Gen>> {
        self.get_entry_from_index(id.index()).filter(|v| v.generation() == id.generation())
    }

    #[inline(always)]
    pub fn get(&self, id: GenIDOf<T, Gen>) -> Option<&T> {
        self.get_entry(id).and_then(|v| v.value())
    }

    /// Return a valid [`GenID`] to the current index or return [`GenIDOf::NULL`] if the index is outside the range
    pub fn index_to_id(&self, index: usize) -> GenIDOf<T, Gen> {
        self.get_entry_from_index(index).map(|v| v.get_id(index)).unwrap_or(GenIDOf::NULL)
    }

    pub fn entries(&self) -> impl DoubleEndedIterator<Item = &Entry<T, Gen>> + FusedIterator {
        self.values.as_ref().iter()
    }

    pub const fn len(&self) -> usize {
        self.len
    }

    pub fn iter(&self) -> Iter<'_, T, Gen> {
        self.into_iter()
    }

    pub fn ids(&self) -> impl Iterator<Item = GenIDOf<T, Gen>> {
        self.into_iter().map(|(id, _val)| id)
    }

    pub fn values(&self) -> impl Iterator<Item = &T> {
        self.iter().map(|(_, val)| val)
    }

    pub fn into_ids(self) -> impl Iterator<Item = GenIDOf<T, Gen>>
    where
        C: IntoIterator<Item = Entry<T, Gen>>,
    {
        self.into_iter().map(|(id, _val)| id)
    }
    pub fn into_values(self) -> impl Iterator<Item = T>
    where
        C: IntoIterator<Item = Entry<T, Gen>>,
    {
        self.into_iter().map(|(_id, val)| val)
    }

    /// Iter over all entry index, including the free/unused one.
    ///
    /// The correct way to iterate over all entry index.
    ///
    /// Use this instead of `0..gen_seq.len()` (wrong).
    pub fn iter_index(&self) -> impl Iterator<Item = usize> + 'static {
        0..self.values.as_ref().len()
    }

    pub fn to_owned(&self) -> GenSeq<T, Gen, C::Owned>
    where
        C: ToOwned,
        C::Owned: AsRef<[Entry<T, Gen>]>,
    {
        GenSeq {
            values: self.values.to_owned(),
            free: self.free,
            len: self.len,
            phantom: PhantomData,
        }
    }
}

impl<T, Gen, C> GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    #[inline(always)]
    pub fn as_mut(&mut self) -> GenSeq<T, Gen, &mut [Entry<T, Gen>]> {
        self.into()
    }

    /// Mutable access to several values at once, by index, in any order: each index is given only once.
    pub fn disjoint_mut(&mut self) -> GenSeqDisjointMut<'_, T, Gen> {
        let entries = self.values.as_mut();
        GenSeqDisjointMut {
            len: entries.len(),
            entries: entries.as_mut_ptr(),
            given: std::collections::HashSet::new(),
            phantom: PhantomData,
        }
    }

    /// Removes all elements from the [`GenSeq`] and invalidates all existing [`GenID`] (enforced).
    pub fn remove_all(&mut self) {
        for (index, v) in self.values.as_mut().iter_mut().enumerate() {
            if v.have_value() {
                if v.increment_generation() {
                    v.value = EntryValue::Vacant(self.free);
                    self.free = index;
                } else {
                    v.value = EntryValue::Vacant(usize::MAX);
                }
            }
        }
        self.len = 0;
    }

    pub fn rollback_insert(&mut self, id: GenIDOf<T, Gen>) -> Result<T, ()>
    where
        C: Pop<Entry<T, Gen>>,
    {
        let index = id.index();
        let free = self.free;

        let entry_len = self.values.as_ref().len();

        let Some(entry) = self.get_entry_mut_from_index(index) else {
            return Err(());
        };
        if entry.value.is_vacant() {
            return Err(());
        }

        if free.is_max() && index + 1 != entry_len {
            return Err(());
        }

        let can_not_decrease = !entry.can_decrement_generation();
        let val = entry.value.take_and_set_vacant_unchecked(free);
        self.len -= 1;

        if free.is_max() && can_not_decrease {
            self.values.pop().ok_or(())?;
        } else {
            self.free = index;
        }

        Ok(val)
    }

    pub fn try_insert_cyclic<F>(&mut self, init: F) -> Result<GenIDOf<T, Gen>, C::Error>
    where
        F: FnOnce(GenIDOf<T, Gen>) -> T,
        C: TryPush<Entry<T, Gen>>,
    {
        self.len += 1;

        if self.free == usize::MAX {
            let index = self.values.as_ref().len();

            // The last index is used for the null() key
            assert!(index != usize::MAX, "How you didn't run out of memory before ?"); // ZST ?

            let generation = Gen::MIN;
            let id = GenIDOf::from_index_and_generation(index, generation);
            self.values.try_push(Entry {
                value: EntryValue::Occupied(init(id)),
                generation,
            })?;
            return Ok(id);
        }

        let values = self.values.as_mut();

        let EntryValue::Vacant(next_free_index) = values[self.free].value else {
            unreachable!();
        };
        let free = self.free;
        self.free = next_free_index;
        let id = GenIDOf::from_index_and_generation(free, values[free].generation);
        values[free].value = EntryValue::Occupied(init(id));
        Ok(id)
    }

    #[inline(always)]
    pub fn try_insert(&mut self, value: T) -> Result<GenIDOf<T, Gen>, C::Error>
    where
        C: TryPush<Entry<T, Gen>>,
    {
        self.try_insert_cyclic(|_| value)
    }

    #[track_caller]
    pub fn insert_cyclic<F>(&mut self, init: F) -> GenIDOf<T, Gen>
    where
        F: FnOnce(GenIDOf<T, Gen>) -> T,
        C: Push<Entry<T, Gen>>,
    {
        self.len += 1;

        if self.free == usize::MAX {
            let index = self.values.as_ref().len();

            // The last index is used for the null() key
            assert!(index != usize::MAX, "How you didn't run out of memory before ?"); // ZST ?

            let generation = Gen::MIN;
            let id = GenIDOf::from_index_and_generation(index, generation);
            self.values.push(Entry {
                value: EntryValue::Occupied(init(id)),
                generation,
            });
            return id;
        }

        let values = self.values.as_mut();

        let EntryValue::Vacant(next_free_index) = values[self.free].value else {
            unreachable!();
        };
        let free = self.free;
        self.free = next_free_index;
        let id = GenIDOf::from_index_and_generation(free, values[free].generation);
        values[free].value = EntryValue::Occupied(init(id));
        id
    }

    #[inline(always)]
    #[track_caller]
    pub fn insert(&mut self, value: T) -> GenIDOf<T, Gen>
    where
        C: Push<Entry<T, Gen>>,
    {
        self.insert_cyclic(|_| value)
    }

    // Do not expose, having a &mut Entry<T,Gen> allow to mutate the Occupied/Vacant state of the entry, breaking invariant
    #[inline(always)]
    pub(crate) fn get_entry_mut_from_index(&mut self, index: usize) -> Option<&mut Entry<T, Gen>> {
        self.values.as_mut().get_mut(index)
    }

    #[inline(always)]
    pub fn get_mut_from_index(&mut self, index: usize) -> Option<&mut T> {
        self.get_entry_mut_from_index(index).and_then(|s| s.value_mut())
    }

    // Do not expose, having a &mut Entry<T,Gen> allow to mutate the Occupied/Vacant state of the entry, breaking invariant
    #[inline(always)]
    pub(crate) fn get_entry_mut(&mut self, id: GenIDOf<T, Gen>) -> Option<&mut Entry<T, Gen>> {
        self.get_entry_mut_from_index(id.index()).filter(|v| v.generation() == id.generation())
    }

    #[inline(always)]
    pub fn get_mut(&mut self, id: GenIDOf<T, Gen>) -> Option<&mut T> {
        self.get_entry_mut(id).and_then(|v| v.value_mut())
    }

    /// The operation that once done just after an [`Self::remove_from_index`], put this data structure in the same state as before
    pub fn rollback_remove_index(&mut self, index: usize, value: T) -> Result<(), ()> {
        let mut head = self.free;
        let entry = self.get_entry_mut_from_index(index).ok_or(())?;
        let EntryValue::Vacant(f) = entry.value else {
            return Err(());
        };
        let free = f;

        if f.is_not_max() {
            if head != index {
                return Err(());
            }
            head = free;
            if !entry.decrement_generation() {
                return Err(());
            }
        } else {
            // Entry don't have a next free entry
            if head == index {
                head = usize::MAX;
                if !entry.decrement_generation() {
                    return Err(());
                }
            } else if !entry.is_generation_saturated() {
                return Err(());
            }
        }

        entry.value = EntryValue::Occupied(value);

        self.free = head;
        self.len += 1;

        Ok(())
    }

    pub fn remove_from_index(&mut self, index: usize) -> Option<T> {
        let head = self.free;

        let Some(entry) = self.get_entry_mut_from_index(index) else {
            return None;
        };
        if entry.value.is_vacant() {
            return None;
        }

        let val = entry.value.take_and_set_vacant_unchecked(head);

        if entry.increment_generation() {
            self.free = index;
        } else {
            entry.value = EntryValue::Vacant(usize::MAX);
        }
        self.len -= 1;

        Some(val)
    }

    pub fn rollback_remove(&mut self, id: GenIDOf<T, Gen>, value: T) -> Result<(), ()> {
        // TODO: missing some check to see if the last operation removal was done with the same id
        self.rollback_remove_index(id.index(), value)
    }

    pub fn remove(&mut self, id: GenIDOf<T, Gen>) -> Option<T> {
        self.get(id)?;
        self.remove_from_index(id.index())
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, T, Gen> {
        self.into_iter()
    }
    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.iter_mut().map(|(_, val)| val)
    }

    /// Retains only the elements specified by the predicate.
    ///
    /// In other words, remove all pairs `(id, v)` for which `f(id, &v)` returns `false`. The elements are visited in unsorted (and unspecified) order.
    pub fn retain<F>(&mut self, mut f: F)
    where
        F: FnMut(GenIDOf<T, Gen>, &T) -> bool,
    {
        self.retain_mut(|id, elem| f(id, elem));
    }

    /// Retains only the elements specified by the predicate.
    ///
    /// In other words, remove all pairs `(id, v)` for which `f(id, &mut v)` returns `false`. The elements are visited in unsorted (and unspecified) order.
    pub fn retain_mut<F>(&mut self, mut f: F)
    where
        F: FnMut(GenIDOf<T, Gen>, &mut T) -> bool,
    {
        for index in self.iter_index() {
            let entry = self.get_entry_mut_from_index(index).unwrap();
            let id = entry.get_id(index);
            let Some(v) = entry.value_mut() else {
                continue;
            };
            if !f(id, v) {
                self.remove_from_index(index);
            }
        }
    }
}

// TODO: impl TryFromIterator cleanely when try_collect will be stablized
/*
impl<T, C, Gen> TryFromIterator<T> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: IGeneration,
    C: TryFromIterator<Entry<T, Gen>>,
    // TODO: remove these bound when try_collect() will be stabilized
    C: TryPush<Entry<T, Gen>> + WithCapacity,
    <C as WithCapacity>::Param : Default
{
    type Error = CapacityFullError<(C,<C as TryPush<Entry<T, Gen>>>::Error)>; //<C as TryFromIter<Entry<T, Gen>>>::Error;

    fn try_from_iter<It: IntoIterator<Item = T>>(iter: It) -> Result<Self, Self::Error>
    {
        let it = iter.into_iter();
        let mut values = C::with_capacity(it.size_hint().0);

        let mut len = 0;
        for v in it
        {
            len += 1;
            match values.try_push(Entry::new(EntryValue::Occupied(v), Gen::MIN))
            {
                Ok(_) => {},
                Err(err) => { return Err(CapacityFullError::new((values, err))); },
            }
        }

        Ok(Self {
            values,
            free: usize::MAX,
            len,
            phantom: PhantomData,
        })
        /*
        let values: C = iter
            .into_iter()
            .map(|v| Entry::new(EntryValue::Occupied(v), Gen::MIN))
            .try_collect()?;

        let len = values.as_ref().len();
        Ok(Self {
            values,
            free: usize::MAX,
            len,
            phantom: PhantomData,
        })
        */
    }
}
*/

impl<T, C, Gen> Index<UntypedGenIDOf<Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type Output = T;
    #[track_caller]
    #[inline(always)]
    fn index(&self, index: UntypedGenIDOf<Gen>) -> &Self::Output {
        self.index(index.typed())
    }
}
impl<T, C, Gen> IndexMut<UntypedGenIDOf<Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    #[track_caller]
    #[inline(always)]
    fn index_mut(&mut self, index: UntypedGenIDOf<Gen>) -> &mut Self::Output {
        self.index_mut(index.typed())
    }
}

impl<T, C, Gen> Index<GenIDOf<T, Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type Output = T;
    #[track_caller]
    #[inline(always)]
    fn index(&self, index: GenIDOf<T, Gen>) -> &Self::Output {
        self.get_or_panic(index)
    }
}
impl<T, C, Gen> IndexMut<GenIDOf<T, Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    #[track_caller]
    #[inline(always)]
    fn index_mut(&mut self, index: GenIDOf<T, Gen>) -> &mut Self::Output {
        self.get_mut_or_panic(index)
    }
}

impl<T, C, Gen> Index<usize> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type Output = T;
    fn index(&self, index: usize) -> &Self::Output {
        self.get_from_index(index).unwrap()
    }
}
impl<T, C, Gen> IndexMut<usize> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        self.get_mut_from_index(index).unwrap()
    }
}

impl<T, C, Gen> FromIterator<T> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    C: FromIterator<Entry<T, Gen>>,
{
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let values: C = iter.into_iter().map(|v| Entry::new(EntryValue::Occupied(v), Gen::MIN)).collect();
        let len = values.as_ref().len();
        Self {
            values,
            free: usize::MAX,
            len,
            phantom: PhantomData,
        }
    }
}

impl<T, C, Gen> IntoIterator for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    C: IntoIterator,
    C::Item: GenSeqEntryIntoValue<Gen>,
    Gen: GenerationalIndex,
{
    type Item = (GenIDOf<T, Gen>, <C::Item as GenSeqEntryIntoValue<Gen>>::EntryItem);
    type IntoIter = IntoIter<T, <C as IntoIterator>::IntoIter, Gen>;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter {
            iter: self.values.into_iter().enumerate(),
            len_remaining: self.len,
            phantom: PhantomData,
        }
    }
}

pub trait GenSeqEntryIntoValue<Gen>
where
    Gen: GenerationalIndex,
{
    type EntryItem;
    fn into_value(self) -> Option<Self::EntryItem>;
    fn generation(&self) -> Gen;
}
impl<T, Gen> GenSeqEntryIntoValue<Gen> for Entry<T, Gen>
where
    Gen: GenerationalIndex,
{
    type EntryItem = T;
    fn into_value(self) -> Option<T> {
        self.into_value()
    }
    fn generation(&self) -> Gen {
        self.generation()
    }
}
impl<'a, T, Gen> GenSeqEntryIntoValue<Gen> for &'a Entry<T, Gen>
where
    Gen: GenerationalIndex,
{
    type EntryItem = &'a T;
    fn into_value(self) -> Option<Self::EntryItem> {
        self.value()
    }
    fn generation(&self) -> Gen {
        (*self).generation()
    }
}
impl<'a, T, Gen> GenSeqEntryIntoValue<Gen> for &'a mut Entry<T, Gen>
where
    Gen: GenerationalIndex,
{
    type EntryItem = &'a mut T;
    fn into_value(self) -> Option<Self::EntryItem> {
        self.value_mut()
    }
    fn generation(&self) -> Gen {
        (**self).generation()
    }
}

pub struct IntoIter<T, It, Gen>
where
    It: Iterator,
    It::Item: GenSeqEntryIntoValue<Gen>,
    Gen: GenerationalIndex,
{
    iter: std::iter::Enumerate<It>,
    len_remaining: usize,
    phantom: PhantomData<(Gen, T)>,
}
impl<T, It, Gen> Clone for IntoIter<T, It, Gen>
where
    It: Iterator + Clone,
    It::Item: GenSeqEntryIntoValue<Gen>,
    Gen: GenerationalIndex + Clone,
{
    fn clone(&self) -> Self {
        Self {
            iter: self.iter.clone(),
            len_remaining: self.len_remaining,
            phantom: PhantomData,
        }
    }
}
impl<T, It, Gen> Debug for IntoIter<T, It, Gen>
where
    It: Iterator + Debug,
    It::Item: GenSeqEntryIntoValue<Gen>,
    Gen: GenerationalIndex + Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IntoIter")
            .field("iter", &self.iter)
            .field("len_remaining", &self.len_remaining)
            .finish()
    }
}

impl<T, It, Gen> Iterator for IntoIter<T, It, Gen>
where
    It: Iterator,
    It::Item: GenSeqEntryIntoValue<Gen>,
    Gen: GenerationalIndex,
{
    type Item = (GenIDOf<T, Gen>, <It::Item as GenSeqEntryIntoValue<Gen>>::EntryItem);

    fn next(&mut self) -> Option<Self::Item> {
        for (index, entry) in self.iter.by_ref() {
            let generation = entry.generation();
            if let Some(value) = entry.into_value() {
                self.len_remaining -= 1;
                return Some((GenIDOf::from_index_and_generation(index, generation), value));
            }
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len_remaining, Some(self.len_remaining))
    }
}
impl<T, It, Gen> DoubleEndedIterator for IntoIter<T, It, Gen>
where
    It: Iterator + DoubleEndedIterator + ExactSizeIterator,
    It::Item: GenSeqEntryIntoValue<Gen>,
    Gen: GenerationalIndex,
{
    fn next_back(&mut self) -> Option<Self::Item> {
        while let Some((index, entry)) = self.iter.next_back() {
            let generation = entry.generation();
            if let Some(value) = entry.into_value() {
                self.len_remaining -= 1;
                return Some((GenIDOf::from_index_and_generation(index, generation), value));
            }
        }
        None
    }
}

// Kinda unsafe:
impl<T, It, Gen> FusedIterator for IntoIter<T, It, Gen>
where
    It: Iterator,
    It::Item: GenSeqEntryIntoValue<Gen>,
    Gen: GenerationalIndex,
{
}
// Kinda unsafe:
impl<T, It, Gen> ExactSizeIterator for IntoIter<T, It, Gen>
where
    It: Iterator,
    It::Item: GenSeqEntryIntoValue<Gen>,
    Gen: GenerationalIndex,
{
    fn len(&self) -> usize {
        self.len_remaining
    }
}

impl<'s, T, C, Gen> IntoIterator for &'s GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type Item = (GenIDOf<T, Gen>, &'s T);
    type IntoIter = Iter<'s, T, Gen>;

    fn into_iter(self) -> Self::IntoIter {
        Iter {
            iter: self.values.as_ref().iter().enumerate(),
            len_remaining: self.len,
        }
    }
}

#[derive(Debug)]
pub struct Iter<'a, T, Gen: GenerationalIndex = Generation> {
    iter: std::iter::Enumerate<std::slice::Iter<'a, Entry<T, Gen>>>,
    len_remaining: usize,
}
impl<'a, T, Gen: GenerationalIndex> Clone for Iter<'a, T, Gen> {
    fn clone(&self) -> Self {
        Self {
            iter: self.iter.clone(),
            len_remaining: self.len_remaining,
        }
    }
}

impl<'a, T, Gen: GenerationalIndex> Iterator for Iter<'a, T, Gen> {
    type Item = (GenIDOf<T, Gen>, &'a T);

    fn next(&mut self) -> Option<Self::Item> {
        for (index, entry) in self.iter.by_ref() {
            if let Some(value) = entry.value() {
                self.len_remaining -= 1;
                return Some((GenIDOf::from_index_and_generation(index, entry.generation), value));
            }
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len_remaining, Some(self.len_remaining))
    }
}
impl<'a, T, Gen: GenerationalIndex> DoubleEndedIterator for Iter<'a, T, Gen> {
    fn next_back(&mut self) -> Option<Self::Item> {
        while let Some((index, entry)) = self.iter.next_back() {
            if let Some(value) = entry.value() {
                self.len_remaining -= 1;
                return Some((GenIDOf::from_index_and_generation(index, entry.generation), value));
            }
        }
        None
    }
}
impl<'a, T, Gen: GenerationalIndex> FusedIterator for Iter<'a, T, Gen> {}
impl<'a, T, Gen: GenerationalIndex> ExactSizeIterator for Iter<'a, T, Gen> {
    fn len(&self) -> usize {
        self.len_remaining
    }
}

impl<'s, T, C, Gen> IntoIterator for &'s mut GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type Item = (GenIDOf<T, Gen>, &'s mut T);
    type IntoIter = IterMut<'s, T, Gen>;

    fn into_iter(self) -> Self::IntoIter {
        IterMut {
            iter: self.values.as_mut().iter_mut().enumerate(),
            len_remaining: self.len,
        }
    }
}

#[derive(Debug)]
pub struct IterMut<'a, T, Gen: GenerationalIndex = Generation> {
    iter: std::iter::Enumerate<std::slice::IterMut<'a, Entry<T, Gen>>>,
    len_remaining: usize,
}

impl<'a, T, Gen: GenerationalIndex> Iterator for IterMut<'a, T, Gen> {
    type Item = (GenIDOf<T, Gen>, &'a mut T);

    fn next(&mut self) -> Option<Self::Item> {
        for (index, entry) in self.iter.by_ref() {
            let generation = entry.generation();
            if let Some(value) = entry.value_mut() {
                self.len_remaining -= 1;
                return Some((GenIDOf::from_index_and_generation(index, generation), value));
            }
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len_remaining, Some(self.len_remaining))
    }
}
impl<'a, T, Gen: GenerationalIndex> DoubleEndedIterator for IterMut<'a, T, Gen> {
    fn next_back(&mut self) -> Option<Self::Item> {
        while let Some((index, entry)) = self.iter.next_back() {
            let generation = entry.generation();
            if let Some(value) = entry.value_mut() {
                self.len_remaining -= 1;
                return Some((GenIDOf::from_index_and_generation(index, generation), value));
            }
        }
        None
    }
}
impl<'a, T, Gen: GenerationalIndex> FusedIterator for IterMut<'a, T, Gen> {}
impl<'a, T, Gen: GenerationalIndex> ExactSizeIterator for IterMut<'a, T, Gen> {
    fn len(&self) -> usize {
        self.len_remaining
    }
}

impl<T, Gen, C> CollectionBijective for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
}
impl<T, Gen, C> Length for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    #[inline(always)]
    fn len(&self) -> usize {
        self.len()
    }
}
impl<T, Gen, C> Clear for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    C: Clear,
{
    #[inline(always)]
    fn clear(&mut self) {
        self.clear();
    }
}

impl<T, Gen, C> Push<T> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    C: Push<Entry<T, Gen>>,
{
    type Output = GenIDOf<T, Gen>;
    #[track_caller]
    fn push(&mut self, value: T) -> Self::Output {
        self.insert(value)
    }
}
impl<T, Gen, C> TryPush<T> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    C: TryPush<Entry<T, Gen>>,
{
    type Error = C::Error;
    fn try_push(&mut self, value: T) -> Result<Self::Output, Self::Error> {
        self.try_insert(value)
    }
}

impl<'s, T, Gen, C> From<&'s GenSeq<T, Gen, C>> for GenSeq<T, Gen, &'s [Entry<T, Gen>]>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    T: 's,
{
    fn from(value: &'s GenSeq<T, Gen, C>) -> Self {
        Self {
            values: value.values.as_ref(),
            free: value.free,
            len: value.len,
            phantom: PhantomData,
        }
    }
}

impl<'s, T, Gen, C> From<&'s mut GenSeq<T, Gen, C>> for GenSeq<T, Gen, &'s mut [Entry<T, Gen>]>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    T: 's,
{
    fn from(value: &'s mut GenSeq<T, Gen, C>) -> Self {
        Self {
            values: value.values.as_mut(),
            free: value.free,
            len: value.len,
            phantom: PhantomData,
        }
    }
}

/*
impl<'s, T, Gen, C> View<'s> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T,Gen>]>,
    Gen: IGeneration,
    T:'s
{
    type View = GenSeq<T, Gen, &'s [Entry<T, Gen>]>;

    fn as_view(&'s self) -> Self::View {
        GenSeq {
            values: self.values,
            free: self.free,
            len: self.len,
            phantom: PhantomData,
        }
    }
}

impl<'s, T, Gen, C> ViewMut<'s> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T,Gen>]>,
    C: ViewMut<'s, ViewMut = &'s mut [Entry<T, Gen>]>,
    Gen: IGeneration,
    T:'s
{
    type ViewMut = GenSeq<T, Gen, &'s mut [Entry<T, Gen>]>;

    fn as_mut(&'s mut self) -> Self::ViewMut {
        GenSeq {
            values: self.values.as_mut(),
            free: self.free,
            len: self.len,
            phantom: PhantomData,
        }
    }
}
*/

impl<T, Gen, C> Shrink<T> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    C: Shrink<Entry<T, Gen>>,
{
    fn shrink_to_fit(&mut self) {
        self.values.shrink_to_fit();
    }
    fn shrink_to(&mut self, min_capacity: usize) {
        self.values.shrink_to(min_capacity);
    }
}
impl<T, Gen, C> Truncate<T> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    C: Truncate<Entry<T, Gen>>,
{
    fn truncate(&mut self, len: usize) {
        self.values.truncate(len);
    }
}

impl<T, Gen, C> Capacity<T> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    C: Reserve<Entry<T, Gen>>,
{
    #[inline(always)]
    fn capacity(&self) -> usize {
        self.values.capacity()
    }
}
impl<T, Gen, C> WithCapacity for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + WithCapacity,
    Gen: GenerationalIndex,
{
    type Param = C::Param;

    fn with_capacity_and_param(capacity: usize, param: Self::Param) -> Self {
        Self {
            values: C::with_capacity_and_param(capacity, param),
            free: usize::MAX,
            len: 0,
            phantom: PhantomData,
        }
    }
}
impl<T, Gen, C> Reserve<T> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    C: Reserve<Entry<T, Gen>>,
{
    type Error = C::Error;

    #[inline(always)]
    fn reserve(&mut self, additional: usize) {
        self.values.reserve(additional);
    }
    #[inline(always)]
    fn reserve_exact(&mut self, additional: usize) {
        self.values.reserve_exact(additional);
    }

    #[inline(always)]
    fn try_reserve(&mut self, additional: usize) -> Result<(), Self::Error> {
        self.values.try_reserve(additional)
    }
    #[inline(always)]
    fn try_reserve_exact(&mut self, additional: usize) -> Result<(), Self::Error> {
        self.values.try_reserve_exact(additional)
    }
}

/// Mutable access to several values of a [`GenSeq`] at once, by index, in any order ([`GenSeq::disjoint_mut`]).
///
/// Each index is given at most once: the mutable references never overlap.
pub struct GenSeqDisjointMut<'a, T, Gen = Generation>
where
    Gen: GenerationalIndex,
{
    entries: *mut Entry<T, Gen>,
    len: usize,
    /// The indexes already given.
    given: std::collections::HashSet<usize>,
    phantom: PhantomData<&'a mut [Entry<T, Gen>]>,
}

impl<'a, T, Gen> GenSeqDisjointMut<'a, T, Gen>
where
    Gen: GenerationalIndex,
{
    /// The value at this index, with its id. `None` for a free entry, an index outside the range, or an index already given.
    pub fn get_mut_from_index(&mut self, index: usize) -> Option<(GenIDOf<T, Gen>, &'a mut T)> {
        if index >= self.len || self.given.contains(&index) {
            return None;
        }
        // Safety: inside the entries, borrowed for `'a`, and never given before: no other reference to this entry.
        let entry = unsafe { &mut *self.entries.add(index) };
        let id = entry.get_id(index);
        let value = entry.value_mut()?;
        self.given.insert(index);
        Some((id, value))
    }

    /// The value of this id. `None` if there is no such value, or if it was already given.
    pub fn get_mut(&mut self, id: GenIDOf<T, Gen>) -> Option<&'a mut T> {
        if self.get_entry_from_index(id.index())?.generation() != id.generation() {
            return None;
        }
        self.get_mut_from_index(id.index()).map(|(_, value)| value)
    }

    /// Reads the value at this index. `None` for a free entry, an index outside the range, or an index already given.
    pub fn get_from_index(&self, index: usize) -> Option<&T> {
        self.get_entry_from_index(index)?.value()
    }

    /// The id of the value at this index. `None` for a free entry, an index outside the range, or an index already given.
    pub fn get_id_from_index(&self, index: usize) -> Option<GenIDOf<T, Gen>> {
        let entry = self.get_entry_from_index(index)?;
        entry.value().map(|_| entry.get_id(index))
    }

    /// The index was already given by [`Self::get_mut_from_index`] or [`Self::get_mut`].
    pub fn is_given(&self, index: usize) -> bool {
        self.given.contains(&index)
    }

    fn get_entry_from_index(&self, index: usize) -> Option<&Entry<T, Gen>> {
        if index >= self.len || self.given.contains(&index) {
            return None;
        }
        // Safety: inside the entries, and never given: no mutable reference to this entry.
        Some(unsafe { &*self.entries.add(index) })
    }
}

impl<'a, T, Gen> Debug for GenSeqDisjointMut<'a, T, Gen>
where
    Gen: GenerationalIndex,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GenSeqDisjointMut").field("len", &self.len).field("given", &self.given.len()).finish()
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum GenSeqError<T, Gen>
where
    Gen: GenerationalIndex,
{
    IndexOutOfBounds(IndexOutOfBounds),
    WrongGeneration(GenSeqWrongGeneration<T, Gen>),
    /// The entry at this index is saturated
    Saturated(usize),
}
impl<T, Gen> Eq for GenSeqError<T, Gen> where Gen: GenerationalIndex {}
impl<T, Gen> PartialEq for GenSeqError<T, Gen>
where
    Gen: GenerationalIndex,
{
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::IndexOutOfBounds(l0), Self::IndexOutOfBounds(r0)) => l0 == r0,
            (Self::WrongGeneration(l0), Self::WrongGeneration(r0)) => l0 == r0,
            _ => false,
        }
    }
}

impl<T, Gen> Hash for GenSeqError<T, Gen>
where
    Gen: GenerationalIndex,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            GenSeqError::IndexOutOfBounds(v) => v.hash(state),
            GenSeqError::WrongGeneration(v) => v.hash(state),
            GenSeqError::Saturated(v) => v.hash(state),
        }
    }
}

// error: the `Copy` impl for `hexga_core::collections::IndexOutOfRange` requires that `std::ops::Range<usize>: Copy`
//impl<T,Gen> Copy for GenSeqError<T,Gen> {}
impl<T, Gen> Clone for GenSeqError<T, Gen>
where
    Gen: GenerationalIndex,
{
    fn clone(&self) -> Self {
        match self {
            GenSeqError::IndexOutOfBounds(v) => Self::IndexOutOfBounds(v.clone()),
            GenSeqError::WrongGeneration(v) => Self::WrongGeneration(*v),
            GenSeqError::Saturated(v) => Self::Saturated(*v),
        }
    }
}

impl<T, Gen> Debug for GenSeqError<T, Gen>
where
    Gen: GenerationalIndex,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            GenSeqError::IndexOutOfBounds(arg0) => f.debug_tuple("IndexOutOfRange").field(arg0).finish(),
            GenSeqError::WrongGeneration(arg0) => f.debug_tuple("WrongGeneration").field(arg0).finish(),
            GenSeqError::Saturated(arg0) => f.debug_tuple("Saturated").field(arg0).finish(),
        }
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct GenSeqWrongGeneration<T, Gen>
where
    Gen: GenerationalIndex,
{
    pub got: Gen,
    pub expected: Gen,
    #[cfg_attr(feature = "serde", serde(skip))]
    phantom: PhantomData<T>,
}

impl<T, Gen> GenSeqWrongGeneration<T, Gen>
where
    Gen: GenerationalIndex,
{
    pub fn new(got: Gen, expected: Gen) -> Self {
        Self {
            got,
            expected,
            phantom: PhantomData,
        }
    }
}
impl<T, Gen> Eq for GenSeqWrongGeneration<T, Gen> where Gen: GenerationalIndex {}
impl<T, Gen> PartialEq for GenSeqWrongGeneration<T, Gen>
where
    Gen: GenerationalIndex,
{
    fn eq(&self, other: &Self) -> bool {
        self.got == other.got && self.expected == other.expected
    }
}

impl<T, Gen> Hash for GenSeqWrongGeneration<T, Gen>
where
    Gen: GenerationalIndex,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.got.hash(state);
        self.expected.hash(state);
    }
}

impl<T, Gen> Copy for GenSeqWrongGeneration<T, Gen> where Gen: GenerationalIndex {}
impl<T, Gen> Clone for GenSeqWrongGeneration<T, Gen>
where
    Gen: GenerationalIndex,
{
    fn clone(&self) -> Self {
        Self {
            got: self.got,
            expected: self.expected,
            phantom: PhantomData,
        }
    }
}

impl<T, Gen> Debug for GenSeqWrongGeneration<T, Gen>
where
    Gen: GenerationalIndex,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GenSeqWrongGeneration")
            .field("got", &self.got)
            .field("expected", &self.expected)
            .finish()
    }
}

impl<T, Gen, C> Collection<T> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type Ref<'a>
        = &'a T
    where
        Self: 'a,
        T: 'a;
}
impl<T, Gen, C> CollectionMut<T> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type RefMut<'a>
        = &'a mut T
    where
        Self: 'a,
        T: 'a;
}

impl<T, Gen, C> CollectionIndex<usize> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type Output = <Self as Index<usize>>::Output;
    type Ref<'a>
        = &'a Self::Output
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<T, Gen, C> Get<usize> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    #[inline(always)]
    fn get<'a>(&'a self, index: usize) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.get_from_index(index)
    }
}
impl<T, Gen, C> TryGet<usize> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type Error = IndexOutOfBounds;
    fn try_get<'a>(&'a self, index: usize) -> Result<Self::Ref<'a>, Self::Error>
    where
        Self::Output: 'a,
    {
        self.get_from_index(index).ok_or_else(|| IndexOutOfBounds::new(index, 0..self.len()))
    }
}

impl<T, Gen, C> CollectionIndex<UntypedGenIDOf<Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type Output = <Self as Index<GenIDOf<T, Gen>>>::Output;
    type Ref<'a>
        = &'a Self::Output
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<T, Gen, C> Get<UntypedGenIDOf<Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    #[inline(always)]
    fn get<'a>(&'a self, index: UntypedGenIDOf<Gen>) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.get(index.typed::<T>())
    }
}
impl<T, Gen, C> TryGet<UntypedGenIDOf<Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type Error = GenSeqError<T, Gen>;
    fn try_get<'a>(&'a self, id: UntypedGenIDOf<Gen>) -> Result<Self::Ref<'a>, Self::Error>
    where
        Self::Output: 'a,
    {
        self.try_get(id.typed::<T>())
    }
}

impl<T, Gen, C> CollectionIndex<GenIDOf<T, Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type Output = <Self as Index<GenIDOf<T, Gen>>>::Output;
    type Ref<'a>
        = &'a Self::Output
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<T, Gen, C> Get<GenIDOf<T, Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    #[inline(always)]
    fn get<'a>(&'a self, index: GenIDOf<T, Gen>) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.get(index)
    }
}
impl<T, Gen, C> TryGet<GenIDOf<T, Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type Error = GenSeqError<T, Gen>;
    fn try_get<'a>(&'a self, id: GenIDOf<T, Gen>) -> Result<Self::Ref<'a>, Self::Error>
    where
        Self::Output: 'a,
    {
        match self.get_entry_from_index(id.index()) {
            Some(s) => match s.value().filter(|_| s.generation() == id.generation()) {
                Some(v) => Ok(v),
                None => {
                    if s.is_generation_saturated() {
                        Err(GenSeqError::Saturated(id.index()))
                    } else {
                        Err(GenSeqError::WrongGeneration(GenSeqWrongGeneration::new(id.generation(), s.generation())))
                    }
                }
            },
            None => Err(GenSeqError::IndexOutOfBounds(IndexOutOfBounds::new(id.index(), 0..self.len()))),
        }
    }
}

impl<T, Gen, C> CollectionIndexMut<usize> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type OutputMut = Self::Output;
    type RefMut<'a>
        = &'a mut Self::Output
    where
        Self: 'a,
        Self::OutputMut: 'a;
}
impl<T, Gen, C> GetMut<usize> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    #[inline(always)]
    fn get_mut<'a>(&'a mut self, index: usize) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        self.get_mut_from_index(index)
    }
}
impl<T, Gen, C> TryGetMut<usize> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    fn try_get_mut<'a>(&'a mut self, index: usize) -> Result<Self::RefMut<'a>, Self::Error>
    where
        Self::OutputMut: 'a,
    {
        let len = self.len();
        self.get_mut_from_index(index).ok_or_else(|| IndexOutOfBounds::new(index, 0..len))
    }
}

/// Uses the slice's pairwise check for small batches. For larger batches,
/// sorting makes overlap detection O(N log N) and lets us split the slice
/// safely while returning the entries in the original request order.
fn get_many_entries_mut<T, Gen: GenerationalIndex, const N: usize>(
    entries: &mut [Entry<T, Gen>],
    indices: [usize; N],
) -> Result<[&mut Entry<T, Gen>; N], ManyMutError> {
    const PAIRWISE_LIMIT: usize = 16;
    if N <= PAIRWISE_LIMIT {
        return entries.try_get_many_mut(indices);
    }

    let mut sorted = core::array::from_fn::<_, N, _>(|position| (indices[position], position));
    sorted.sort_unstable();

    // Match the slice API: report whichever invalid request occurs first.
    let first_out_of_bounds = indices.iter().position(|&index| index >= entries.len()).unwrap_or(N);
    let first_overlap = sorted
        .windows(2)
        .filter(|pair| pair[0].0 == pair[1].0)
        .map(|pair| pair[1].1)
        .min()
        .unwrap_or(N);
    if first_overlap < first_out_of_bounds {
        return Err(ManyMutError::OverlappingIndices);
    }
    if first_out_of_bounds < N {
        return Err(ManyMutError::IndexOutOfBounds);
    }

    let mut result = [const { None }; N];
    let mut tail = entries;
    let mut start = 0;
    for (index, position) in sorted {
        let (_, at_index) = tail.split_at_mut(index - start);
        let (entry, rest) = at_index.split_first_mut().expect("index was checked");
        result[position] = Some(entry);
        tail = rest;
        start = index + 1;
    }
    Ok(result.map(Option::unwrap))
}

impl<T, Gen, C> GetManyMut<usize> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    #[inline(always)]
    fn try_get_many_mut<'a, const N: usize>(&'a mut self, indices: [usize; N]) -> Result<[Self::RefMut<'a>; N], ManyMutError>
    where
        Self::OutputMut: 'a,
    {
        let entries = get_many_entries_mut(self.values.as_mut(), indices)?;
        if entries.iter().any(|entry| entry.is_vacant()) {
            return Err(ManyMutError::IndexOutOfBounds);
        }
        Ok(entries.map(|entry| entry.value_mut().unwrap()))
    }

    #[inline(always)]
    #[track_caller]
    unsafe fn get_many_unchecked_mut<'a, const N: usize>(&'a mut self, indices: [usize; N]) -> [Self::RefMut<'a>; N]
    where
        Self::OutputMut: 'a,
    {
        unsafe { self.values.as_mut().get_many_unchecked_mut(indices).map(|v| v.value_mut().unwrap()) }
    }
}

impl<T, Gen, C> CollectionIndexMut<GenIDOf<T, Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type OutputMut = Self::Output;
    type RefMut<'a>
        = &'a mut Self::Output
    where
        Self: 'a,
        Self::OutputMut: 'a;
}
impl<T, Gen, C> GetMut<GenIDOf<T, Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    #[inline(always)]
    fn get_mut<'a>(&'a mut self, index: GenIDOf<T, Gen>) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        self.get_mut(index)
    }
}
impl<T, Gen, C> TryGetMut<GenIDOf<T, Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    fn try_get_mut<'a>(&'a mut self, id: GenIDOf<T, Gen>) -> Result<Self::RefMut<'a>, Self::Error>
    where
        Self::OutputMut: 'a,
    {
        let len = self.len();
        match self.get_entry_mut_from_index(id.index()) {
            Some(s) => {
                let generation = s.generation();
                let is_saturated = s.is_generation_saturated();
                match s.value_mut().filter(|_| generation == id.generation()) {
                    Some(v) => Ok(v),
                    None => {
                        if is_saturated {
                            Err(GenSeqError::Saturated(id.index()))
                        } else {
                            Err(GenSeqError::WrongGeneration(GenSeqWrongGeneration::new(id.generation(), generation)))
                        }
                    }
                }
            }
            None => Err(GenSeqError::IndexOutOfBounds(IndexOutOfBounds::new(id.index(), 0..len))),
        }
    }
}

impl<T, Gen, C> GetManyMut<GenIDOf<T, Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    #[inline(always)]
    fn try_get_many_mut<'a, const N: usize>(&'a mut self, indices: [GenIDOf<T, Gen>; N]) -> Result<[Self::RefMut<'a>; N], ManyMutError>
    where
        Self::OutputMut: 'a,
    {
        let entries = get_many_entries_mut(self.values.as_mut(), indices.map(|id| id.index()))?;
        if entries.iter().zip(indices).any(|(entry, id)| entry.is_vacant() || entry.generation() != id.generation()) {
            return Err(ManyMutError::OverlappingIndices);
        }
        Ok(entries.map(|entry| entry.value_mut().unwrap()))
    }
}

impl<T, Gen, C> CollectionIndexMut<UntypedGenIDOf<Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type OutputMut = Self::Output;
    type RefMut<'a>
        = &'a mut Self::Output
    where
        Self: 'a,
        Self::OutputMut: 'a;
}
impl<T, Gen, C> GetMut<UntypedGenIDOf<Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    #[inline(always)]
    fn get_mut<'a>(&'a mut self, index: UntypedGenIDOf<Gen>) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        self.get_mut(index.typed::<T>())
    }
}
impl<T, Gen, C> TryGetMut<UntypedGenIDOf<Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    #[inline(always)]
    fn try_get_mut<'a>(&'a mut self, id: UntypedGenIDOf<Gen>) -> Result<Self::RefMut<'a>, Self::Error>
    where
        Self::OutputMut: 'a,
    {
        self.try_get_mut(id.typed::<T>())
    }
}

impl<T, Gen, C> GetManyMut<UntypedGenIDOf<Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    #[inline(always)]
    fn try_get_many_mut<'a, const N: usize>(&'a mut self, indices: [UntypedGenIDOf<Gen>; N]) -> Result<[Self::RefMut<'a>; N], ManyMutError>
    where
        Self::OutputMut: 'a,
    {
        self.try_get_many_mut(indices.map(|idx| idx.typed::<T>()))
    }
}

impl<T, Gen, C> Remove<usize> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type Output = T;
    fn remove(&mut self, index: usize) -> Option<Self::Output> {
        self.remove_from_index(index)
    }
}

impl<T, Gen, C> Remove<GenIDOf<T, Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type Output = T;
    fn remove(&mut self, index: GenIDOf<T, Gen>) -> Option<Self::Output> {
        self.remove(index)
    }
}
impl<T, Gen, C> Remove<UntypedGenIDOf<Gen>> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
    type Output = T;
    #[inline(always)]
    fn remove(&mut self, index: UntypedGenIDOf<Gen>) -> Option<Self::Output> {
        self.remove(index.typed::<T>())
    }
}

impl<T, Gen, C> CollectionPushStableKey for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
}
impl<T, Gen, C> CollectionPopStableKey for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
}
impl<T, Gen, C> CollectionInsertStableKey for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
}
impl<T, Gen, C> CollectionRemoveStableKey for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
}
impl<T, Gen, C> CollectionGetMutStableKey for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
{
}

/// Moves all the elements of `other` into `self`, leaving `other` empty by clearing it (don't invalidate all previous [GenID]).
///
/// The elements get new ids: the returned map gives the new one of each old one (it is a [`GenIDUpdater`]), and the ids
/// held by the moved elements are already updated.
impl<T, Gen, C, C2> Merge<&mut GenSeq<T, Gen, C2>> for GenSeq<T, Gen, C>
where
    T: GenIDUpdate<T, Gen> + 'static,
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]> + Push<Entry<T, Gen>>,
    C2: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]> + Clear,
    Gen: GenerationalIndex,
{
    type Output = HashMap<GenIDOf<T, Gen>, GenIDOf<T, Gen>>;

    fn merge(&mut self, other: &mut GenSeq<T, Gen, C2>) -> Self::Output {
        let capacity = other.len();
        let mut h = HashMap::with_capacity(capacity);

        for (index, entry) in other.values.as_mut().iter_mut().enumerate().filter(|(_, s)| s.have_value()) {
            let val = entry.value.take_and_set_vacant_unchecked(usize::MAX);
            let old_id = entry.get_id(index);
            let new_id = self.insert(val);
            h.insert(old_id, new_id);
        }
        other.clear();

        for new_id in h.values() {
            unsafe { self.get_unchecked_mut(*new_id) }.update_id(&h);
        }
        h
    }
}

impl<T, Gen, C> Extend<T> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    C: Push<Entry<T, Gen>>,
{
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for val in iter.into_iter() {
            self.insert(val);
        }
    }
}

pub trait GenIDUpdater<T, Gen>
where
    Gen: GenerationalIndex,
{
    fn update(&self, dest: &mut GenIDOf<T, Gen>);
}
impl<T, Gen> GenIDUpdater<T, Gen> for HashMap<GenIDOf<T, Gen>, GenIDOf<T, Gen>>
where
    Gen: GenerationalIndex,
{
    fn update(&self, dest: &mut GenIDOf<T, Gen>) {
        debug_assert!(dest.is_null() || self.get(dest).is_some());
        *dest = self.get(dest).copied().unwrap_or(GenIDOf::NULL);
    }
}
/*
impl<C, T, Gen> GenIDUpdater<T,Gen> for GenSeq<GenIDOf<T,Gen>, Gen, C>
where
    C: AsRef<[Entry<GenIDOf<T,Gen>, Gen>]>,
    Gen: IGeneration,
{
    fn update(&self, dest: &mut GenIDOf<T,Gen>)
    {
        debug_assert!(dest.is_null() || self.get(*dest).is_some());
        *dest = self.get(*dest).copied().unwrap_or(GenIDOf::NULL);
    }
}*/

pub trait GenIDUpdate<T, Gen: GenerationalIndex = Generation>: Sized {
    fn update_id<U: GenIDUpdater<T, Gen>>(&mut self, updater: &U);
}
impl<T, Gen> GenIDUpdate<T, Gen> for GenIDOf<T, Gen>
where
    Gen: GenerationalIndex,
{
    fn update_id<U: GenIDUpdater<T, Gen>>(&mut self, updater: &U) {
        updater.update(self);
    }
}

impl<T, Gen, C> Extend<(GenIDOf<T, Gen>, T)> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]> + AsMut<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    C: Push<Entry<T, Gen>>,
    T: GenIDUpdate<T, Gen>,
{
    fn extend<I: IntoIterator<Item = (GenIDOf<T, Gen>, T)>>(&mut self, iter: I) {
        /*
        let mut it = iter.into_iter();
        let mut updater = GenVec::with_capacity(it.size_hint().0);

        for (old_id, val) in it
        {
            // Not technically possible to insert_at a given position with the current api (then manually change the generation)
            let new_id = self.insert(val);
            //h.insert(old_id, new_id);
        }
        */

        let it = iter.into_iter();
        let mut h = HashMap::with_capacity(it.size_hint().0);

        for (old_id, val) in it {
            let new_id = self.insert(val);
            h.insert(old_id, new_id);
        }

        for new_id in h.values() {
            unsafe { self.get_unchecked_mut(*new_id) }.update_id(&h);
        }
    }
}

pub trait CollectToGenVec<T>: Sized + IntoIterator<Item = T> {
    fn to_genvec(self) -> GenVec<T> {
        GenVec::from_iter(self)
    }
}
impl<I, T> CollectToGenVec<T> for I where I: IntoIterator<Item = T> {}

#[cfg(feature = "serde")]
use serde::de::{MapAccess, SeqAccess};

#[cfg(feature = "serde")]
impl<T> serde::Serialize for EntryValue<T>
where
    T: serde::Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            EntryValue::Occupied(value) => serializer.serialize_newtype_variant("EntryValue", 0, "Used", value),
            EntryValue::Vacant(idx) => {
                let opt = if idx.is_max() { None } else { Some(*idx) };
                serializer.serialize_newtype_variant("EntryValue", 1, "Next", &opt)
            }
        }
    }
}

#[cfg(feature = "serde")]
impl<'de, T> serde::Deserialize<'de> for EntryValue<T>
where
    T: serde::Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(serde::Deserialize)]
        #[serde(field_identifier)]
        enum Field {
            Used,
            Next,
        }

        struct EntryValueVisitor<T> {
            marker: std::marker::PhantomData<T>,
        }

        impl<'de, T> serde::de::Visitor<'de> for EntryValueVisitor<T>
        where
            T: serde::Deserialize<'de>,
        {
            type Value = EntryValue<T>;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("enum EntryValue")
            }

            fn visit_enum<A>(self, data: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::EnumAccess<'de>,
            {
                use serde::de::VariantAccess;

                match data.variant()? {
                    (Field::Used, v) => Ok(EntryValue::Occupied(v.newtype_variant()?)),
                    (Field::Next, v) => {
                        let opt: Option<usize> = v.newtype_variant()?;
                        Ok(EntryValue::Vacant(opt.unwrap_or(usize::MAX)))
                    }
                }
            }
        }

        deserializer.deserialize_enum(
            "EntryValue",
            &["Used", "Next"],
            EntryValueVisitor {
                marker: std::marker::PhantomData,
            },
        )
    }
}

#[cfg(feature = "serde")]
impl<T, C, Gen> Serialize for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    C: Serialize,
    T: Serialize,
    Gen: Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("GenSeq", 2)?;
        state.serialize_field("values", &self.values)?;
        // need to be in the same order on all machine for determinist
        state.serialize_field("next", &Some(self.free))?;
        state.end()

        /*
        // Can't use it, because some deserializer that don't have a self-describing format (like bincode) can't deserialize_any().
        // The layout must be fixed
        if self.free.is_max()
        {
            self.values.serialize(serializer)
        }else
        {
            let mut state = serializer.serialize_struct("GenVec", 2)?;
            state.serialize_field("values", &self.values)?;
            // need to be in the same order on all machine for determinist
            state.serialize_field("next", &Some(self.free))?;
            state.end()
        }
        */
    }
}

#[cfg(feature = "serde")]
impl<'de, T, C, Gen> Deserialize<'de> for GenSeq<T, Gen, C>
where
    C: AsRef<[Entry<T, Gen>]>,
    Gen: GenerationalIndex,
    C: Deserialize<'de>,
    T: Deserialize<'de>,
    Gen: GenerationalIndex + Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        pub struct GenSeq<T, Gen, C>
        where
            C: AsRef<[Entry<T, Gen>]>,
            Gen: GenerationalIndex,
        {
            values: C,
            next: Option<usize>,
            #[serde(skip)]
            phantom: PhantomData<(T, Gen)>,
        }

        let GenSeq { values, next, phantom: _ } = GenSeq::deserialize(deserializer)?;
        crate::gen_seq::GenSeq::<T, Gen, C>::try_from_raw_parts(values, next.unwrap_or(usize::MAX)).map_err(serde::de::Error::custom)
    }
}

#[allow(dead_code)]
#[cfg(test)]
mod tests {
    use std::num::Wrapping;

    use super::*;

    #[derive(Debug, Clone, Copy)]
    struct Cell {
        next: GenID<Cell>,
        value: i32,
    }

    impl GenIDUpdate<Cell> for Cell {
        fn update_id<U: GenIDUpdater<Cell, u32>>(&mut self, updater: &U) {
            self.next.update_id(updater);
        }
    }

    #[test]
    fn disjoint_mut() {
        let mut g = GenVec::new();
        let ids: Vec<_> = (0..5).map(|i| g.insert(i)).collect();
        g.remove(ids[2]);
        {
            let mut disjoint = g.disjoint_mut();
            let (id4, four) = disjoint.get_mut_from_index(4).unwrap();
            assert_eq!(id4, ids[4]);
            let one = disjoint.get_mut(ids[1]).unwrap();
            // Any order, each one only once.
            assert!(disjoint.get_mut_from_index(4).is_none());
            assert!(disjoint.get_mut(ids[1]).is_none());
            assert!(disjoint.get_from_index(1).is_none());
            assert!(disjoint.is_given(4));
            // A free entry, outside the range, a wrong generation.
            assert!(disjoint.get_mut_from_index(2).is_none());
            assert!(disjoint.get_mut_from_index(99).is_none());
            assert!(disjoint.get_mut(ids[2]).is_none());
            assert_eq!(disjoint.get_from_index(0), Some(&0));
            *four += 10;
            *one += 10;
        }
        assert_eq!(g.values().copied().collect::<Vec<_>>(), [0, 11, 3, 14]);
    }

    #[test]
    fn get_many_mut_preserves_order_for_large_batches() {
        let mut seq = GenVec::new();
        let ids = core::array::from_fn::<_, 32, _>(|index| seq.insert(index));
        let ordered = core::array::from_fn::<_, 32, _>(|position| ids[31 - position]);

        let values = seq.try_get_many_mut(ordered).unwrap();
        for (position, value) in values.into_iter().enumerate() {
            assert_eq!(*value, 31 - position);
            *value += position;
        }
        assert!(seq.values().all(|&value| value == 31));
        assert_eq!(seq.try_get_many_mut([] as [usize; 0]), Ok([]));
    }

    #[test]
    fn get_many_mut_reports_invalid_indices_and_generations() {
        let mut seq = GenVec::new();
        let ids = core::array::from_fn::<_, 32, _>(|index| seq.insert(index));
        let mut indices = core::array::from_fn::<_, 32, _>(|index| index);
        indices[1] = indices[0];
        indices[2] = 100;
        assert_eq!(seq.try_get_many_mut(indices), Err(ManyMutError::OverlappingIndices));
        indices.swap(1, 2);
        assert_eq!(seq.try_get_many_mut(indices), Err(ManyMutError::IndexOutOfBounds));

        seq.remove(ids[0]);
        assert_eq!(seq.try_get_many_mut([0, 1]), Err(ManyMutError::IndexOutOfBounds));
        assert_eq!(seq.try_get_many_mut(ids), Err(ManyMutError::OverlappingIndices));
        let replacement = seq.insert(100);
        assert_eq!(replacement.index(), ids[0].index());
        assert_eq!(seq.try_get_many_mut(ids.map(|id| id.untyped())), Err(ManyMutError::OverlappingIndices));
        assert_eq!(seq.get_many_mut([replacement, ids[1]]).map(|[a, b]| (*a, *b)), Some((100, 1)));
    }

    #[test]
    fn extend_complexe_struct() {
        let mut src = GenVec::new();
        let first = src.insert(Cell { next: GenID::NULL, value: 1 });
        src.insert(Cell { next: first, value: 2 });

        let mut dest = GenVec::new();
        let first = dest.insert(Cell { next: GenID::NULL, value: 3 });
        dest.insert(Cell { next: first, value: 4 });

        src.extend(dest.into_iter());

        let ids = src.iter().map(|(_, v)| v.value).collect::<std::collections::HashSet<_>>();
        assert_eq!(ids.len(), 4);
    }

    #[test]
    fn merge_complexe_struct() {
        let mut src = GenVec::new();
        let first = src.insert(Cell { next: GenID::NULL, value: 1 });
        src.insert(Cell { next: first, value: 2 });

        let mut dest = GenVec::new();
        let mut first = dest.insert(Cell { next: GenID::NULL, value: 3 });
        let mut second = dest.insert(Cell { next: first, value: 4 });

        let updater = src.merge(&mut dest);

        assert_eq!(dest.len(), 0);

        first.update_id(&updater);
        second.update_id(&updater);

        assert_eq!(src[first].next, GenID::NULL);
        assert_eq!(src[first].value, 3);
        assert_eq!(src[second].next, first);
        assert_eq!(src[second].value, 4);
    }

    #[test]
    fn extend_common_struct() {
        let mut g = [1, 2, 3].into_iter().collect::<GenVec<_>>();
        assert_eq!(g.len(), 3);

        g.extend([4, 5]);
        assert_eq!(g.len, 5);
    }

    #[test]
    fn iter_size_hint_check() {
        let g = [1, 2, 3, 4, 5].into_iter().collect::<GenVec<_>>();
        let mut it = g.iter();

        for i in (1..=5).rev() {
            assert_eq!(it.size_hint().0, i);
            assert_eq!(it.size_hint().1, Some(i));
            it.next();
        }
    }

    #[test]
    fn iter_mut_size_hint_check() {
        let mut g = [1, 2, 3, 4, 5].into_iter().collect::<GenVec<_>>();
        let mut it = g.iter_mut();

        for i in (1..=5).rev() {
            assert_eq!(it.size_hint().0, i);
            assert_eq!(it.size_hint().1, Some(i));
            it.next();
        }
    }

    #[test]
    fn into_iter_mut_size_hint_check() {
        let g = [1, 2, 3, 4, 5].into_iter().collect::<GenVec<_>>();
        let mut it = g.into_iter();

        for i in (1..=5).rev() {
            assert_eq!(it.size_hint().0, i);
            assert_eq!(it.size_hint().1, Some(i));
            it.next();
        }
    }

    #[test]
    fn basic() {
        let mut g = GenVec::new();
        assert_eq!(g.len(), 0);

        let a = g.insert(42);
        assert_eq!(g.len(), 1);
        assert_eq!(g[a], 42);
        assert_eq!(g.get(a), Some(&42));

        let b = g.insert(43);
        assert_eq!(g.len(), 2);
        assert_eq!(g[b], 43);
        assert_eq!(g.get(b), Some(&43));

        assert_eq!(g.remove(a).unwrap(), 42);
        assert_eq!(g.remove(a), None);
        assert_eq!(g.len(), 1);

        assert_eq!(g.remove(b).unwrap(), 43);
        assert_eq!(g.len(), 0);
    }

    #[test]
    fn into_iter() {
        assert_eq!(GenVec::<i32>::new().into_iter().next(), None);

        let x = GenVec::from_iter([10, 20, 30]);
        assert_eq!(x.len(), 3);

        assert_eq!(x[x.index_to_id(0)], 10);
        assert_eq!(x[x.index_to_id(1)], 20);
        assert_eq!(x[x.index_to_id(2)], 30);

        assert_eq!(x.into_values().collect::<Vec<_>>(), vec![10, 20, 30]);
    }

    #[test]
    fn clear_check() {
        let mut v = GenVec::new();
        let a = v.insert(42);

        assert_eq!(v.get(a), Some(&42));
        v.remove_all();
        assert_eq!(v.get(a), None);
    }

    #[test]
    fn check_generation() {
        let mut v = GenVec::new();
        let a = v.insert(42);
        assert_eq!(v.get(a), Some(&42));
        assert_eq!(v.remove(a), Some(42));
        let b = v.insert(50);
        assert_eq!(v.get(b), Some(&50));
        assert_eq!(v.get(a), None);
        assert_ne!(a, b);
    }

    #[test]
    fn saturation() {
        let mut v = GenSeq::<i32, u8, Vec<Entry<i32, u8>>>::new();

        assert_eq!(v.len(), 0);

        for i in 0..300 {
            let a = v.insert(i);
            v.remove(a);
        }

        assert_eq!(v.len(), 0);
        //dbg!(v);
    }

    #[test]
    fn wrapping() {
        let mut v = GenSeq::<i32, Wrapping<u8>, Vec<Entry<i32, Wrapping<u8>>>>::new();

        assert_eq!(v.len(), 0);

        let first_key = v.insert(1000);
        v.remove(first_key);

        let second_key = v.insert(2000);
        v.remove(second_key);

        for i in 0..254 {
            let a = v.insert(i);
            v.remove(a);
        }

        let first_key_wrapped = v.insert(3000);

        assert_eq!(v.len(), 1);
        assert_eq!(first_key_wrapped, first_key);
        assert_ne!(second_key, first_key);

        // dbg!(first_key_wrapped);
        // dbg!(first_key);
        debug_assert_eq!(v.get(first_key_wrapped), Some(&3000));
        // the key was wrapped
        debug_assert_eq!(v.get(first_key), Some(&3000));

        debug_assert_eq!(v.get(second_key), None);
    }

    #[test]
    fn showcase() {
        let mut entities = GenVec::new();
        let enemy = entities.insert("zoombie");

        assert_eq!(enemy.get(&entities), Some(&"zoombie"));
        assert_eq!(entities[enemy], "zoombie");
        assert!(entities.get(enemy).is_some());

        entities.remove(enemy); // the key is no longer valid
        assert!(entities.get(enemy).is_none()); // the value don't exist

        entities.insert("slime");
        entities.insert("skeleton");

        for (id, entity) in entities {
            println!("{:?} => {}", id, entity)
        }
    }

    fn wrapping_about_to_wrap() -> GenSeq<i32, Wrapping<u8>, Vec<Entry<i32, Wrapping<u8>>>> {
        let mut v = GenSeq::<i32, Wrapping<u8>, Vec<Entry<i32, Wrapping<u8>>>>::new();

        for i in 0..255 {
            let a = v.insert(i);
            v.remove(a);
        }

        //dbg!(v);
        v
    }

    fn non_wrapping_about_to_wrap() -> GenSeq<i32, u8, Vec<Entry<i32, u8>>> {
        let mut v = GenSeq::<i32, u8, Vec<Entry<i32, u8>>>::new();

        for i in 0..255 {
            let a = v.insert(i);
            v.remove(a);
        }

        //dbg!(v);
        v
    }

    #[test]
    fn rollback_remove_empty() {
        let mut genvec = GenVec::new();
        // dbg!(&genvec);

        let id = genvec.insert(42);

        let old_gen = genvec.clone();

        // dbg!(&genvec);
        let removed = genvec.remove_from_index(id.index()).unwrap();
        // dbg!(&genvec);
        genvec.rollback_remove_index(id.index(), removed).unwrap();
        // dbg!(&genvec);

        assert_eq!(genvec, old_gen);
    }

    #[test]
    fn rollback_remove_wrapping_empty() {
        let mut genvec = GenSeq::<i32, Wrapping<Generation>, Vec<Entry<i32, Wrapping<Generation>>>>::new();
        let id = genvec.insert(42);

        let old_gen = genvec.clone();

        let removed = genvec.remove_from_index(id.index()).unwrap();
        genvec.rollback_remove_index(id.index(), removed).unwrap();

        assert_eq!(genvec, old_gen);
    }

    #[test]
    fn rollback_remove_wrapping() {
        let mut genvec = wrapping_about_to_wrap();
        let id = genvec.insert(42);

        let old_gen = genvec.clone();

        let removed = genvec.remove_from_index(id.index()).unwrap();
        genvec.rollback_remove_index(id.index(), removed).unwrap();

        assert_eq!(genvec, old_gen);
    }

    #[test]
    fn rollback_remove_wrapping_2() {
        let mut genvec = wrapping_about_to_wrap();
        genvec.insert(50);

        let id = genvec.insert(42);

        let old_gen = genvec.clone();

        let removed = genvec.remove_from_index(id.index()).unwrap();
        genvec.rollback_remove_index(id.index(), removed).unwrap();

        assert_eq!(genvec, old_gen);
    }

    #[test]
    fn rollback_remove_non_wrapping() {
        let mut genvec = non_wrapping_about_to_wrap();
        // dbg!(&genvec);
        let id = genvec.insert(42);
        // dbg!(&genvec);

        let old_gen = genvec.clone();

        let removed = genvec.remove_from_index(id.index()).unwrap();
        // dbg!(&genvec);

        genvec.rollback_remove_index(id.index(), removed).unwrap();
        // dbg!(&genvec);

        assert_eq!(genvec, old_gen);
    }

    #[test]
    fn rollback_remove_non_wrapping_2() {
        let mut genvec = non_wrapping_about_to_wrap();
        genvec.insert(50);

        // dbg!(&genvec);
        let id = genvec.insert(42);
        // dbg!(&genvec);

        let old_gen = genvec.clone();

        let removed = genvec.remove_from_index(id.index()).unwrap();
        // dbg!(&genvec);

        genvec.rollback_remove_index(id.index(), removed).unwrap();
        // dbg!(&genvec);

        assert_eq!(genvec, old_gen);
    }

    // rollback_insert

    #[test]
    fn rollback_insert_empty() {
        let mut genvec = GenVec::new();
        let old_gen = genvec.clone();

        // dbg!(&genvec);
        let id = genvec.insert(42);
        // dbg!(&genvec);
        genvec.rollback_insert(id).unwrap();

        assert_eq!(genvec, old_gen);
    }

    #[test]
    fn rollback_insert_wrapping_empty() {
        // We can't know if the gen vec is new or if the gen vec just wrapped

        let mut genvec = GenSeq::<i32, Wrapping<Generation>, Vec<Entry<i32, Wrapping<Generation>>>>::new();
        let old_gen = genvec.clone();

        dbg!(&genvec);
        let id = genvec.insert(42);
        dbg!(&genvec);
        genvec.rollback_insert(id).unwrap();
        dbg!(&genvec);

        assert_eq!(genvec, old_gen);
    }

    #[test]
    fn rollback_insert_wrapping_3() {
        // We can't know if the gen vec is new or if the gen vec just wrapped

        let mut genvec = GenSeq::<i32, Wrapping<Generation>, Vec<Entry<i32, Wrapping<Generation>>>>::new();
        let _id = genvec.insert(45);

        let old_gen = genvec.clone();

        dbg!(&genvec);
        let id = genvec.insert(42);
        dbg!(&genvec);
        genvec.rollback_insert(id).unwrap();
        dbg!(&genvec);

        assert_eq!(genvec, old_gen);
    }

    #[test]
    fn rollback_insert_wrapping_dif() {
        let mut genvec = GenSeq::<i32, Wrapping<Generation>, Vec<Entry<i32, Wrapping<Generation>>>>::new();
        let id = genvec.insert(45);
        genvec.remove(id);
        assert_ne!(genvec, GenSeq::<i32, Wrapping<Generation>, Vec<Entry<i32, Wrapping<Generation>>>>::new());
    }

    #[test]
    fn rollback_insert_wrapping_4() {
        let mut genvec = GenSeq::<i32, Wrapping<Generation>, Vec<Entry<i32, Wrapping<Generation>>>>::new();
        let _ = genvec.insert(45);

        //dbg!(&genvec);
        let id = genvec.insert(42);
        //dbg!(&genvec);
        genvec.rollback_insert(id).unwrap();
        //dbg!(&genvec);

        let mut old_gen: GenSeq<i32, Wrapping<Generation>, Vec<Entry<i32, Wrapping<Generation>>>> = GenSeq::new();
        old_gen.insert(50);

        assert_ne!(genvec, old_gen);
    }

    #[test]
    fn rollback_insert_wrapping() {
        let mut genvec = wrapping_about_to_wrap();
        let old_gen = genvec.clone();

        // dbg!(&genvec);
        let id = genvec.insert(42);
        // dbg!(&genvec);
        genvec.rollback_insert(id).unwrap();
        // dbg!(&genvec);

        assert_eq!(genvec, old_gen);
    }

    #[test]
    fn rollback_insert_wrapping_2() {
        let mut genvec = wrapping_about_to_wrap();
        let old_gen = genvec.clone();

        // dbg!(&genvec);
        let id = genvec.insert(42);
        // dbg!(&genvec);
        genvec.rollback_insert(id).unwrap();

        assert_eq!(genvec, old_gen);
    }

    #[test]
    fn rollback_insert_non_wrapping() {
        let mut genvec = non_wrapping_about_to_wrap();
        let old_gen = genvec.clone();

        // dbg!(&genvec);
        let id = genvec.insert(42);
        // dbg!(&genvec);
        genvec.rollback_insert(id).unwrap();

        assert_eq!(genvec, old_gen);
    }

    #[test]
    fn rollback_insert_non_wrapping_2() {
        let mut genvec = non_wrapping_about_to_wrap();
        let old_gen = genvec.clone();

        // dbg!(&genvec);
        let id = genvec.insert(42);
        // dbg!(&genvec);
        genvec.rollback_insert(id).unwrap();

        assert_eq!(genvec, old_gen);
    }

    #[test]
    fn retain_test() {
        let mut g = GenVec::from_iter([1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(g.len(), 8);

        g.retain(|_id, x| x % 2 == 0);
        assert_eq!(g.len(), 4);

        assert!(g.into_values().eq([2, 4, 6, 8]));
    }
}

// Note: it is useless to have view_mut type (for iterating over slot) because this will break the invariant
// Todo: be able to change the generation of a slot ?
