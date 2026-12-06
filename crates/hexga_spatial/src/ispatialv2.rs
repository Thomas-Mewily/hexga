use std::{ops::{Deref, DerefMut}};

use hexga_core::prelude::{___, Clear, CollectionIndex, CollectionIndexMut, Get, GetManyMut, GetMut};
use hexga_core::iter::IntoIterator;
pub use hexga_math::prelude::*;
use hexga_math::distance::{DistanceEuclideOrManhattan, ShapeWithDistance};
use hexga_utils::dirty::{IsDirty, SetDirty};

mod nearest;
pub use nearest::*;

pub mod prelude {
    pub use super::traits::*;
    //pub use super::{SpatialEntry, SpatialEntryMove, SpatialEntryMut, SpatialEntryRef};
}

pub mod traits {
    pub use super::{ISpatialGetHitbox, ISpatialIntoIterNearest, ISpatialIterNearest, ISpatialIterNearestMove, ISpatialIterNearestMut, SpatialNearestTarget};
}

pub trait ISpatialIterMove<'a, S, K, V, H, T, const N: usize>
    where
    S: SpatialIndexMove<K, T, N> + 'a,
    T: Number,  K: SpatialKey, H: SpatialHitbox<T,N>,
    V: 'a,
    H: 'a,
{
    type IterMove : Iterator<Item=SpatialEntryMove<'a, S, K, V, H, T, N>>;
    fn iter_move(&mut self) -> Self::IterMove;
    // par_iter_move(&mut self)
}

/// The shape of an entry: where it is.
///
/// A grid cell is a [`Rectangle`] of size one, a spatial entity a [`Rectangle`].
pub trait SpatialHitbox<T, const N: usize>: GetRectangle<T, N> + Distance<Output = T>
where
    T: Number,
{
    /// A margin kept around the hitbox, to move it less often in the acceleration structure (zero by default).
    fn extra_margin(&self) -> T {
        T::ZERO
    }
    fn bounding_box(&self) -> Rectangle<T, N> {
        self.rect()
    }

    fn bounding_box_with_margin(&self) -> Rectangle<T, N> {
        self.bounding_box().expand(self.extra_margin())
    }
}
impl<T, const N: usize> SpatialHitbox<T, N> for Rectangle<T, N> where T: Number, DistanceEuclideOrManhattan: DistancePolicy<T> {}
impl<T, const N: usize> SpatialHitbox<T, N> for MinMax<T, N> where T: Number, DistanceEuclideOrManhattan: DistancePolicy<T> {}
impl<S, P, T, const N: usize> SpatialHitbox<T, N> for ShapeWithDistance<S, P> where T: Number, Self: GetRectangle<T, N> + Distance<Output = T> {}

/// The key of an entry of a spatial structure: the position of a cell in a grid, the id of an entity in a spatial...
pub trait SpatialKey: Copy + PartialEq {}
impl<K> SpatialKey for K where K: Copy + PartialEq {}


/// An entry moved out of a spatial structure ([`ISpatial`]): its key, its value, its hitbox and its bounding box.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpatialEntry<K, V, H, T, const N: usize> {
    pub key: K,
    pub value: V,
    pub hitbox: H,
    /// The rectangle containing the hitbox: where the spatial structure finds the entry.
    pub bounding_box: Rectangle<T, N>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpatialEntryOf<'a, K, V, H, T, const N: usize> 
    where T: Number
{
    pub(crate) key: K,
    pub(crate) value: V,
    pub(crate) hitbox: &'a H,
    /// The rectangle containing the hitbox: where the spatial structure finds the entry.
    pub(crate) bounding_box: Rectangle<T, N>,
}
impl<'a, K, V, H, T, const N: usize> Deref for SpatialEntryOf<'a, K, V, H, T, N>
    where T: Number, V: Deref
{
    type Target = V::Target;

    fn deref(&self) -> &Self::Target {
        self.value.deref()
    }
}
impl<'a, K, V, H, T, const N: usize> DerefMut for SpatialEntryOf<'a, K, V, H, T, N>
    where T: Number, V: DerefMut
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.value.deref_mut()
    }
}

impl<'a, K, V, H, T, const N: usize> SpatialEntryOf<'a, K, V, H, T, N>
    where T: Number
{
    /// The bounding box is the one of the hitbox.
    pub fn new(key: K, value: V, hitbox: &'a H) -> Self
    where
        H: SpatialHitbox<T, N>,
    {
        Self::new_with_bounding_box(key, value, hitbox, hitbox.bounding_box())
    }
    pub const fn new_with_bounding_box(key: K, value: V, hitbox: &'a H, bounding_box: Rectangle<T, N>) -> Self {
        Self { key, value, hitbox, bounding_box }
    }
}

impl<'a, K, V, H, T, const N: usize> SpatialEntryOf<'a, K, V, H, T, N>
    where T: Number, K: SpatialKey
{
    pub const fn key(&self) -> K { self.key }
    //pub fn value(&self) -> &<Self as Deref>::Target where Self: Deref { self.deref() }
    //pub fn value_mut(&mut self) -> &mut <Self as Deref>::Target where Self: DerefMut { self.deref_mut() }
    pub const fn hitbox(&self) -> &'a H { self.hitbox }
    pub fn bounding_box(&self) -> Rectangle<T, N> { self.bounding_box }

    /// Owns a clone of the value.
    pub fn cloned(self) -> SpatialEntry<K, V, H, T, N>
    where
        V: Clone,
        H: Clone,
    {
        SpatialEntry::new_with_bounding_box(self.key, self.value.clone(), self.hitbox.clone(), self.bounding_box)
    }
}



pub struct SpatialEntryMove<'a, S, K, V, H, T, const N: usize>
where
    S: SpatialIndexMove<K, T, N> + 'a,
    T: Number,  K: SpatialKey, H: SpatialHitbox<T,N>
{
    pub(crate) key: K,
    pub(crate) value: &'a mut V, // + Deref / DerefMut
    pub(crate) hitbox: &'a mut H,
    /// The bounding box of the hitbox when the entry was created: computed again from the hitbox once it changed.
    pub(crate) bounding_box: Rectangle<T, N>,
    /// Only used to update the acceleration structure, see [`ISpatialMoveHook`].
    /// Also makes the entry `!Send` and `!Sync`: two entries can't be dropped at the same time.
    pub(crate) spatial: &'a mut S,
    pub(crate) dirty_hitbox: bool,
}

impl<'a, S, K, V, H, T, const N: usize> IsDirty for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: SpatialIndexMove<K, T, N> + 'a,
    T: Number,  K: SpatialKey, H: SpatialHitbox<T,N>
{
    fn is_dirty(&self) -> bool {
        self.dirty_hitbox
    }
}
impl<'a, S, K, V, H, T, const N: usize> SetDirty for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: SpatialIndexMove<K, T, N> + 'a,
    T: Number,  K: SpatialKey, H: SpatialHitbox<T,N>
{
    fn set_dirty(&mut self, used: bool) -> &mut Self 
    {
        if self.is_dirty() && !used
        {
            self.spatial.move_to(self.key, self.bounding_box, self.hitbox.bounding_box_with_margin());
            //self.spatial.set_bounding_box_from_old(self.key, self.bounding_box, self.hitbox.bounding_box_with_margin()); 
            self.dirty_hitbox = used;
        }
        self
    }
}
impl<'a, S, K, V, H, T, const N: usize> SpatialEntryMove<'a, S, K, V, H, T, N>
    where 
    S: SpatialIndexMove<K, T, N> + 'a,
    T: Number, K: SpatialKey, H: SpatialHitbox<T,N>
{
    pub const fn key(&self) -> K { self.key }
    //pub fn value(&self) -> &<Self as Deref>::Target where Self: Deref { self.deref() }
    //pub fn value_mut(&mut self) -> &mut <Self as Deref>::Target where Self: DerefMut { self.deref_mut() }
    pub const fn hitbox(&self) -> &H { self.hitbox }
    pub const fn hitbox_mut(&mut self) -> &mut H { self.value_and_hitbox_mut().1 }

    pub const fn value_and_hitbox_mut(&mut self) -> (&mut V, &mut H)
    { self.dirty_hitbox = true; (self.value, self.hitbox) }

    pub fn bounding_box(&self) -> Rectangle<T, N> { self.bounding_box }

    /// Owns a clone of the value.
    pub fn cloned(self) -> SpatialEntry<K, V, H, T, N>
    where
        V: Clone,
        H: Clone,
    {
        SpatialEntry::new_with_bounding_box(self.key, self.value.clone(), self.hitbox.clone(), self.bounding_box)
    }
}
impl<'a, S, K, V, H, T, const N: usize> Drop for SpatialEntryMove<'a, S, K, V, H, T, N>
    where 
    S: SpatialIndexMove<K, T, N> + 'a,
    T: Number, K: SpatialKey, H: SpatialHitbox<T,N>
{
    fn drop(&mut self) {
        self.set_dirty(false);
    }
}

/// An entry of a read only view ([`ISpatialView`]).
///
/// The hitbox is a copy: a grid cell doesn't store one.
pub type SpatialEntryRef<'a, K, V, H, T, const N: usize> = SpatialEntryOf<'a, K, &'a V, H, T, N>;

/// An entry of a mutable view ([`ISpatialViewMut`]): the value can change, not where it is.
///
/// The hitbox is a copy: changing it doesn't move the entry, use a [`SpatialEntryMove`] for this.
pub type SpatialEntryMut<'a, K, V, H, T, const N: usize> = SpatialEntryOf<'a, K, &'a mut V, H, T, N>;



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
    pub const fn new_with_bounding_box(key: K, value: V, hitbox: H, bounding_box: Rectangle<T, N>) -> Self {
        Self { key, value, hitbox, bounding_box }
    }
}


/// A read only view of a part of a spatial structure: croppable, and iterated by [`IntoIterator`].
///
/// Implemented for every type that is [`IntoIterator`] over [`SpatialEntryRef`], [`ISpatialGetView`] and [`Crop`].
pub trait ISpatialIter<K, V, H, T, const N: usize>
where
    T: Number,
{
    type Iter<'b>: Iterator<Item = SpatialEntryRef<'b, K, V, H, T, N>>
    where
        Self: 'b,
        V: 'b,
        H: 'b;
    fn iter<'b>(&'b self) -> Self::Iter<'b> where V: 'b, H: 'b;
}
impl<Itself, K, V, H, T, const N: usize> ISpatialIter<K, V, H, T, N> for Itself
where
    for<'b> &'b Itself: IntoIterator<Item = SpatialEntryRef<'b, K, V, H, T, N>>,
    T: Number,
{
    type Iter<'b>
        = <&'b Itself as IntoIterator>::IntoIter
    where
        Self: 'b,
        V: 'b,
        H: 'b;
    fn iter<'b>(&'b self) -> Self::Iter<'b> where V: 'b, H: 'b {
        self.into_iter()
    }
}

pub trait ISpatialIterMut<K, V, H, T, const N: usize>
where
    T: Number,
{
    type IterMut<'b>: Iterator<Item = SpatialEntryMut<'b, K, V, H, T, N>>
    where
        Self: 'b,
        V: 'b,
        H: 'b;
    fn iter_mut<'b>(&'b mut self) -> Self::IterMut<'b> where V: 'b, H: 'b;
}
impl<Itself, K, V, H, T, const N: usize> ISpatialIterMut<K, V, H, T, N> for Itself
where
    for<'b> &'b mut Itself: IntoIterator<Item = SpatialEntryMut<'b, K, V, H, T, N>>,
    T: Number,
{
    type IterMut<'b>
        = <&'b mut Itself as IntoIterator>::IntoIter
    where
        Self: 'b,
        V: 'b,
        H: 'b;
    fn iter_mut<'b>(&'b mut self) -> Self::IterMut<'b> where V: 'b, H: 'b {
        self.into_iter()
    }
}


pub trait ISpatialView<'a, K, V, H, T, const N: usize>:
    ISpatialGetView<K, V, H, T, N> + Crop<T, N> + ISpatialIter<K, V, H, T, N> + ISpatialIterNearest<K, V, H, T, N> +
    Get<K,Output = SpatialEntryRef<'a, K, V, H, T, N>>
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
    V: 'a,
    H: 'a,
{
    /// Iterates the entries in parallel (unordered).
    ///
    /// Without the `rayon` feature, iterates them regularly (see [`ISpatialIter::iter`]).
    #[cfg(feature = "rayon")]
    fn par_iter<'b>(&'b self) -> impl rayon::iter::ParallelIterator<Item = SpatialEntryRef<'b, K, V, H, T, N>>
    where
        V: 'b,
        H: 'b,
        Self::Iter<'b>: Send,
        SpatialEntryRef<'b, K, V, H, T, N>: Send,
    {
        rayon::iter::ParallelBridge::par_bridge(self.iter())
    }
    /// Iterates the entries in parallel (unordered).
    ///
    /// Without the `rayon` feature, iterates them regularly (see [`ISpatialIter::iter`]).
    #[cfg(not(feature = "rayon"))]
    fn par_iter<'b>(&'b self) -> impl Iterator<Item = SpatialEntryRef<'b, K, V, H, T, N>>
    where
        V: 'b,
        H: 'b,
    {
        self.iter()
    }
}


pub trait ISpatialGetView<K, V, H, T, const N: usize>
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type View<'a>: ISpatialView<'a, K, V, H, T, N>
    where
        Self: 'a,
        V: 'a,
        H: 'a;
    fn view<'a>(&'a self) -> Self::View<'a>;
}

/// A mutable view of a part of a spatial structure: croppable, and iterated by [`IntoIterator`].
/// The values can change, not where they are.
///
/// Implemented for every type that is [`IntoIterator`] over [`SpatialEntryMut`], [`ISpatialGetViewMut`] (to read it
/// or reborrow it without consuming it) and [`Crop`].
pub trait ISpatialViewMut<'a, K, V, H, T, const N: usize>: 
    ISpatialGetViewMut<K, V, H, T, N> + Crop<T, N> + ISpatialIterMut<K, V, H, T, N> + ISpatialIterNearestMut<K, V, H, T, N> + ISpatialView<'a,K,V,H,T,N> +
    Get<K,Output = SpatialEntryRef<'a, K, V, H, T, N>> +
    GetMut<K, OutputMut = SpatialEntryMut<'a, K, V, H, T, N>> + GetManyMut<K>
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
    V: 'a,
    H: 'a
{
    /// Iterates the entries in parallel (unordered): the values can change, not where they are.
    ///
    /// Without the `rayon` feature, iterates them regularly (see [`ISpatialIterMut::iter_mut`]).
    #[cfg(feature = "rayon")]
    fn par_iter_mut<'b>(&'b mut self) -> impl rayon::iter::ParallelIterator<Item = SpatialEntryMut<'b, K, V, H, T, N>>
    where
        V: 'b,
        H: 'b,
        Self::IterMut<'b>: Send,
        SpatialEntryMut<'b, K, V, H, T, N>: Send,
    {
        rayon::iter::ParallelBridge::par_bridge(self.iter_mut())
    }
    /// Iterates the entries in parallel (unordered): the values can change, not where they are.
    ///
    /// Without the `rayon` feature, iterates them regularly (see [`ISpatialIterMut::iter_mut`]).
    #[cfg(not(feature = "rayon"))]
    fn par_iter_mut<'b>(&'b mut self) -> impl Iterator<Item = SpatialEntryMut<'b, K, V, H, T, N>>
    where
        V: 'b,
        H: 'b,
    {
        self.iter_mut()
    }
}

pub trait ISpatialGetViewMut<K, V, H, T, const N: usize>: ISpatialGetView<K, V, H, T, N>
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type ViewMut<'a>: ISpatialViewMut<'a, K, V, H, T, N>
    where
        Self: 'a,
        V: 'a,
        H: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a>;
}

/*
pub trait SpatialGetBoundingBox<K, T, const N: usize>
{
    fn get_bounding_box(&self, id: K) -> Option<Rectangle<T,N>>;
}
pub trait SpatialSetBoundingBox<K, T, const N: usize> : SpatialGetBoundingBox<K, T, N>
    where 
    K: SpatialKey, T: Number
{    
    fn set_bounding_box(&mut self, id: K, new_bounding_box: Rectangle<T,N>) -> bool 
    { 
        let Some(old_bounding_box) = self.get_bounding_box(id) else { return false; };

        self.set_bounding_box_from_old(id, old_bounding_box, new_bounding_box)
    }

    fn set_bounding_box_from_old(&mut self, id: K, old_bounding_box: Rectangle<T,N>, new_bounding_box: Rectangle<T,N>) -> bool;


    fn set_many_bounding_box_with<H>(&mut self, id: &[K], bounding_box: &[H]) where H: SpatialHitbox<T,N>
    {
        assert_eq!(id.len(), bounding_box.len());
        for (id, new_bounding_box) in id.iter().zip(bounding_box)
        {
            self.set_bounding_box(*id, new_bounding_box.bounding_box_with_margin());
        }
    }
}
*/

/*
pub trait SpatialIndexMapping<K, T,const N: usize> : SpatialIndex<K, T,N> + SpatialGetBoundingBox<K, T, N> 
    where
    K: SpatialKey,
    T: Number,
{}
impl<Itself,K,T,const N: usize> SpatialIndexMapping<K,T,N> for Itself 
    where Itself:SpatialIndex<K, T,N> + SpatialGetBoundingBox<K, T, N>,
    K: SpatialKey,
    T: Number {}
*/

// TODO remove some bound ?
pub trait ISpatialViewMove<'a, S, K, V, H, T, const N: usize>: 
    ISpatialGetViewMove<S, K, V, H, T, N> + Crop<T, N> + ISpatialIterMove<'a,S,K, V, H, T, N> + ISpatialIterNearestMove<S, K, V, H, T, N> + ISpatialViewMut<'a,K,V,H,T,N> + ISpatialViewMut<'a,K,V,H,T,N>
where
    //S: SpatialIndex<K, T,N> + SpatialGetBoundingBox<K, T, N>,
    S: SpatialIndexMove<K, T, N> + 'a,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
    V: 'a,
    H: 'a
{
    // Todo use rayon and a cgf. Is ot set just iter reguarely (not in par)
    //fn par_iter_mut();
    /*
    // Panic if the slice len differ
    fn insert_many(&mut self, (K, V));
    // Panic if the slice len differ
    fn remove_many(&mut self, id: &[K], rect: &[Rectangle<T,N>]);
    // Panic if the slice len differ
    fn move_many_to(&mut self, id: &[K], rect: &[Rectangle<T,N>], to: &[Rectangle<T,N>])
    {
        assert_eq!(id.len(), rect.len());
        assert_eq!(id.len(), to.len());

        self.remove_many(id, rect);
        self.remove_many(id, to);
    }
    */

    /*
    fn insert_many(&mut self, values: impl IntoIterator<Item = (V, H)>) -> K;
    fn remove_many(&mut self, id: K) -> Option<(V, H)>; // Todo: replace it by the trait Remove

     */

    // Todo make a Policy that the caller can use for inserting, removing, moving new element to the word.

    //fn insert(&mut self, value: V, hitbox: H) -> K; // ViewMove is only for moving/editing, no insert/delete
    //fn remove(&mut self, id: K) -> Option<(V, H)>;

    /*
    fn move_many_to(&mut self, id: &[K], hitbox: &mut Vec<H>) 
    {
        self.spatial_fn_mut(|s| {
            s.move_many_to(id, )
        });
    }*/

    // par_iter_move(&mut self, max_move_distance: T)


    // Todo: if an hitbox is really big, than scalled down massievly, it should be reinserted.
    fn move_to(&mut self, id: K, hitbox: H) -> Option<SpatialMoveResult>
    {
        let old_bounding_box = self.get(id)?.bounding_box();
        let new_bounding_box = hitbox.bounding_box_with_margin();

        if new_bounding_box.is_inside(old_bounding_box)
        {
            return Some(SpatialMoveResult { reinserted: false });
        }

        self.spatial_fn_mut(|s| {
            s.move_to(id, old_bounding_box, new_bounding_box);
            //s.set_bounding_box_from_old(id, old_bounding_box, new_bounding_box);
        });

        Some(SpatialMoveResult { reinserted: true })
    }

    #[doc(hidden)]
    fn spatial_fn<F,R>(&self, f: F) -> R where F: FnOnce(&S) -> R;
    #[doc(hidden)]
    fn spatial_fn_mut<F,R>(&mut self, f: F) -> R where F: FnOnce(&mut S) -> R;
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct SpatialMoveResult
{
    pub reinserted: bool,
}

pub trait ISpatialGetViewMove<S, K, V, H, T, const N: usize>: ISpatialGetViewMut<K, V, H, T, N>
where
    S: SpatialIndexMove<K, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type ViewMove<'a>: ISpatialViewMove<'a, S, K, V, H, T, N>
    where
        Self: 'a,
        S: 'a,
        V: 'a,
        H: 'a;
    fn view_move<'a>(&'a mut self) -> Self::ViewMove<'a>;
}

/*
pub trait ISpatialMove<K, V, H, T, const N: usize>
{
    
}
*/

pub trait ISpatial<K, V, H, T, const N: usize> : 
    ISpatialGetViewMove<Self::Acceleration, K, V, H, T, N>
    + ISpatialIntoIterNearest<K, V, H, T, N>
    + for<'a> ISpatialView<'a,K,V,H,T,N>
    + for<'a> ISpatialViewMut<'a,K,V,H,T,N>
    + for<'a> ISpatialViewMove<'a,Self::Acceleration,K,V,H,T,N>
    where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type Acceleration : SpatialIndex<K, T, N>; // + SpatialSetBoundingBox<K,T,N>;

    //fn acceleration(&self) -> &Self::Acceleration;
    //fn acceleration_mut(&self) -> &mut Self::Acceleration;
}

pub trait SpatialIndex<K, T, const N: usize>: Default + Clone + Clear + 
    SpatialIndexQuery<K, T, N> + 
    SpatialIndexMove<K, T, N> +
    SpatialIndexInsert<K, T, N> +
    SpatialIndexRemove<K, T, N> +
    where T: Number, K: SpatialKey
{}

pub trait SpatialIndexQuery<K, T, const N: usize>
    where T: Number, K: SpatialKey
{
    // + Todo make a trait. fn query_intersect<'a,I>(&'a self: intersect: I) -> impl Iterator<Item = K> + 'a;
    fn query_intersect_rect<'a>(&'a self, rect: Rectangle<T, N>) -> impl Iterator<Item = K> + 'a;
    fn query_intersect_point<'a>(&'a self, point: Vector<T,N>) -> impl Iterator<Item = K> + 'a;
}

pub trait SpatialIndexMove<K, T, const N: usize>
    where T: Number, K: SpatialKey
{
    // Panic if the slice len differ
    fn move_many_to<H>(&mut self, id: &[K], rect: &[H], to: &[H]) where H: GetRectangle<T,N>;
    fn move_to<H>(&mut self, id: K, old: H, to: H) where H: GetRectangle<T,N>
    {
        self.move_many_to(&[id], &[old], &[to]);
    }
}

pub trait SpatialIndexInsert<K, T, const N: usize>
    where T: Number, K: SpatialKey
{
    // Panic if the slice len differ
    fn insert_many<H>(&mut self, id: &[K], rect: &[H]) where H: SpatialHitbox<T,N>;
    fn insert<H>(&mut self, id: K, rect: H) where H: SpatialHitbox<T,N> { self.insert_many(&[id], &[rect]); }
}

pub trait SpatialIndexRemove<K, T, const N: usize>
    where T: Number, K: SpatialKey
{
    // Panic if the slice len differ
    fn remove_many<H>(&mut self, id: &[K], rect: &[H]) where H: SpatialHitbox<T,N>;
    fn remove<H>(&mut self, id: K, rect: H) where H: SpatialHitbox<T,N>{ self.remove_many(&[id], &[rect]); }
}

