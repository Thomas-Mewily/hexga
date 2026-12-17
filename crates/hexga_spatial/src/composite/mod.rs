//! Spatial structures made of other ones, with the same interface ([`ISpatial`]):
//!
//! - [`SpatialLayersOf`]: many structures of the same type, in any container ([`SpatialLayers`] for a [`GenVec`]).
//! - [`SpatialIntFloat`]: a spatial with integer coordinates and one with float coordinates, seen as one.
//!
//! The structures inside are independent: each one has its own acceleration index, and can be used on its own.
use super::*;
use crate::ispatial::{HitboxMut, whole_space};
use std::ops::ControlFlow;

mod layers;
pub use layers::*;

mod container;
pub use container::*;

mod int_float;
pub use int_float::*;

pub mod prelude {
    pub use super::int_float::{SpatialIntFloat, SpatialIntFloatHitbox, SpatialIntFloatKey, SpatialIntFloatWorld};
    pub use super::layers::{SpatialLayerKey, SpatialLayers, SpatialLayersOf};
}
pub mod traits {
    pub use super::container::{SpatialContainer, SpatialContainerMut, SpatialIntoLayers};
}

#[cfg(test)]
mod tests;

/// The rectangle of a view before and after a crop: `None` for the whole space.
fn crop_area<T, const N: usize>(area: &mut Option<RectOf<T, N>>, subrect: RectOf<T, N>)
where
    T: Number,
{
    // Not intersected with the whole space: it can't hold the whole range of a signed integer.
    *area = Some(match *area {
        Some(rect) => rect.intersect_or_empty(subrect),
        None => subrect,
    });
}

/// The values by mut of the keys of a view (all different, with the index where to put each one). `false` if one is missing.
///
/// [`GetManyMut`] needs the number of keys at compile time, and here it is only known at runtime.
fn get_many_entries_mut<'b, Vw, K, V, H, T, const N: usize>(view: &'b mut Vw, keys: &[(usize, K)], mut found: impl FnMut(usize, SpatialEntryMut<'b, K, V, H, T, N>)) -> bool
where
    Vw: ISpatialViewMut<K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N> + 'b,
    V: 'b,
    T: Number,
{
    match *keys {
        [] => true,
        [(index, key)] => match view.get_mut(key) {
            Some(entry) => {
                found(index, Vw::to_entry_mut(entry));
                true
            }
            None => false,
        },
        [(index_a, key_a), (index_b, key_b)] => match view.get_many_mut([key_a, key_b]) {
            Some([a, b]) => {
                found(index_a, Vw::to_entry_mut(a));
                found(index_b, Vw::to_entry_mut(b));
                true
            }
            None => false,
        },
        _ => {
            let mut indices: HashMap<K, usize> = keys.iter().map(|&(index, key)| (key, index)).collect();
            for entry in view.iter_mut_non_determinist() {
                if let Some(index) = indices.remove(&entry.key()) {
                    found(index, entry);
                    if indices.is_empty() {
                        return true;
                    }
                }
            }
            false
        }
    }
}

/// The entries by mut of a view made of other ones, the nearest to a target first.
///
/// The keys are sorted when it is made: prefer [`ISpatialIterNearestMut::nearest_mut`] for the nearest entry only.
pub struct SpatialCompositeNearestMut<'b, K, V, H, T, const N: usize>
where
    T: Number,
{
    keys: std::vec::IntoIter<K>,
    entries: HashMap<K, SpatialEntryMut<'b, K, V, H, T, N>>,
}
impl<'b, K, V, H, T, const N: usize> SpatialCompositeNearestMut<'b, K, V, H, T, N>
where
    K: SpatialKey,
    T: Number,
{
    fn new(keys: Vec<K>, entries: impl Iterator<Item = SpatialEntryMut<'b, K, V, H, T, N>>) -> Self {
        let wanted: std::collections::HashSet<K> = keys.iter().copied().collect();
        Self {
            entries: entries.filter(|entry| wanted.contains(&entry.key())).map(|entry| (entry.key(), entry)).collect(),
            keys: keys.into_iter(),
        }
    }
}
impl<'b, K, V, H, T, const N: usize> Iterator for SpatialCompositeNearestMut<'b, K, V, H, T, N>
where
    K: SpatialKey,
    T: Number,
{
    type Item = SpatialEntryMut<'b, K, V, H, T, N>;

    fn next(&mut self) -> Option<Self::Item> {
        self.keys.find_map(|key| self.entries.remove(&key))
    }
}

/// The entries moved out of a structure, in the order of the keys.
fn into_nearest<K, V, H, T, const N: usize>(keys: Vec<K>, entries: impl Iterator<Item = SpatialEntry<K, V, H, T, N>>) -> std::vec::IntoIter<SpatialEntry<K, V, H, T, N>>
where
    K: SpatialKey,
{
    let mut entries: HashMap<K, SpatialEntry<K, V, H, T, N>> = entries.map(|entry| (entry.key, entry)).collect();
    keys.into_iter().filter_map(|key| entries.remove(&key)).collect::<Vec<_>>().into_iter()
}

/// What every view made of other ones implements the same way, from a few methods:
/// `area`, `crop_to`, `look_at`, `entry`, `query`, `hitbox_of`, `len_hint`.
macro_rules! impl_composite_view {
    ([$($param:tt)*] $view:ty, $key:ty, $value:ty, $hitbox:ty, $t:ty, where [$($bound:tt)*]) => {
        impl<$($param)*> GetPosition<$t, N> for $view where $($bound)* {
            fn pos(&self) -> Vector<$t, N> {
                self.area().pos
            }
        }
        impl<$($param)*> GetSize<$t, N> for $view where $($bound)* {
            fn size(&self) -> Vector<$t, N> {
                self.area().size
            }
        }
        /// Moves the view: never refused.
        impl<$($param)*> SetPosition<$t, N> for $view where $($bound)* {
            fn set_pos(&mut self, pos: Vector<$t, N>) -> bool {
                self.set_rect(RectOf::new(pos, self.size()))
            }
        }
        /// Resizes the view from its start: never refused.
        impl<$($param)*> SetSize<$t, N> for $view where $($bound)* {
            fn set_size(&mut self, size: Vector<$t, N>) -> bool {
                self.set_rect(RectOf::new(self.pos(), size))
            }
        }
        /// Never refused: the space has no bounds.
        impl<$($param)*> SetRectangle<$t, N> for $view where $($bound)* {
            fn set_rect(&mut self, rect: RectOf<$t, N>) -> bool {
                self.look_at(rect);
                true
            }
            unsafe fn set_rect_unchecked(&mut self, rect: RectOf<$t, N>) {
                self.look_at(rect);
            }
            unsafe fn set_rect_cropped(&mut self, _: RectOf<$t, N>, subrect: RectOf<$t, N>) {
                self.crop_to(subrect);
            }
        }

        /// By the key of the composite: the reference to a value is its entry.
        impl<$($param)*> CollectionIndex<$key> for $view where $($bound)* {
            type Output = $value;
            type Ref<'b>
                = SpatialEntryRef<'b, $key, $value, $hitbox, $t, N>
            where
                Self: 'b;
        }
        impl<$($param)*> Get<$key> for $view where $($bound)* {
            fn get<'b>(&'b self, key: $key) -> Option<Self::Ref<'b>>
            where
                Self::Output: 'b,
            {
                self.entry(key)
            }
        }
        impl<$($param)*> ISpatialGetValue<$key, $value, $hitbox, $t, N> for $view where $($bound)* {
            fn to_entry<'b>(entry: Self::Ref<'b>) -> SpatialEntryRef<'b, $key, $value, $hitbox, $t, N>
            where
                Self: 'b,
            {
                entry
            }
        }
        impl<$($param)*> ISpatialGetHitbox<$key, $hitbox> for $view where $($bound)* {
            fn get_hitbox(&self, key: $key) -> Option<$hitbox> {
                self.hitbox_of(key)
            }
        }

        impl<'v, $($param)*> SpatialNearestSource<$key, $hitbox, $t, N> for &'v $view where $($bound)* {
            fn nearest_len(&self) -> usize {
                self.len_hint()
            }
            fn nearest_view(&self) -> Option<RectOf<$t, N>> {
                // The views inside are already cropped.
                None
            }
            fn nearest_query(&self, area: Option<RectOf<$t, N>>) -> impl Iterator<Item = $key> {
                self.query(area).into_iter()
            }
            fn nearest_distance<Q>(&self, key: $key, target: &Q) -> Option<($t, RectOf<$t, N>)>
            where
                $hitbox: Distance<Q, Output = $t>,
            {
                let hitbox = self.hitbox_of(key)?;
                Some((hitbox.distance_to(target), hitbox.bounding_box()))
            }
        }
        impl<$($param)*> ISpatialIterNearestId<$key, $hitbox, $t, N> for $view where $($bound)* {
            type IterNearestId<'b, Q, W>
                = SpatialNearestIds<$key, $hitbox, $t, N, Q, &'b Self, W>
            where
                Self: 'b,
                $hitbox: 'b + Distance<Q, Output = $t>,
                Q: 'b,
                W: BorrowMut<SpatialNearestSearch<$key, $t, N>>;
            fn iter_nearest_id_in<'b, Q, W>(&'b self, buffer: W, search: SpatialNearest<$key, Q, $t, N>) -> Self::IterNearestId<'b, Q, W>
            where
                $hitbox: 'b + Distance<Q, Output = $t>,
                Q: 'b,
                W: BorrowMut<SpatialNearestSearch<$key, $t, N>>,
            {
                SpatialNearestIds::new_in(buffer, self, search)
            }
        }
        impl<$($param)*> ISpatialIterNearest<$key, $value, $hitbox, $t, N> for $view where $($bound)* {
            type IterNearest<'b, Q, W>
                = SpatialNearestRefs<'b, Self, SpatialNearestIds<$key, $hitbox, $t, N, Q, &'b Self, W>, $key, $value, $hitbox, $t, N>
            where
                Self: 'b,
                $value: 'b,
                $hitbox: 'b + Distance<Q, Output = $t>,
                Q: 'b,
                W: BorrowMut<SpatialNearestSearch<$key, $t, N>>;
            fn iter_nearest_in<'b, Q, W>(&'b self, buffer: W, search: SpatialNearest<$key, Q, $t, N>) -> Self::IterNearest<'b, Q, W>
            where
                $value: 'b,
                $hitbox: 'b + Distance<Q, Output = $t>,
                Q: 'b,
                W: BorrowMut<SpatialNearestSearch<$key, $t, N>>,
            {
                SpatialNearestRefs::new(self, SpatialNearestIds::new_in(buffer, self, search))
            }
        }
    };
}

/// The same for the views by mut: `entry_mut`, `many_entries_mut`.
macro_rules! impl_composite_view_mut {
    ([$($param:tt)*] $view:ty, $key:ty, $value:ty, $hitbox:ty, $t:ty, where [$($bound:tt)*]) => {
        impl<$($param)*> CollectionIndexMut<$key> for $view where $($bound)* {
            type OutputMut = $value;
            type RefMut<'b>
                = SpatialEntryMut<'b, $key, $value, $hitbox, $t, N>
            where
                Self: 'b;
        }
        impl<$($param)*> GetMut<$key> for $view where $($bound)* {
            fn get_mut<'b>(&'b mut self, key: $key) -> Option<Self::RefMut<'b>>
            where
                Self::OutputMut: 'b,
            {
                self.entry_mut(key)
            }
        }
        /// [`ManyMutError::IndexOutOfBounds`] for a missing entry, or an entry outside of the view.
        impl<$($param)*> GetManyMut<$key> for $view where $($bound)* {
            fn try_get_many_mut<'b, const M: usize>(&'b mut self, keys: [$key; M]) -> Result<[Self::RefMut<'b>; M], ManyMutError>
            where
                Self::OutputMut: 'b,
            {
                if have_duplicates(&keys) {
                    return Err(ManyMutError::OverlappingIndices);
                }
                let mut entries: [Option<Self::RefMut<'b>>; M] = std::array::from_fn(|_| None);
                if !self.many_entries_mut(&keys, |index, entry| entries[index] = Some(entry)) {
                    return Err(ManyMutError::IndexOutOfBounds);
                }
                Ok(entries.map(|entry| entry.expect("every entry was found")))
            }
        }
        impl<$($param)*> ISpatialGetValueMut<$key, $value, $hitbox, $t, N> for $view where $($bound)* {
            fn to_entry_mut<'b>(entry: Self::RefMut<'b>) -> SpatialEntryMut<'b, $key, $value, $hitbox, $t, N>
            where
                Self: 'b,
            {
                entry
            }
        }
        impl<$($param)*> ISpatialIterNearestMut<$key, $value, $hitbox, $t, N> for $view where $($bound)* {
            type IterNearestMut<'b, Q, W>
                = SpatialCompositeNearestMut<'b, $key, $value, $hitbox, $t, N>
            where
                Self: 'b,
                $value: 'b,
                $hitbox: 'b + Distance<Q, Output = $t>,
                Q: 'b,
                W: BorrowMut<SpatialNearestSearch<$key, $t, N>>;
            fn iter_nearest_mut_in<'b, Q, W>(&'b mut self, buffer: W, search: SpatialNearest<$key, Q, $t, N>) -> Self::IterNearestMut<'b, Q, W>
            where
                $value: 'b,
                $hitbox: 'b + Distance<Q, Output = $t>,
                Q: 'b,
                W: BorrowMut<SpatialNearestSearch<$key, $t, N>>,
            {
                let keys = SpatialNearestIds::new_in(buffer, &*self, search).collect();
                SpatialCompositeNearestMut::new(keys, self.into_iter())
            }
            /// Only looks for the nearest one, instead of sorting them all.
            fn nearest_mut_with<'b, Q>(&'b mut self, search: SpatialNearest<$key, Q, $t, N>) -> Option<SpatialEntryMut<'b, $key, $value, $hitbox, $t, N>>
            where
                $value: 'b,
                $hitbox: 'b + Distance<Q, Output = $t>,
                Q: 'b,
            {
                let key = SpatialNearestIds::new(&*self, search).next()?;
                self.entry_mut(key)
            }
        }
    };
}

/// The same for the moving views, from [`ISpatialViewMove::get_entry_move`].
macro_rules! impl_composite_view_move {
    ([$($param:tt)*] $view:ty, $s:ty, $key:ty, $value:ty, $hitbox:ty, $t:ty, where [$($bound:tt)*]) => {
        impl<$($param)*> ISpatialIterNearestMove<$s, $key, $value, $hitbox, $t, N> for $view where $($bound)* {
            fn for_each_nearest_move_in<Q, Func, W>(&mut self, mut buffer: W, search: SpatialNearest<$key, Q, $t, N>, mut f: Func)
            where
                $hitbox: Distance<Q, Output = $t>,
                Func: FnMut(SpatialEntryMove<'_, $s, $key, $value, $hitbox, $t, N>) -> ControlFlow<()>,
                W: BorrowMut<SpatialNearestSearch<$key, $t, N>>,
            {
                let state = BorrowMut::borrow_mut(&mut buffer);
                state.reset_from_source::<_, $hitbox, _>(&search, &&*self);
                let target = search.into_target();
                // The view is only borrowed during a step of the search: the entry then borrows it by mut.
                while let Some(key) = state.next_from::<_, $hitbox, _>(&&*self, &target) {
                    let Some(entry) = self.get_entry_move(key) else {
                        continue;
                    };
                    if f(entry).is_break() {
                        break;
                    }
                }
            }
            fn nearest_move_with<Q>(&mut self, search: SpatialNearest<$key, Q, $t, N>) -> Option<SpatialEntryMove<'_, $s, $key, $value, $hitbox, $t, N>>
            where
                $hitbox: Distance<Q, Output = $t>,
            {
                let key = SpatialNearestIds::<_, $hitbox, _, N, _, _>::new(&*self, search).next()?;
                self.get_entry_move(key)
            }
        }
    };
}
pub(crate) use {impl_composite_view, impl_composite_view_move, impl_composite_view_mut};
