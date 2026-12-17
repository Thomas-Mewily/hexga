//! The spatial interface: a query is a view, cropped, then iterated.
//!
//! ```text
//! let mut view = spatial.view(); // ISpatialGetView: a read only view of the whole space
//! view.crop(rect);               // Crop: keeps the part inside `rect`
//! for entry in view { }          // IntoIterator: the entries inside it
//! ```
//!
//! | Get the view            | View                 | Entries              | Implemented by                    |
//! |-------------------------|----------------------|----------------------|-----------------------------------|
//! | [`ISpatialGetView`]     | [`ISpatialView`]     | [`SpatialEntryRef`]  | grids, infinite grids, spatials   |
//! | [`ISpatialGetViewMut`]  | [`ISpatialViewMut`]  | [`SpatialEntryMut`]  | grids, infinite grids, spatials   |
//! | [`ISpatialGetViewMove`] | [`ISpatialViewMove`] | [`SpatialEntryMove`] | spatials (a grid cell can't move) |
//!
//! Structures can be put together, with the same interface: many of the same type ([`SpatialLayersOf`]), or one with
//! integer coordinates and one with float ones ([`SpatialIntFloat`]).
//!
//! A [`SpatialEntryMove`] borrows the acceleration index of the structure ([`SpatialMove`]): they are given one
//! at a time ([`ISpatialIterMove::for_each_move`]...), and an entry whose hitbox changed is moved in the index when
//! dropped.
//!
//! [`ISpatial`] also owns its entries: it iterates over [`SpatialEntry`] by value.
//!
//! The nearest entries to a shape ([`ISpatialIterNearest`]...) are found from their keys ([`ISpatialIterNearestId`]).
//!
//! The shape can be a hitbox that is not inserted: the nearest entries to it ([`ISpatialIterNearest::iter_nearest_hitbox`]),
//! the ones inside it, touching or overlapping ([`ISpatialIterNearest::iter_in_hitbox`]), and the ones within a distance of a
//! shape ([`ISpatialIterNearest::iter_within`], with [`SpatialNearest::with_max_distance`]).
//!
//! The rectangle of a view (and the one given to [`Crop`]) uses the coordinates of the view:
//! relative to the view for a [`GridView`] (its position is zero), the ones of the space otherwise.
//! The key of an entry is always the one of the spatial structure, also to get an entry by key ([`Get`], which gives the
//! entry, and [`ISpatialGetValue::get_value`], which gives the value).
use super::*;
use hexga_math::distance::{DistanceDefault, ShapeWithDistance};
use hexga_utils::dirty::{IsDirty, SetDirty};
use std::ops::ControlFlow;

mod edit_policy;
pub use edit_policy::{DirtyRegion, EditPolicy};

mod nearest;
pub use nearest::{
    ISpatialGetHitbox, ISpatialIntoIterNearest, ISpatialIterNearest, ISpatialIterNearestId, ISpatialIterNearestMove, ISpatialIterNearestMut, SpatialNearest,
    SpatialNearestIds, SpatialNearestIter, SpatialNearestRefs, SpatialNearestSearch, SpatialNearestSource, SpatialNearestTake, SpatialNearestTarget,
};

pub mod prelude {
    pub use super::traits::*;
    pub use super::{DirtyRegion, SpatialEntry, SpatialEntryMove, SpatialEntryMut, SpatialEntryOf, SpatialEntryRef, SpatialMoveResult, SpatialNearest};
}

pub mod traits {
    pub use super::{
        EditPolicy, ISpatial, ISpatialGetHitbox, ISpatialGetValue, ISpatialGetValueMut, ISpatialGetView, ISpatialGetViewMove, ISpatialGetViewMut, ISpatialIntoIterNearest,
        ISpatialIter, ISpatialIterMove, ISpatialIterMut, ISpatialIterNearest, ISpatialIterNearestId, ISpatialIterNearestMove, ISpatialIterNearestMut, ISpatialView,
        ISpatialViewMove, ISpatialViewMut, SpatialHitbox, SpatialIndex, SpatialIndexInsert, SpatialIndexMove, SpatialIndexQuery, SpatialIndexRemove, SpatialKey, SpatialMove, SpatialMover,
        SpatialNearestTarget,
    };
    pub use hexga_core::collections::Merge;
}

/// The shape of an entry: where it is.
///
/// A spatial entity is a [`RectOf`]. A grid cell is [`RectOf::SIZED_ONE`]: the shape of a cell, its position is
/// its key (and its bounding box).
pub trait SpatialHitbox<T, const N: usize>: GetRectangle<T, N> + Distance<Output = T>
where
    T: Number,
{
    /// Only if it is an perfect rectangle, axis aligned
    const IS_RECTANGLE: bool = false;

    /// A margin kept around the hitbox, to move it less often in the acceleration structure (zero by default).
    fn extra_margin(&self) -> T {
        T::ZERO
    }
    fn bounding_box(&self) -> RectOf<T, N> {
        self.rect()
    }

    fn bounding_box_with_margin(&self) -> RectOf<T, N> {
        grown(self.bounding_box(), self.extra_margin())
    }
}
impl<T, const N: usize> SpatialHitbox<T, N> for RectOf<T, N>
where
    T: Number,
    DistanceDefault: DistancePolicy<T>,
{
    const IS_RECTANGLE: bool = true;
}
impl<T, const N: usize> SpatialHitbox<T, N> for MinMax<T, N>
where
    T: Number,
    DistanceDefault: DistancePolicy<T>,
{
    const IS_RECTANGLE: bool = true;
}
impl<S, P, T, const N: usize> SpatialHitbox<T, N> for ShapeWithDistance<S, P>
where
    T: Number,
    Self: GetRectangle<T, N> + Distance<Output = T>,
{
}

/// The rectangle grown by `margin` on each side: unchanged for a margin that isn't positive (`0`, negative, NaN).
pub(crate) fn grown<T, const N: usize>(rect: RectOf<T, N>, margin: T) -> RectOf<T, N>
where
    T: Number,
{
    if !(margin > T::ZERO) {
        return rect;
    }
    RectOf::new(rect.pos - Vector::splat(margin), rect.size + Vector::splat(margin + margin))
}

/// The key of an entry of a spatial structure: the position of a cell in a grid, the id of an entity in a spatial...
///
/// Keys are ordered ([`Self::key_cmp`]): the deterministic iterations ([`ISpatialIter::iter`]...) sort by key, and
/// the nearest searches give the entries at the same distance in this order.
pub trait SpatialKey: Copy + Eq + std::hash::Hash {
    fn key_cmp(&self, other: &Self) -> Ordering;
}
macro_rules! impl_spatial_key {
    ($($ty:ty),*) => {$(
        impl SpatialKey for $ty {
            fn key_cmp(&self, other: &Self) -> Ordering {
                Ord::cmp(self, other)
            }
        }
    )*};
}
impl_spatial_key!(u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize, bool, char, &'static str);
/// By slot, then generation.
impl<T, Gen: GenerationalIndex> SpatialKey for GenIDOf<T, Gen> {
    fn key_cmp(&self, other: &Self) -> Ordering {
        Ord::cmp(self, other)
    }
}
/// Row major: the last axis first, like the cells of a grid.
impl<Idx: Integer, const N: usize> SpatialKey for Vector<Idx, N> {
    fn key_cmp(&self, other: &Self) -> Ordering {
        for axis in (0..N).rev() {
            match self[axis].partial_cmp(&other[axis]) {
                Some(Ordering::Equal) | None => continue,
                Some(order) => return order,
            }
        }
        Ordering::Equal
    }
}

/// An entry moved out of a spatial structure ([`ISpatial`]): its key, its value, its hitbox and its bounding box.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpatialEntry<K, V, H, T, const N: usize> {
    pub key: K,
    pub value: V,
    pub hitbox: H,
    /// The rectangle containing the hitbox: where the spatial structure finds the entry.
    pub bounding_box: RectOf<T, N>,
}

impl<K, V, H, T, const N: usize> SpatialEntry<K, V, H, T, N> {
    /// The bounding box is the one of the hitbox.
    pub fn new(key: K, value: V, hitbox: H) -> Self
    where
        H: SpatialHitbox<T, N>,
        T: Number,
    {
        let bounding_box = hitbox.bounding_box();
        Self::new_with_bounding_box(key, value, hitbox, bounding_box)
    }
    pub const fn new_with_bounding_box(key: K, value: V, hitbox: H, bounding_box: RectOf<T, N>) -> Self {
        Self { key, value, hitbox, bounding_box }
    }
    /// The same entry, with another key.
    pub fn map_key<K2>(self, f: impl FnOnce(K) -> K2) -> SpatialEntry<K2, V, H, T, N> {
        SpatialEntry { key: f(self.key), value: self.value, hitbox: self.hitbox, bounding_box: self.bounding_box }
    }
}

/// An entry borrowed from a spatial structure: its key, its value (`V` is a reference), a reference to its hitbox and
/// its bounding box. Derefs to the value.
///
/// See [`SpatialEntryRef`] and [`SpatialEntryMut`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpatialEntryOf<'a, K, V, H, T, const N: usize>
where
    T: Number,
{
    pub(crate) key: K,
    pub(crate) value: V,
    pub(crate) hitbox: HitboxRef<'a, H>,
    /// The rectangle containing the hitbox: where the spatial structure finds the entry.
    pub(crate) bounding_box: RectOf<T, N>,
}

/// The hitbox of an entry: borrowed from the structure, or made for the entry when the structure stores another one (the
/// integer rectangle of a [`SpatialIntFloat`], given as a float one).
#[derive(Clone, Copy, Debug)]
pub(crate) enum HitboxRef<'a, H> {
    Borrowed(&'a H),
    Owned(H),
}
impl<'a, H> HitboxRef<'a, H> {
    const fn get(&self) -> &H {
        match self {
            Self::Borrowed(hitbox) => hitbox,
            Self::Owned(hitbox) => hitbox,
        }
    }
}
impl<'a, H> Deref for HitboxRef<'a, H> {
    type Target = H;
    fn deref(&self) -> &H {
        self.get()
    }
}
impl<'a, H: PartialEq> PartialEq for HitboxRef<'a, H> {
    fn eq(&self, other: &Self) -> bool {
        self.get() == other.get()
    }
}
impl<'a, H: Eq> Eq for HitboxRef<'a, H> {}
impl<'a, H: Hash> Hash for HitboxRef<'a, H> {
    fn hash<S: Hasher>(&self, state: &mut S) {
        self.get().hash(state);
    }
}

/// The same as [`HitboxRef`], for an entry that can move.
pub(crate) enum HitboxMut<'a, H> {
    Borrowed(&'a mut H),
    Owned(H),
}
impl<'a, H> Deref for HitboxMut<'a, H> {
    type Target = H;
    fn deref(&self) -> &H {
        match self {
            Self::Borrowed(hitbox) => hitbox,
            Self::Owned(hitbox) => hitbox,
        }
    }
}
impl<'a, H> DerefMut for HitboxMut<'a, H> {
    fn deref_mut(&mut self) -> &mut H {
        match self {
            Self::Borrowed(hitbox) => hitbox,
            Self::Owned(hitbox) => hitbox,
        }
    }
}

impl<'a, K, V, H, T, const N: usize> Deref for SpatialEntryOf<'a, K, V, H, T, N>
where
    T: Number,
    V: Deref,
{
    type Target = V::Target;

    fn deref(&self) -> &Self::Target {
        self.value.deref()
    }
}
impl<'a, K, V, H, T, const N: usize> DerefMut for SpatialEntryOf<'a, K, V, H, T, N>
where
    T: Number,
    V: DerefMut,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.value.deref_mut()
    }
}

impl<'a, K, V, H, T, const N: usize> SpatialEntryOf<'a, K, V, H, T, N>
where
    T: Number,
{
    /// The bounding box is the one of the hitbox.
    pub fn new(key: K, value: V, hitbox: &'a H) -> Self
    where
        H: SpatialHitbox<T, N>,
    {
        Self::new_with_bounding_box(key, value, hitbox, hitbox.bounding_box())
    }
    pub const fn new_with_bounding_box(key: K, value: V, hitbox: &'a H, bounding_box: RectOf<T, N>) -> Self {
        Self { key, value, hitbox: HitboxRef::Borrowed(hitbox), bounding_box }
    }
    /// The entry owns its hitbox: for a structure that doesn't store it as it is.
    pub const fn with_owned_hitbox(key: K, value: V, hitbox: H, bounding_box: RectOf<T, N>) -> Self {
        Self { key, value, hitbox: HitboxRef::Owned(hitbox), bounding_box }
    }
    /// The same entry, with another key.
    pub fn map_key<K2>(self, f: impl FnOnce(K) -> K2) -> SpatialEntryOf<'a, K2, V, H, T, N> {
        SpatialEntryOf { key: f(self.key), value: self.value, hitbox: self.hitbox, bounding_box: self.bounding_box }
    }

    pub const fn hitbox(&self) -> &H {
        self.hitbox.get()
    }
    pub const fn bounding_box(&self) -> RectOf<T, N> {
        self.bounding_box
    }
    pub fn value(&self) -> &V::Target
    where
        V: Deref,
    {
        self.value.deref()
    }
    pub fn value_mut(&mut self) -> &mut V::Target
    where
        V: DerefMut,
    {
        self.value.deref_mut()
    }
    /// The value with the lifetime of the borrow (`&'a V` or `&'a mut V`).
    pub fn into_value(self) -> V {
        self.value
    }

    /// Owns a clone of the value and of the hitbox.
    pub fn cloned(&self) -> SpatialEntry<K, V::Target, H, T, N>
    where
        K: Copy,
        V: Deref,
        V::Target: Clone,
        H: Clone,
    {
        SpatialEntry::new_with_bounding_box(self.key, self.value.deref().clone(), self.hitbox().clone(), self.bounding_box)
    }
}
impl<'a, K, V, H, T, const N: usize> SpatialEntryOf<'a, K, V, H, T, N>
where
    T: Number,
    K: SpatialKey,
{
    pub const fn key(&self) -> K {
        self.key
    }
}

/// An entry of a read only view ([`ISpatialView`]).
pub type SpatialEntryRef<'a, K, V, H, T, const N: usize> = SpatialEntryOf<'a, K, &'a V, H, T, N>;

/// An entry of a mutable view ([`ISpatialViewMut`]): the value can change, not where it is.
///
/// Use a [`SpatialEntryMove`] to change the hitbox.
pub type SpatialEntryMut<'a, K, V, H, T, const N: usize> = SpatialEntryOf<'a, K, &'a mut V, H, T, N>;

/// What happened to an entry whose hitbox changed ([`ISpatialViewMove::move_to`], [`SpatialEntryMove::apply`]).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct SpatialMoveResult {
    /// Moved in the acceleration index: it left its bounding box in the index (its margin included).
    pub reinserted: bool,
}

/// An entry of a moving view ([`ISpatialViewMove`]): the value and the hitbox can change. Derefs to the value.
///
/// It borrows the acceleration index `S` of the structure ([`SpatialMove`]), so the entries are given one at a time
/// ([`ISpatialIterMove::for_each_move`]...). When the hitbox changed ([`Self::hitbox_mut`]...), the entry is moved in
/// the index when dropped ([`Self::apply`] to do it before and know what happened). Forgetting it ([`std::mem::forget`])
/// is safe, but the index then keeps looking for the entry at its old place.
pub struct SpatialEntryMove<'a, S, K, V, H, T, const N: usize>
where
    S: SpatialMove<K, T, N> + 'a,
    T: Number,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
{
    pub(crate) key: K,
    pub(crate) value: &'a mut V,
    pub(crate) hitbox: HitboxMut<'a, H>,
    /// The bounding box of the entry in the index.
    pub(crate) indexed_box: RectOf<T, N>,
    pub(crate) mover: S::Mover<'a>,
    pub(crate) dirty_hitbox: bool,
}

impl<'a, S, K, V, H, T, const N: usize> SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: SpatialMove<K, T, N> + 'a,
    T: Number,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
{
    /// - `indexed_box`: the bounding box of the entry in the index.
    pub(crate) fn with_indexed(key: K, value: &'a mut V, hitbox: HitboxMut<'a, H>, indexed_box: RectOf<T, N>, mover: S::Mover<'a>) -> Self {
        Self { key, value, hitbox, indexed_box, mover, dirty_hitbox: false }
    }
    /// The same entry, with another key, its hitbox converted, and moved by another mover: for a structure made of other
    /// ones.
    pub(crate) fn convert<S2, K2, H2, T2>(
        self,
        key: impl FnOnce(K) -> K2,
        convert: impl FnOnce(HitboxMut<'a, H>, RectOf<T, N>, S::Mover<'a>) -> (HitboxMut<'a, H2>, RectOf<T2, N>, S2::Mover<'a>),
    ) -> SpatialEntryMove<'a, S2, K2, V, H2, T2, N>
    where
        S2: SpatialMove<K2, T2, N> + 'a,
        T2: Number,
        K2: SpatialKey,
        H2: SpatialHitbox<T2, N>,
    {
        let entry = std::mem::ManuallyDrop::new(self);
        // SAFETY: `entry` is never used again nor dropped, so each field is moved out of it once.
        let (value, hitbox, mover) = unsafe { (std::ptr::read(&entry.value), std::ptr::read(&entry.hitbox), std::ptr::read(&entry.mover)) };
        let (hitbox, indexed_box, mover) = convert(hitbox, entry.indexed_box, mover);
        SpatialEntryMove { key: key(entry.key), value, hitbox, indexed_box, mover, dirty_hitbox: entry.dirty_hitbox }
    }

    pub const fn key(&self) -> K {
        self.key
    }
    pub fn value(&self) -> &V {
        self.value
    }
    pub fn value_mut(&mut self) -> &mut V {
        self.value
    }
    pub fn hitbox(&self) -> &H {
        &self.hitbox
    }
    /// The entry is moved in the index when dropped.
    pub fn hitbox_mut(&mut self) -> &mut H {
        self.value_and_hitbox_mut().1
    }
    /// Returns the old hitbox. The entry is moved in the index when dropped.
    pub fn set_hitbox(&mut self, hitbox: H) -> H {
        std::mem::replace(self.hitbox_mut(), hitbox)
    }
    /// The entry is moved in the index when dropped.
    pub fn value_and_hitbox_mut(&mut self) -> (&mut V, &mut H) {
        self.dirty_hitbox = true;
        (self.value, &mut self.hitbox)
    }

    /// The rectangle containing the hitbox, also after a change of the hitbox.
    pub fn bounding_box(&self) -> RectOf<T, N> {
        self.hitbox.bounding_box()
    }

    /// Moves the entry in the index now if its hitbox changed (instead of when dropped).
    pub fn apply(mut self) -> SpatialMoveResult {
        self.apply_move()
    }

    /// Moves the entry in the index if its bounding box changed.
    fn apply_move(&mut self) -> SpatialMoveResult {
        if !std::mem::take(&mut self.dirty_hitbox) {
            return SpatialMoveResult::default();
        }
        let old = self.indexed_box;
        let new = self.hitbox.bounding_box();
        let reinserted = old != new;
        if reinserted {
            self.mover.move_entry(self.key, old, new);
            self.indexed_box = new;
        }
        SpatialMoveResult { reinserted }
    }

    /// Owns a clone of the value and of the hitbox.
    pub fn cloned(&self) -> SpatialEntry<K, V, H, T, N>
    where
        V: Clone,
        H: Clone,
    {
        SpatialEntry::new_with_bounding_box(self.key, self.value.clone(), self.hitbox().clone(), self.bounding_box())
    }
}

impl<'a, S, K, V, H, T, const N: usize> Deref for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: SpatialMove<K, T, N> + 'a,
    T: Number,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
{
    type Target = V;

    fn deref(&self) -> &V {
        self.value
    }
}
impl<'a, S, K, V, H, T, const N: usize> DerefMut for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: SpatialMove<K, T, N> + 'a,
    T: Number,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
{
    fn deref_mut(&mut self) -> &mut V {
        self.value
    }
}

impl<'a, S, K, V, H, T, const N: usize> IsDirty for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: SpatialMove<K, T, N> + 'a,
    T: Number,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
{
    /// The hitbox changed, and the entry wasn't moved in the index yet.
    fn is_dirty(&self) -> bool {
        self.dirty_hitbox
    }
}
impl<'a, S, K, V, H, T, const N: usize> SetDirty for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: SpatialMove<K, T, N> + 'a,
    T: Number,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
{
    /// Not dirty anymore: moves the entry in the index if its hitbox changed.
    fn set_dirty(&mut self, dirty: bool) -> &mut Self {
        if dirty {
            self.dirty_hitbox = true;
        } else {
            self.apply_move();
        }
        self
    }
}

impl<'a, S, K, V, H, T, const N: usize> Drop for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: SpatialMove<K, T, N> + 'a,
    T: Number,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
{
    fn drop(&mut self) {
        self.apply_move();
    }
}

/// The position and the size of an entry are the ones of its bounding box.
macro_rules! impl_entry_position {
    ([$($param:tt)*], $ty:ty, |$entry:ident| $bounding_box:expr, where $($bound:tt)*) => {
        impl<$($param)*, T, const N: usize> GetPosition<T, N> for $ty
        where
            $($bound)*
        {
            fn pos(&self) -> Vector<T, N> {
                let $entry = self;
                $bounding_box.pos
            }
        }
        impl<$($param)*, T, const N: usize> GetSize<T, N> for $ty
        where
            $($bound)*
        {
            fn size(&self) -> Vector<T, N> {
                let $entry = self;
                $bounding_box.size
            }
        }
    };
}
impl_entry_position!([K, V, H], SpatialEntry<K, V, H, T, N>, |entry| entry.bounding_box, where T: Number);
impl_entry_position!(['a, K, V, H], SpatialEntryOf<'a, K, V, H, T, N>, |entry| entry.bounding_box, where T: Number);
impl_entry_position!(['a, S, K, V, H], SpatialEntryMove<'a, S, K, V, H, T, N>, |entry| entry.bounding_box(), where S: SpatialMove<K, T, N>, T: Number, K: SpatialKey, H: SpatialHitbox<T, N>);

/// The distance between two entries is the one between their hitboxes.
macro_rules! impl_entry_distance {
    ([$($param:tt)*], $a:ty, $b:ty, where $($bound:tt)*) => {
        impl<$($param)*, H, T, const N: usize> Distance<$b> for $a
        where
            T: Number,
            H: SpatialHitbox<T, N>,
            $($bound)*
        {
            type Output = T;
            fn distance_to(&self, rhs: &$b) -> T {
                self.hitbox().distance_to(rhs.hitbox())
            }
        }
    };
}
impl_entry_distance!(['a, 'b, K, K2, V, V2], SpatialEntryOf<'a, K, V, H, T, N>, SpatialEntryOf<'b, K2, V2, H, T, N>, where);
impl_entry_distance!(
    ['a, 'b, S, S2, K, K2, V, V2],
    SpatialEntryMove<'a, S, K, V, H, T, N>,
    SpatialEntryMove<'b, S2, K2, V2, H, T, N>,
    where S: SpatialMove<K, T, N>, S2: SpatialMove<K2, T, N>, K: SpatialKey, K2: SpatialKey
);
impl_entry_distance!(
    ['a, 'b, S, K, K2, V, V2],
    SpatialEntryOf<'a, K2, V2, H, T, N>,
    SpatialEntryMove<'b, S, K, V, H, T, N>,
    where S: SpatialMove<K, T, N>, K: SpatialKey
);
impl_entry_distance!(
    ['a, 'b, S, K, K2, V, V2],
    SpatialEntryMove<'b, S, K, V, H, T, N>,
    SpatialEntryOf<'a, K2, V2, H, T, N>,
    where S: SpatialMove<K, T, N>, K: SpatialKey
);

/// An entry is a hitbox: the one of the entry, with the bounding box and the margin of the entry.
impl<'a, K, V, H, T, const N: usize> SpatialHitbox<T, N> for SpatialEntryOf<'a, K, V, H, T, N>
where
    T: Number,
    H: SpatialHitbox<T, N>,
{
    fn extra_margin(&self) -> T {
        self.hitbox().extra_margin()
    }
    fn bounding_box(&self) -> RectOf<T, N> {
        self.bounding_box
    }
}
/// An entry is a hitbox: the one of the entry (maybe changed), with its bounding box and margin.
impl<'a, S, K, V, H, T, const N: usize> SpatialHitbox<T, N> for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: SpatialMove<K, T, N> + 'a,
    T: Number,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
{
    fn extra_margin(&self) -> T {
        self.hitbox.extra_margin()
    }
    fn bounding_box(&self) -> RectOf<T, N> {
        SpatialEntryMove::bounding_box(self)
    }
}

/// Moves the hitbox: the entry is moved in the index when dropped.
impl<'a, S, K, V, H, T, const N: usize> SetPosition<T, N> for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: SpatialMove<K, T, N> + 'a,
    T: Number,
    K: SpatialKey,
    H: SpatialHitbox<T, N> + SetPosition<T, N>,
{
    fn set_pos(&mut self, pos: Vector<T, N>) -> bool {
        let applied = self.hitbox.set_pos(pos);
        self.dirty_hitbox |= applied;
        applied
    }
}
/// Resizes the hitbox: the entry is moved in the index when dropped.
impl<'a, S, K, V, H, T, const N: usize> SetSize<T, N> for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: SpatialMove<K, T, N> + 'a,
    T: Number,
    K: SpatialKey,
    H: SpatialHitbox<T, N> + SetSize<T, N>,
{
    fn set_size(&mut self, size: Vector<T, N>) -> bool {
        let applied = self.hitbox.set_size(size);
        self.dirty_hitbox |= applied;
        applied
    }
}
/// Changes the hitbox: the entry is moved in the index when dropped.
impl<'a, S, K, V, H, T, const N: usize> SetRectangle<T, N> for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: SpatialMove<K, T, N> + 'a,
    T: Number,
    K: SpatialKey,
    H: SpatialHitbox<T, N> + SetRectangle<T, N>,
{
    fn set_rect(&mut self, rect: RectOf<T, N>) -> bool {
        let applied = self.hitbox.set_rect(rect);
        self.dirty_hitbox |= applied;
        applied
    }
    unsafe fn set_rect_unchecked(&mut self, rect: RectOf<T, N>) {
        self.dirty_hitbox = true;
        unsafe { self.hitbox.set_rect_unchecked(rect) }
    }
}

impl<'a, S, K, V, H, T, const N: usize> fmt::Debug for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: SpatialMove<K, T, N> + 'a,
    T: Number + fmt::Debug,
    K: SpatialKey + fmt::Debug,
    V: fmt::Debug,
    H: SpatialHitbox<T, N> + fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SpatialEntryMove")
            .field("key", &self.key)
            .field("value", &self.value)
            .field("hitbox", self.hitbox())
            .field("bounding_box", &self.bounding_box())
            .finish()
    }
}

/// What [`ISpatialIter::par_iter_non_determinist`] returns: a rayon `ParallelIterator` with the `rayon` feature,
/// a regular [`Iterator`] without.
#[cfg(feature = "rayon")]
pub trait ParIterator: rayon::iter::ParallelIterator {}
#[cfg(feature = "rayon")]
impl<I: rayon::iter::ParallelIterator> ParIterator for I {}
/// What [`ISpatialIter::par_iter_non_determinist`] returns: a rayon `ParallelIterator` with the `rayon` feature,
/// a regular [`Iterator`] without.
#[cfg(not(feature = "rayon"))]
pub trait ParIterator: Iterator {}
#[cfg(not(feature = "rayon"))]
impl<I: Iterator> ParIterator for I {}

/// Iterates the entries of a view or a spatial structure by ref: implemented for every type whose reference is
/// [`IntoIterator`] over [`SpatialEntryRef`]. Use [`Self::iter`] for key order; `IntoIterator` follows storage order.
pub trait ISpatialIter<K, V, H, T, const N: usize>
where
    K: SpatialKey,
    T: Number,
{
    type IterNonDeterminist<'b>: Iterator<Item = SpatialEntryRef<'b, K, V, H, T, N>>
    where
        Self: 'b,
        V: 'b,
        H: 'b;
    type Iter<'b>: Iterator<Item = SpatialEntryRef<'b, K, V, H, T, N>>
    where
        Self: 'b,
        V: 'b,
        H: 'b;
    /// The entries in an order that depends on how the structure stores them: it can change between two runs, or
    /// after an insertion or a removal. No allocation to sort them.
    fn iter_non_determinist<'b>(&'b self) -> Self::IterNonDeterminist<'b>
    where
        V: 'b,
        H: 'b;
    /// The entries sorted by key ([`SpatialKey::key_cmp`]). Allocates to sort them.
    fn iter<'b>(&'b self) -> Self::Iter<'b>
    where
        V: 'b,
        H: 'b;
}
impl<Itself, K, V, H, T, const N: usize> ISpatialIter<K, V, H, T, N> for Itself
where
    for<'b> &'b Itself: IntoIterator<Item = SpatialEntryRef<'b, K, V, H, T, N>>,
    K: SpatialKey,
    T: Number,
{
    type IterNonDeterminist<'b>
        = <&'b Itself as IntoIterator>::IntoIter
    where
        Self: 'b,
        V: 'b,
        H: 'b;
    type Iter<'b>
        = std::vec::IntoIter<SpatialEntryRef<'b, K, V, H, T, N>>
    where
        Self: 'b,
        V: 'b,
        H: 'b;
    fn iter_non_determinist<'b>(&'b self) -> Self::IterNonDeterminist<'b>
    where
        V: 'b,
        H: 'b,
    {
        self.into_iter()
    }
    fn iter<'b>(&'b self) -> Self::Iter<'b>
    where
        V: 'b,
        H: 'b,
    {
        let mut entries: Vec<_> = self.into_iter().collect();
        entries.sort_unstable_by(|a, b| a.key().key_cmp(&b.key()));
        entries.into_iter()
    }
}

/// Iterates the entries of a view or a spatial structure by mut (the values can change, not where they are):
/// implemented for every type whose mutable reference is [`IntoIterator`] over [`SpatialEntryMut`].
pub trait ISpatialIterMut<K, V, H, T, const N: usize>
where
    K: SpatialKey,
    T: Number,
{
    type IterMutNonDeterminist<'b>: Iterator<Item = SpatialEntryMut<'b, K, V, H, T, N>>
    where
        Self: 'b,
        V: 'b,
        H: 'b;
    type IterMut<'b>: Iterator<Item = SpatialEntryMut<'b, K, V, H, T, N>>
    where
        Self: 'b,
        V: 'b,
        H: 'b;
    /// The entries in an order that depends on how the structure stores them: it can change between two runs, or
    /// after an insertion or a removal. No allocation to sort them.
    fn iter_mut_non_determinist<'b>(&'b mut self) -> Self::IterMutNonDeterminist<'b>
    where
        V: 'b,
        H: 'b;
    /// The entries sorted by key ([`SpatialKey::key_cmp`]). Allocates to sort them.
    fn iter_mut<'b>(&'b mut self) -> Self::IterMut<'b>
    where
        V: 'b,
        H: 'b;
}
impl<Itself, K, V, H, T, const N: usize> ISpatialIterMut<K, V, H, T, N> for Itself
where
    for<'b> &'b mut Itself: IntoIterator<Item = SpatialEntryMut<'b, K, V, H, T, N>>,
    K: SpatialKey,
    T: Number,
{
    type IterMutNonDeterminist<'b>
        = <&'b mut Itself as IntoIterator>::IntoIter
    where
        Self: 'b,
        V: 'b,
        H: 'b;
    type IterMut<'b>
        = std::vec::IntoIter<SpatialEntryMut<'b, K, V, H, T, N>>
    where
        Self: 'b,
        V: 'b,
        H: 'b;
    fn iter_mut_non_determinist<'b>(&'b mut self) -> Self::IterMutNonDeterminist<'b>
    where
        V: 'b,
        H: 'b,
    {
        self.into_iter()
    }
    fn iter_mut<'b>(&'b mut self) -> Self::IterMut<'b>
    where
        V: 'b,
        H: 'b,
    {
        let mut entries: Vec<_> = self.into_iter().collect();
        entries.sort_unstable_by(|a, b| a.key().key_cmp(&b.key()));
        entries.into_iter()
    }
}

/// Gives the entries of a moving view or spatial structure one at a time: their value and their hitbox can change.
///
/// An entry borrows the acceleration index `S` ([`SpatialEntryMove`]): an entry whose hitbox changed is moved in it
/// when dropped, at the end of each call.
pub trait ISpatialIterMove<S, K, V, H, T, const N: usize>
where
    S: SpatialMove<K, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    /// The entries in an order that depends on how the structure stores them.
    fn for_each_move_non_determinist<F>(&mut self, f: F)
    where
        F: FnMut(SpatialEntryMove<'_, S, K, V, H, T, N>);
    /// The entries sorted by key ([`SpatialKey::key_cmp`]). Allocates to sort them.
    fn for_each_move<F>(&mut self, f: F)
    where
        F: FnMut(SpatialEntryMove<'_, S, K, V, H, T, N>);
}

/// [`Get`] on a view, by the key of the spatial structure: the reference to a value is its entry
/// ([`SpatialEntryRef`], which derefs to the value). Only the entries inside the view (`None` for the other ones).
///
/// Names the entry in generic code ([`Self::to_entry`]), and gives the value for the lifetime of the borrow
/// ([`Self::get_value`]).
pub trait ISpatialGetValue<K, V, H, T, const N: usize>: Get<K, Output = V>
where
    T: Number,
{
    /// The reference returned by [`Get::get`] as an entry: the identity, since it is one.
    ///
    /// A bound `for<'a> Get<K, Ref<'a> = SpatialEntryRef<'a, ..>>` would say the same, but Rust then requires
    /// `Self: 'static` (the `where Self: 'a` of the reference type has to hold for every `'a`).
    fn to_entry<'a>(entry: Self::Ref<'a>) -> SpatialEntryRef<'a, K, V, H, T, N>
    where
        Self: 'a;

    /// The value of the entry `key`.
    fn get_value<'a>(&'a self, key: K) -> Option<&'a V>
    where
        H: 'a,
    {
        self.get(key).map(|entry| Self::to_entry(entry).into_value())
    }
}
/// [`GetMut`] and [`GetManyMut`] on a mutable view, by the key of the spatial structure: the reference to a value is
/// its entry ([`SpatialEntryMut`]): the value can change, not where it is. Only the entries inside the view.
pub trait ISpatialGetValueMut<K, V, H, T, const N: usize>: ISpatialGetValue<K, V, H, T, N> + GetManyMut<K, OutputMut = V>
where
    T: Number,
{
    /// The reference returned by [`GetMut::get_mut`] as an entry: the identity, since it is one (see
    /// [`ISpatialGetValue::to_entry`]).
    fn to_entry_mut<'a>(entry: Self::RefMut<'a>) -> SpatialEntryMut<'a, K, V, H, T, N>
    where
        Self: 'a;

    /// The value of the entry `key`.
    fn get_value_mut<'a>(&'a mut self, key: K) -> Option<&'a mut V>
    where
        H: 'a,
    {
        self.get_mut(key).map(|entry| Self::to_entry_mut(entry).into_value())
    }
}

/// A read only view of a part of a spatial structure: croppable, iterated by [`IntoIterator`] (consumes it) or
/// [`ISpatialIter`], the nearest entries first ([`ISpatialIterNearest`]), or by key ([`ISpatialGetValue`]).
pub trait ISpatialView<K, V, H, T, const N: usize>:
    ISpatialGetView<K, V, H, T, N>
    + Crop<T, N>
    + ISpatialIter<K, V, H, T, N>
    + ISpatialIterNearest<K, V, H, T, N>
    + ISpatialGetValue<K, V, H, T, N>
    + ISpatialGetHitbox<K, H>
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    /// Iterates the entries in parallel (unordered).
    ///
    /// Without the `rayon` feature, iterates them regularly (see [`ISpatialIter::iter_non_determinist`]).
    fn par_iter_non_determinist<'b>(&'b self) -> impl ParIterator<Item = SpatialEntryRef<'b, K, V, H, T, N>>
    where
        V: 'b,
        H: 'b,
        Self::IterNonDeterminist<'b>: Send,
        SpatialEntryRef<'b, K, V, H, T, N>: Send,
    {
        #[cfg(feature = "rayon")]
        {
            rayon::iter::ParallelBridge::par_bridge(self.iter_non_determinist())
        }
        #[cfg(not(feature = "rayon"))]
        {
            self.iter_non_determinist()
        }
    }
}
impl<Itself, K, V, H, T, const N: usize> ISpatialView<K, V, H, T, N> for Itself
where
    Itself: ISpatialGetView<K, V, H, T, N>
        + Crop<T, N>
        + ISpatialIter<K, V, H, T, N>
        + ISpatialIterNearest<K, V, H, T, N>
        + ISpatialGetValue<K, V, H, T, N>
        + ISpatialGetHitbox<K, H>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
}

pub trait ISpatialGetView<K, V, H, T, const N: usize>
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type View<'a>: ISpatialView<K, V, H, T, N>
    where
        Self: 'a,
        V: 'a,
        H: 'a;
    fn view<'a>(&'a self) -> Self::View<'a>;
}

/// A mutable view of a part of a spatial structure: the values can change, not where they are.
///
/// Croppable, iterated by [`IntoIterator`] (consumes it) or [`ISpatialIterMut`], the nearest entries first
/// ([`ISpatialIterNearestMut`]), or by key ([`ISpatialGetValueMut`]). Also a read only view.
pub trait ISpatialViewMut<K, V, H, T, const N: usize>:
    ISpatialGetViewMut<K, V, H, T, N> + ISpatialIterMut<K, V, H, T, N> + ISpatialIterNearestMut<K, V, H, T, N> + ISpatialView<K, V, H, T, N> + ISpatialGetValueMut<K, V, H, T, N>
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    /// Iterates the entries in parallel (unordered): the values can change, not where they are.
    ///
    /// Without the `rayon` feature, iterates them regularly (see [`ISpatialIterMut::iter_mut_non_determinist`]).
    fn par_iter_mut_non_determinist<'b>(&'b mut self) -> impl ParIterator<Item = SpatialEntryMut<'b, K, V, H, T, N>>
    where
        V: 'b,
        H: 'b,
        Self::IterMutNonDeterminist<'b>: Send,
        SpatialEntryMut<'b, K, V, H, T, N>: Send,
    {
        #[cfg(feature = "rayon")]
        {
            rayon::iter::ParallelBridge::par_bridge(self.iter_mut_non_determinist())
        }
        #[cfg(not(feature = "rayon"))]
        {
            self.iter_mut_non_determinist()
        }
    }
}
impl<Itself, K, V, H, T, const N: usize> ISpatialViewMut<K, V, H, T, N> for Itself
where
    Itself: ISpatialGetViewMut<K, V, H, T, N>
        + ISpatialIterMut<K, V, H, T, N>
        + ISpatialIterNearestMut<K, V, H, T, N>
        + ISpatialView<K, V, H, T, N>
        + ISpatialGetValueMut<K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
}

pub trait ISpatialGetViewMut<K, V, H, T, const N: usize>: ISpatialGetView<K, V, H, T, N>
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type ViewMut<'a>: ISpatialViewMut<K, V, H, T, N>
    where
        Self: 'a,
        V: 'a,
        H: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a>;
}

/// A moving view of a part of a spatial structure, whose acceleration index is `S`: the values and their hitbox can
/// change.
///
/// Croppable, the entries are given one at a time ([`ISpatialIterMove`], [`ISpatialIterNearestMove`]) or by key
/// ([`Self::get_entry_move`]). Also a mutable view.
pub trait ISpatialViewMove<S, K, V, H, T, const N: usize>:
    ISpatialGetViewMove<S, K, V, H, T, N> + ISpatialIterMove<S, K, V, H, T, N> + ISpatialIterNearestMove<S, K, V, H, T, N> + ISpatialViewMut<K, V, H, T, N>
where
    S: SpatialMove<K, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    /// The entry `key`, only inside the view (`None` for the other ones). Moved in the index when dropped if its hitbox
    /// changed.
    fn get_entry_move(&mut self, key: K) -> Option<SpatialEntryMove<'_, S, K, V, H, T, N>>;

    /// Changes the hitbox of the entry `key` and moves it in the index. `None` if the view has no such entry.
    fn move_to(&mut self, key: K, hitbox: H) -> Option<SpatialMoveResult> {
        let mut entry = self.get_entry_move(key)?;
        entry.set_hitbox(hitbox);
        Some(entry.apply())
    }
}
/// Gives a view where the entries can move: only for the structures where they can (not the grids).
///
/// Implemented by the structure, and by its moving views (a reborrow).
pub trait ISpatialGetViewMove<S, K, V, H, T, const N: usize>: ISpatialGetViewMut<K, V, H, T, N>
where
    S: SpatialMove<K, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type ViewMove<'a>: ISpatialViewMove<S, K, V, H, T, N>
    where
        Self: 'a,
        S: 'a,
        V: 'a,
        H: 'a;
    fn view_move<'a>(&'a mut self) -> Self::ViewMove<'a>;
}

/// A spatial structure owning its entries: they can move ([`ISpatialGetViewMove`]), and be moved out
/// ([`IntoIterator`], [`ISpatialIntoIterNearest`]).
pub trait ISpatial<K, V, H, T, const N: usize>:
    ISpatialGetViewMove<Self::Acceleration, K, V, H, T, N> + ISpatialIntoIterNearest<K, V, H, T, N> + IntoIterator<Item = SpatialEntry<K, V, H, T, N>>
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    /// What an entry updates when it moves ([`SpatialMove`]): the acceleration index.
    type Acceleration: SpatialMove<K, T, N>;
}

/// The acceleration structure of a spatial structure: it only knows the entries by their key and their bounding box.
///
/// Implemented for every type implementing its parts.
pub trait SpatialIndex<K, T, const N: usize>:
    Default + Clone + Clear + SpatialIndexQuery<K, T, N> + SpatialIndexMove<K, T, N> + SpatialIndexInsert<K, T, N> + SpatialIndexRemove<K, T, N>
where
    T: Number,
    K: SpatialKey,
{
}
impl<Itself, K, T, const N: usize> SpatialIndex<K, T, N> for Itself
where
    Itself: Default + Clone + Clear + SpatialIndexQuery<K, T, N> + SpatialIndexMove<K, T, N> + SpatialIndexInsert<K, T, N> + SpatialIndexRemove<K, T, N>,
    T: Number,
    K: SpatialKey,
{
}

/// The entries of an index whose bounding box can intersect a shape.
///
/// It can give too many keys, and the same one many times: the spatial structure removes the duplicates and checks
/// the intersection.
pub trait SpatialIndexQuery<K, T, const N: usize>
where
    T: Number,
    K: SpatialKey,
{
    /// The keys of the entries whose bounding box can overlap the rectangle (touching it included).
    fn query_intersect_rect_non_determinist<'a>(&'a self, rect: RectOf<T, N>) -> impl Iterator<Item = K> + 'a;
    /// The keys of the entries whose bounding box can contain the point (its border included).
    fn query_intersect_point_non_determinist<'a>(&'a self, point: Vector<T, N>) -> impl Iterator<Item = K> + 'a {
        self.query_intersect_rect_non_determinist(RectOf::new(point, Vector::ZERO))
    }
}

/// Moves an entry in an index: `old` is its bounding box in the index (given when inserting or moving it).
pub trait SpatialIndexMove<K, T, const N: usize>
where
    T: Number,
    K: SpatialKey,
{
    fn move_to<H>(&mut self, key: K, old: H, to: H)
    where
        H: GetRectangle<T, N>;
    /// Panics if the slices have different lengths.
    fn move_many_to<H>(&mut self, keys: &[K], old: &[H], to: &[H])
    where
        H: GetRectangle<T, N>,
    {
        assert_eq!(keys.len(), old.len());
        assert_eq!(keys.len(), to.len());
        for ((key, old), to) in keys.iter().zip(old).zip(to) {
            self.move_to(*key, old.rect(), to.rect());
        }
    }
}

/// What an entry of a moving view ([`SpatialEntryMove`]) updates when its hitbox changed.
///
/// For a structure with an acceleration index, the entry borrows it ([`SpatialMoveInIndex`]). A structure made of other ones has its own
/// ([`SpatialLayersMove`], [`SpatialIntFloatMove`]): the entry then borrows the index of the structure it is in.
pub trait SpatialMove<K, T, const N: usize>
where
    T: Number,
    K: SpatialKey,
{
    /// What an entry keeps to be moved.
    type Mover<'a>: SpatialMover<K, T, N>
    where
        Self: 'a;
}

/// An entry moved in the acceleration index `S`, which it borrows: what a structure with one index uses.
pub struct SpatialMoveInIndex<S>(PhantomData<fn() -> S>);
impl<S, K, T, const N: usize> SpatialMove<K, T, N> for SpatialMoveInIndex<S>
where
    S: SpatialIndexMove<K, T, N>,
    T: Number,
    K: SpatialKey,
{
    type Mover<'a>
        = &'a mut S
    where
        Self: 'a;
}

/// Moves an entry whose hitbox changed ([`SpatialMove::Mover`]).
pub trait SpatialMover<K, T, const N: usize>
where
    T: Number,
    K: SpatialKey,
{
    /// `old` is the bounding box of the entry in the index.
    fn move_entry(&mut self, key: K, old: RectOf<T, N>, new: RectOf<T, N>);
}
impl<'a, S, K, T, const N: usize> SpatialMover<K, T, N> for &'a mut S
where
    S: SpatialIndexMove<K, T, N>,
    T: Number,
    K: SpatialKey,
{
    fn move_entry(&mut self, key: K, old: RectOf<T, N>, new: RectOf<T, N>) {
        self.move_to(key, old, new);
    }
}

pub trait SpatialIndexInsert<K, T, const N: usize>
where
    T: Number,
    K: SpatialKey,
{
    fn insert<H>(&mut self, key: K, bounding_box: H)
    where
        H: GetRectangle<T, N>;
    /// Panics if the slices have different lengths.
    fn insert_many<H>(&mut self, keys: &[K], bounding_boxes: &[H])
    where
        H: GetRectangle<T, N>,
    {
        assert_eq!(keys.len(), bounding_boxes.len());
        for (key, bounding_box) in keys.iter().zip(bounding_boxes) {
            self.insert(*key, bounding_box.rect());
        }
    }
}

pub trait SpatialIndexRemove<K, T, const N: usize>
where
    T: Number,
    K: SpatialKey,
{
    /// `bounding_box` is the one of the entry in the index (given when inserting or moving it).
    fn remove<H>(&mut self, key: K, bounding_box: H)
    where
        H: GetRectangle<T, N>;
    /// Panics if the slices have different lengths.
    fn remove_many<H>(&mut self, keys: &[K], bounding_boxes: &[H])
    where
        H: GetRectangle<T, N>,
    {
        assert_eq!(keys.len(), bounding_boxes.len());
        for (key, bounding_box) in keys.iter().zip(bounding_boxes) {
            self.remove(*key, bounding_box.rect());
        }
    }
}

// Note: speed (bounding box extra value) should be indicated inside the shape/hitbox it self, hitbox should define the average speed ?

/// The rectangle of the whole space, for a view of a structure without bounds (an infinite grid, a spatial) before a crop:
/// as large as the coordinates allow, without overflowing its end.
pub(crate) fn whole_space<T, const N: usize>() -> RectOf<T, N>
where
    T: Number,
{
    RectOf::new(Vector::splat(T::MIN / (T::TWO)), Vector::splat(T::MAX))
}

/// The rectangle to query for a view: `None` for the whole structure (no crop, or a crop to the whole space).
pub(crate) fn query_rect<T, const N: usize>(rect: Option<RectOf<T, N>>) -> Option<RectOf<T, N>>
where
    T: Number,
{
    rect.filter(|rect| *rect != whole_space())
}

/// The hitbox of a grid cell: [`RectOf::SIZED_ONE`], the shape of a cell (its position is its key).
///
/// A generic constant can't be borrowed for `'static`: it is leaked once per type (and per thread).
pub(crate) fn cell_hitbox<Idx, const N: usize>() -> &'static RectOf<Idx, N>
where
    Idx: Number + 'static,
{
    use std::any::{Any, TypeId};
    use std::cell::RefCell;
    thread_local! {
        static CELLS: RefCell<HashMap<TypeId, &'static dyn Any>> = RefCell::new(HashMap::new());
    }
    CELLS.with(|cells| {
        let cell: &'static dyn Any = *cells
            .borrow_mut()
            .entry(TypeId::of::<RectOf<Idx, N>>())
            .or_insert_with(|| Box::leak(Box::new(RectOf::<Idx, N>::SIZED_ONE)));
        cell.downcast_ref().expect("keyed by its type")
    })
}
/// The bounding box of a grid cell: a [`RectOf`] of size one at its position.
pub(crate) fn cell_box<Idx, const N: usize>(pos: Vector<Idx, N>) -> RectOf<Idx, N>
where
    Idx: Number,
{
    RectOf::new(pos, Vector::ONE)
}

/// The entry of a grid cell: its hitbox is [`RectOf::SIZED_ONE`], its bounding box the cell.
pub(crate) fn cell_entry<T, Idx, const N: usize>((pos, value): (Vector<Idx, N>, T)) -> SpatialEntry<Vector<Idx, N>, T, RectOf<Idx, N>, Idx, N>
where
    Idx: Number,
{
    SpatialEntry::new_with_bounding_box(pos, value, RectOf::SIZED_ONE, cell_box(pos))
}
/// The entry of a grid cell: its hitbox is [`RectOf::SIZED_ONE`], its bounding box the cell.
pub(crate) fn cell_entry_ref<'a, T, Idx, const N: usize>((pos, value): (Vector<Idx, N>, &'a T)) -> SpatialEntryRef<'a, Vector<Idx, N>, T, RectOf<Idx, N>, Idx, N>
where
    Idx: Number + 'static,
{
    SpatialEntryOf::new_with_bounding_box(pos, value, cell_hitbox(), cell_box(pos))
}
/// The entry of a grid cell: its hitbox is [`RectOf::SIZED_ONE`], its bounding box the cell.
pub(crate) fn cell_entry_mut<'a, T, Idx, const N: usize>((pos, value): (Vector<Idx, N>, &'a mut T)) -> SpatialEntryMut<'a, Vector<Idx, N>, T, RectOf<Idx, N>, Idx, N>
where
    Idx: Number + 'static,
{
    SpatialEntryOf::new_with_bounding_box(pos, value, cell_hitbox(), cell_box(pos))
}

/// The cells of `view` whose bounding box can overlap `area` (touching it included).
pub(crate) fn cells_touching<Idx, const N: usize>(view: RectOf<Idx, N>, area: RectOf<Idx, N>) -> RectOf<Idx, N>
where
    Idx: Integer,
{
    let (view_min, view_max) = (view.min_corner(), view.max_corner());
    let (area_min, area_max) = (area.min_corner(), area.max_corner());
    // A cell touches the area from its end: one cell before it, and the cell at its end.
    let start: Vector<Idx, N> = Vector::from_array(core::array::from_fn(|axis| {
        let start = if area_min[axis] > Idx::MIN { area_min[axis] - Idx::ONE } else { area_min[axis] };
        Max::max(start, view_min[axis])
    }));
    let end: Vector<Idx, N> = Vector::from_array(core::array::from_fn(|axis| {
        let end = if area_max[axis] < Idx::MAX { area_max[axis] + Idx::ONE } else { area_max[axis] };
        Max::max(Min::min(end, view_max[axis]), start[axis])
    }));
    RectOf::from_min_max(start, end)
}

/// The distance from the cell at `pos` to the target, and its bounding box.
pub(crate) fn cell_distance<Idx, const N: usize, Q>(pos: Vector<Idx, N>, target: &Q) -> (Idx, RectOf<Idx, N>)
where
    Idx: Integer,
    RectOf<Idx, N>: Distance<Q, Output = Idx>,
{
    let cell = cell_box(pos);
    (cell.distance_to(target), cell)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Works with every spatial structure: a view, cropped, then iterated.
    fn keys_in<S, K, V, H>(spatial: &S, rect: RectOf<int, 2>) -> Vec<K>
    where
        S: ISpatialGetView<K, V, H, int, 2>,
        K: SpatialKey,
        H: SpatialHitbox<int, 2>,
    {
        let mut view = spatial.view();
        view.crop(rect);
        view.iter().map(|entry| entry.key()).collect()
    }

    /// The keys nearest to the target first, the ties sorted.
    fn sorted_ties(mut keys: Vec<Vector2<int>>, distance: impl Fn(Vector2<int>) -> int) -> Vec<Vector2<int>> {
        assert!(keys.windows(2).all(|pair| distance(pair[0]) <= distance(pair[1])), "not the nearest first: {keys:?}");
        keys.sort_by_key(|key| (distance(*key), key.y, key.x));
        keys
    }

    #[test]
    fn grid_view() {
        let grid = Grid2::from_fn(vec2i(4, 4), |p| p.x + 10 * p.y);
        assert_eq!(keys_in(&grid, rect2i(1, 1, 2, 1)), [vec2i(1, 1), vec2i(2, 1)]);

        // Cropping a cropped view: relative to it, the keys stay the ones of the grid.
        let mut view = ISpatialGetView::view(&grid);
        view.crop(rect2i(1, 1, 3, 3));
        view.crop(rect2i(1, 1, 8, 8));
        let entries: Vec<_> = (&view).into_iter().map(|entry| (entry.key(), *entry.value(), *entry.hitbox(), entry.bounding_box())).collect();
        // The hitbox is the shape of a cell, the bounding box the cell.
        assert_eq!(entries[0], (vec2i(2, 2), 22, RectOf::SIZED_ONE, rect2i(2, 2, 1, 1)));
        assert_eq!(entries.len(), 4);
        // By key: the keys of the grid, only inside the view.
        let entry = view.get(vec2i(3, 3)).unwrap();
        assert_eq!((entry.key(), *entry, entry.bounding_box()), (vec2i(3, 3), 33, rect2i(3, 3, 1, 1)));
        assert_eq!(view.get_value(vec2i(3, 3)), Some(&33));
        assert_eq!(view[vec2i(3, 3)], 33);
        assert!(view.get(vec2i(1, 1)).is_none());
        assert!(view.try_get(vec2i(1, 1)).is_err());
    }

    #[test]
    fn grid_view_mut() {
        let mut grid = Grid2::from_fn(vec2i(3, 3), |_| 0);
        let mut view = ISpatialGetViewMut::view_mut(&mut grid);
        view.crop(rect2i(1, 0, 2, 2));
        for mut entry in &mut view {
            *entry.value_mut() = entry.key().x + entry.key().y;
        }
        let [a, b] = view.get_many_mut([vec2i(1, 0), vec2i(2, 0)]).unwrap();
        assert_eq!((*a.value(), *b.value()), (1, 2));
        assert!(view.get_many_mut([vec2i(1, 0), vec2i(0, 0)]).is_none());
        assert!(view.get_mut(vec2i(2, 2)).is_none());
        *view.get_value_mut(vec2i(2, 1)).unwrap() += 10;
        view[vec2i(1, 1)] += 10;
        assert_eq!(grid[vec2i(0, 0)], 0);
        assert_eq!((grid[vec2i(2, 1)], grid[vec2i(1, 1)]), (13, 12));
        assert_eq!(grid[vec2i(2, 2)], 0);
    }

    #[test]
    fn grid_nearest() {
        let mut grid = Grid2::from_fn(vec2i(5, 5), |p| p.x + 10 * p.y);
        // The distance to a cell is the one of its bounding box (touching is zero).
        let distance = |target: Vector2<int>| move |pos: Vector2<int>| cell_box(pos).distance_to(&target);
        let view = ISpatialGetView::view(&grid);
        let keys: Vec<_> = view.iter_nearest_id(vec2i(2, 2)).collect();
        assert_eq!(keys.len(), 25);
        let mut expected: Vec<_> = rect2i(0, 0, 5, 5).iter_index().collect();
        expected.sort_by_key(|key| (distance(vec2i(2, 2))(*key), key.y, key.x));
        assert_eq!(sorted_ties(keys.clone(), distance(vec2i(2, 2))), expected);
        // The four cells touching the point first, and the entries in the same order as the keys.
        assert_eq!(sorted_ties(keys[..4].to_vec(), distance(vec2i(2, 2))), [vec2i(1, 1), vec2i(2, 1), vec2i(1, 2), vec2i(2, 2)]);
        assert_eq!(view.iter_nearest(vec2i(2, 2)).map(|entry| entry.key()).collect::<Vec<_>>(), keys);
        assert_eq!(view.nearest(vec2i(2, 2)).map(|entry| *entry.value()), Some(grid[keys[0]]));

        // From a cell: itself skipped, the cells around it (touching it) first.
        let around: Vec<_> = view.iter_nearest_id_key(vec2i(0, 0)).unwrap().take(3).collect();
        assert_eq!(sorted_ties(around, |pos| cell_box(pos).distance_to(&cell_box(vec2i(0, 0)))), [vec2i(1, 0), vec2i(0, 1), vec2i(1, 1)]);
        assert!(view.iter_nearest_id_key(vec2i(5, 0)).is_none());

        // In a cropped view: only its cells, with the keys of the grid.
        let mut view = ISpatialGetView::view(&grid);
        view.crop(rect2i(3, 3, 2, 2));
        let keys: Vec<_> = view.iter_nearest_id(vec2i(0, 0)).collect();
        assert_eq!(sorted_ties(keys, distance(vec2i(0, 0))), [vec2i(3, 3), vec2i(4, 3), vec2i(3, 4), vec2i(4, 4)]);

        // By mut: every cell once, the nearest first.
        let mut view = ISpatialGetViewMut::view_mut(&mut grid);
        view.crop(rect2i(0, 0, 3, 1));
        let mut keys = Vec::new();
        for (rank, mut entry) in view.iter_nearest_mut(vec2i(3, 0)).enumerate() {
            *entry.value_mut() = 100 + rank as int;
            keys.push(entry.key());
        }
        assert_eq!(keys, [vec2i(2, 0), vec2i(1, 0), vec2i(0, 0)]);
        assert_eq!((grid[vec2i(2, 0)], grid[vec2i(0, 0)], grid[vec2i(0, 1)]), (100, 102, 10));
    }

    #[test]
    fn infinite_grid_view() {
        let mut world = InfiniteGrid2::<char>::new();
        world.insert(vec2i(0, 0), 'a');
        world.insert(vec2i(-100, 5), 'b');
        world.insert(vec2i(3, 3), 'c');

        let mut all = keys_in(&world, rect2i(-1000, -1000, 2000, 2000));
        all.sort();
        assert_eq!(all, [vec2i(-100, 5), vec2i(0, 0), vec2i(3, 3)]);
        assert_eq!(keys_in(&world, rect2i(-1, -1, 2, 2)), [vec2i(0, 0)]);

        // The whole grid before a crop: its rectangle is the whole space.
        let view = ISpatialGetView::view(&world);
        assert_eq!(view.rect(), whole_space());
        assert!(view.rect().is_rect_inside(world.bounding_box().unwrap()));
        assert_eq!((&view).into_iter().count(), 3);

        let mut view = ISpatialGetViewMut::view_mut(&mut world);
        view.crop(rect2i(0, 0, 10, 10));
        (&mut view).into_iter().for_each(|mut entry| *entry.value_mut() = entry.value().to_ascii_uppercase());
        assert!(view.get_mut(vec2i(-100, 5)).is_none());
        assert_eq!(view.get(vec2i(3, 3)).map(|entry| entry.key()), Some(vec2i(3, 3)));
        assert_eq!(world.get(vec2i(3, 3)), Some(&'C'));
        assert_eq!(world.get(vec2i(-100, 5)), Some(&'b'));
    }

    #[test]
    fn infinite_grid_nearest() {
        let mut world = InfiniteGrid2::<char>::new();
        for (pos, value) in [(vec2i(0, 0), 'a'), (vec2i(-100, 5), 'b'), (vec2i(3, 3), 'c'), (vec2i(10, 0), 'd')] {
            world.insert(pos, value);
        }
        let view = ISpatialGetView::view(&world);
        assert_eq!(view.iter_nearest_id(vec2i(4, 4)).collect::<Vec<_>>(), [vec2i(3, 3), vec2i(0, 0), vec2i(10, 0), vec2i(-100, 5)]);
        assert_eq!(view.iter_nearest(vec2i(4, 4)).map(|entry| *entry.value()).collect::<String>(), "cadb");
        assert_eq!(view.iter_nearest_id_key(vec2i(0, 0)).unwrap().collect::<Vec<_>>(), [vec2i(3, 3), vec2i(10, 0), vec2i(-100, 5)]);
        assert!(view.iter_nearest_id_key(vec2i(1, 1)).is_none());

        // Cropped: only its values.
        let mut view = ISpatialGetView::view(&world);
        view.crop(rect2i(-1, -1, 5, 5));
        assert_eq!(view.iter_nearest_id(vec2i(100, 100)).collect::<Vec<_>>(), [vec2i(3, 3), vec2i(0, 0)]);

        // By mut.
        let mut view = ISpatialGetViewMut::view_mut(&mut world);
        view.crop(rect2i(-1, -1, 20, 5));
        let mut found = String::new();
        for mut entry in view.iter_nearest_mut(vec2i(11, 0)) {
            found.push(*entry.value());
            *entry.value_mut() = entry.value().to_ascii_uppercase();
        }
        // `a` and `c` are at the same distance: the smallest key first.
        assert_eq!(found, "dac");
        assert_eq!(world.get(vec2i(10, 0)), Some(&'D'));
        assert_eq!(world.get(vec2i(-100, 5)), Some(&'b'));
    }

    #[test]
    fn spatial_view() {
        let mut world = Spatial2i::<&str>::new();
        let a = world.insert(rect2i(0, 0, 2, 2), "a");
        let b = world.insert(rect2i(10, 0, 2, 2), "b");

        assert_eq!(keys_in(&world, rect2i(-5, -5, 6, 6)), [a]);
        // Touching counts for entities.
        assert_eq!(keys_in(&world, rect2i(2, 2, 8, 8)), [a, b]);

        let mut view = ISpatialGetViewMut::view_mut(&mut world);
        view.crop(rect2i(9, 0, 1, 1));
        for mut entry in &mut view {
            *entry.value_mut() = "B";
        }
        assert_eq!(world[b], "B");
        assert_eq!(world[a], "a");

        let owned: Vec<_> = world.into_iter().map(|entry| (entry.key, entry.value, entry.hitbox)).collect();
        assert_eq!(owned, [(a, "a", rect2i(0, 0, 2, 2)), (b, "B", rect2i(10, 0, 2, 2))]);
    }

    /// The moved entities are found at their new place.
    fn spatial_view_move<A: SpatialAcceleration>() {
        let mut world = SpatialOf::<&str, int, 2, A>::new();
        let a = world.insert(rect2i(0, 0, 2, 2), "a");
        let fast = world.insert(rect2i(1, 1, 1, 1), "fast");
        let b = world.insert(rect2i(50, 50, 2, 2), "b");

        let mut view = ISpatialGetViewMove::view_move(&mut world);
        view.crop(rect2i(0, 0, 4, 4));
        let mut count = 0;
        view.for_each_move(|mut entry| {
            count += 1;
            // Far from the old place: moved in the index.
            entry.hitbox_mut().move_by(vec2i(100, 0));
            // The bounding box follows the hitbox.
            assert_eq!(entry.bounding_box(), *entry.hitbox());
            *entry.value_mut() = "moved";
        });
        assert_eq!(count, 2);

        assert_eq!(world.rect(a), Some(rect2i(100, 0, 2, 2)));
        assert_eq!(world.rect(fast), Some(rect2i(101, 1, 1, 1)));
        assert_eq!(keys_in(&world, rect2i(0, 0, 4, 4)), []);
        assert_eq!(keys_in(&world, rect2i(99, 0, 4, 4)), [a, fast]);
        assert_eq!(world[a], "moved");

        // A small move: moved in the index, found at its new place.
        let mut view = ISpatialGetViewMove::view_move(&mut world);
        view.crop(rect2i(101, 1, 0, 0));
        view.for_each_move(|mut entry| {
            if entry.key() == fast {
                assert!(entry.move_by(vec2i(1, 0)));
                assert_eq!(entry.apply(), SpatialMoveResult { reinserted: true });
            }
        });
        assert_eq!(keys_in(&world, rect2i(102, 1, 0, 0)), [a, fast]);

        // Through the view, by key.
        let mut view = ISpatialGetViewMove::view_move(&mut world);
        assert_eq!(view.move_to(b, rect2i(-50, -50, 1, 1)), Some(SpatialMoveResult { reinserted: true }));
        assert_eq!(keys_in(&world, rect2i(-50, -50, 0, 0)), [b]);
        assert_eq!(keys_in(&world, rect2i(50, 50, 2, 2)), []);
    }
    #[test]
    fn spatial_view_move_hash_grid() {
        spatial_view_move::<SpatialHashGrid>();
    }
    #[test]
    fn spatial_view_move_linear() {
        spatial_view_move::<SpatialLinear>();
    }
    #[test]
    fn spatial_view_move_tree_r() {
        spatial_view_move::<SpatialTreeR>();
    }
    #[test]
    fn spatial_view_move_tree_kd() {
        spatial_view_move::<SpatialTreeKD<2>>();
    }

    #[test]
    fn spatial_view_move_without_margin() {
        let mut world = Spatial2i::<u8>::new();
        let ids: Vec<_> = (0..20).map(|i| world.insert(rect2i(i * 3, 0, 1, 1), i as u8)).collect();
        // Every entity moves, one at a time.
        ISpatialGetViewMove::view_move(&mut world).for_each_move(|mut entry| {
            entry.move_by(vec2i(0, 1000));
        });
        assert_eq!(keys_in(&world, rect2i(-10, -10, 100, 100)), []);
        assert_eq!(keys_in(&world, rect2i(-10, 990, 100, 100)), ids);
    }
}
