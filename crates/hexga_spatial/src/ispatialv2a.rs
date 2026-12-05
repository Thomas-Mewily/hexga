use std::{ops::{Deref, DerefMut}};

use hexga_core::prelude::{___, Clear};
use hexga_core::iter::IntoIterator;
pub use hexga_math::prelude::*;
use hexga_utils::dirty::{IsDirty, SetDirty};

pub mod prelude {
    pub use super::traits::*;
    //pub use super::{SpatialEntry, SpatialEntryMove, SpatialEntryMut, SpatialEntryRef};
}

pub mod traits {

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
pub trait SpatialHitbox<T, const N: usize>: GetRectangle<T, N>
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
impl<T, const N: usize> SpatialHitbox<T, N> for Rectangle<T, N> where T: Number {}
impl<T, const N: usize> SpatialHitbox<T, N> for MinMax<T, N> where T: Number {}

/// The key of an entry of a spatial structure: the position of a cell in a grid, the id of an entity in a spatial...
pub trait SpatialKey: Copy {}
impl<K> SpatialKey for K where K: Copy {}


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
    pub const fn hitbox_mut(&mut self) -> &mut H { self.dirty_hitbox = true; self.hitbox }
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
pub type SpatialEntryRef<'a, K, V, H, T, const N: usize> = SpatialEntryOf<'a, K, &'a V, &'a H, T, N>;

/// An entry of a mutable view ([`ISpatialViewMut`]): the value can change, not where it is.
///
/// The hitbox is a copy: changing it doesn't move the entry, use a [`SpatialEntryMove`] for this.
pub type SpatialEntryMut<'a, K, V, H, T, const N: usize> = SpatialEntryOf<'a, K, &'a mut V, &'a H, T, N>;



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


pub trait ISpatialView<'a, K, V, H, T, const N: usize>: ISpatialGetView<K, V, H, T, N> + Crop<T, N> + ISpatialIter<K, V, H, T, N>
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
    V: 'a,
    H: 'a,
{
    // Todo use rayon and a cgf. Is ot set just iter reguarely (not in par)
    //fn par_iter();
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
pub trait ISpatialViewMut<'a, K, V, H, T, const N: usize>: ISpatialGetViewMut<K, V, H, T, N> + Crop<T, N> + ISpatialIterMut<K, V, H, T, N>
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
    V: 'a,
    H: 'a
{
    // Todo use rayon and a cgf. Is ot set just iter reguarely (not in par)
    //fn par_iter_mut();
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
pub trait ISpatialViewMove<'a, S, K, V, H, T, const N: usize>: ISpatialGetViewMove<S, K, V, H, T, N> + Crop<T, N> + ISpatialIterMove<'a,S,K, V, H, T, N>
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

    fn move_to(&mut self, id: K, hitbox: H) -> Option<SpatialMoveResult>
    {
        self.spatial_fn_mut(|s|
        {
            s.move_to(id, old, to);
        });
        
        let old_bounding_box = self.spatial_fn(|s|
        {
            s.get_bounding_box(id)
        })?;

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


pub trait ISpatialMove<K, V, H, T, const N: usize>
{
    
}


pub trait ISpatial<K, V, H, T, const N: usize> : 
    ISpatialGetViewMove<Self::Acceleration, K, V, H, T, N> 
    + for<'a> ISpatialView<'a,K,V,H,T,N>
    + for<'a> ISpatialViewMut<'a,K,V,H,T,N>
    + for<'a> ISpatialViewMove<'a,Self::Acceleration,K,V,H,T,N>
    where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type Acceleration : SpatialIndex<K, T,N>; // + SpatialSetBoundingBox<K,T,N>;

    //fn acceleration(&self) -> &Self::Acceleration;
    //fn acceleration_mut(&self) -> &mut Self::Acceleration;
}

/// The coordinate type of a spatial: a float or an integer.
pub trait SpatialScalar: Primitive {}
impl<P> SpatialScalar for P where P: Primitive {}

/*
/// Chooses how a [`SpatialOf`] finds the entities in a rectangle: a zero sized marker, with its [`SpatialIndex`].
pub trait SpatialAcceleration<K, T, const N: usize> 
 where  
    K: SpatialKey,
    T: Number,
{
    type Index: SpatialIndex<K, T, N>;
}
*/

/*
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpatialInsert<T, const N: usize>
    where T: Number
{
    pub slot: SpatialSlotIndex,
    pub rect: Rectangle<T, N>,
}
*/
//pub type SpatialIndexRect<T, const N: usize> = (SpatialSlotIndex, Rectangle<T, N>);

/*
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpatialRemove<T, const N: usize>
    where T: Number
{
    pub slot: SpatialSlotIndex,
    pub rect: Rectangle<T, N>,
}
*/



pub trait SpatialIndexQuery<K, T, const N: usize>
    where T: Number, K: SpatialKey
{
    fn query_rect<'a, F>(&'a self, rect: Rectangle<T, N>) -> impl Iterator<Item = K> + 'a; 
}

pub trait SpatialIndexMove<K, T, const N: usize>
    where T: Number, K: SpatialKey
{
    // Panic if the slice len differ
    fn move_many_to<H>(&mut self, id: &[K], rect: &[H], to: &[H]) where H: SpatialHitbox<T,N>;
    fn move_to<H>(&mut self, id: K, old: H, to: H) where H: SpatialHitbox<T,N>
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

/// The acceleration structure of a [`SpatialOf`]. It only knows the entities by their slot in the [`GenVec`] and their rectangle.
///
/// [`SpatialIndex::query`] can give too many candidates, and the same one many times:
/// the [`SpatialOf`] removes the duplicates and checks the overlap.
pub trait SpatialIndex<K, T, const N: usize>: Default + Clone + Clear + 
    SpatialIndexQuery<K, T, N> + 
    SpatialIndexMove<K, T, N> +
    SpatialIndexInsert<K, T, N> +
    SpatialIndexRemove<K, T, N> +
    where T: Number, K: SpatialKey
{}



/*
/// A moving view of a part of the spatial structure `S`: croppable, and iterated by [`IntoIterator`].
/// The values and their hitbox can change.
///
/// Also an [`ISpatialGetViewMove`]: it can be read or reborrowed without consuming it.
pub trait ISpatialViewMove<'a, S, K, V, H, T, const N: usize>: ISpatialGetViewMove<'a,K, V, H, T, N, Hook = S> + Crop<T, N>
where
    S: IterMove<Item = SpatialEntryMove<'a, S, K, V, H, T, N>>,
    S: ISpatialMoveHook<K, H> + 'a,
    K: SpatialID,
    H: ISpatialHitbox<T, N> + 'a,
    T: Number,
    V: 'a,
{
    /// Returns the old hitbox, `None` if there is no such key.
    fn set_hitbox(&mut self, key: K, hitbox: H) -> Option<H> {
        self.hitbox_map(key, |h| mem::replace(h, hitbox))
    }

    /// Changes the hitbox of the key with `f`, and moves it in the spatial structure. `None` if there is no such key.
    ///
    /// Any key of the structure, also outside the rectangle of the view.
    fn hitbox_map<F, R>(&mut self, key: K, f: F) -> Option<R>
    where
        F: FnOnce(&mut H) -> R;
}
*/





/*
/// An entry of a moving view ([`ISpatialViewMove`]): the value and the hitbox can change.
///
/// When the hitbox changed ([`ISpatialEntryMove::hitbox_mut`], [`SetRectangle`]...), the entry is moved in the
/// spatial structure when dropped. Forgetting it ([`mem::forget`]) is safe, but the structure then keeps looking
/// for the entry at its old place.
pub struct SpatialEntryMove<'a, S, K, V, H, T, const N: usize>
//where
    //S: ISpatialMoveHook<K, H>,
{
    key: K,
    value: &'a mut V,
    hitbox: &'a mut H,
    /// The bounding box of the hitbox when the entry was created: computed again from the hitbox once it changed.
    bounding_box: Rectangle<T, N>,
    extra: S::Extra,
    /// Only used to update the acceleration structure, see [`ISpatialMoveHook`].
    /// Also makes the entry `!Send` and `!Sync`: two entries can't be dropped at the same time.
    spatial: *mut S,
    dirty_hitbox: bool,
    phantom: PhantomData<&'a mut S>,
}
*/



/*

/// Where the entries of a spatial structure are updated when their hitbox changed through a [`SpatialEntryMove`].
///
/// # Safety
///
/// [`Self::hitbox_moved`] is called while other [`SpatialEntryMove`]s of the same structure are alive:
/// it must only access the parts of the structure that no entry borrows (the acceleration structure),
/// through `this` (a raw pointer), never through a reference to the whole structure.
#[doc(hidden)]
pub unsafe trait ISpatialMoveHook<K, H> {
    /// What the hook needs to know about the entry, saved when the entry is created (its old place...).
    type Extra;

    /// The hitbox of the entry `key` changed to `hitbox`.
    ///
    /// # Safety
    ///
    /// `this` is the pointer given to [`SpatialEntryMove`] when it was created, still valid.
    unsafe fn hitbox_moved(this: *mut Self, key: &K, hitbox: &H, extra: &Self::Extra);
}



impl<'a, S, K, V, H, T, const N: usize> SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: ISpatialMoveHook<K, H>,
{
    /// # Safety
    ///
    /// `spatial` must stay valid for `'a`, and `value` and `hitbox` must not overlap what
    /// [`ISpatialMoveHook::hitbox_moved`] accesses.
    pub(crate) unsafe fn new(key: K, value: &'a mut V, hitbox: &'a mut H, extra: S::Extra, spatial: *mut S) -> Self
    where
        H: ISpatialHitbox<T, N>,
        T: Number,
    {
        Self {
            key,
            value,
            bounding_box: hitbox.bounding_box(),
            hitbox,
            extra,
            spatial,
            dirty_hitbox: false,
            phantom: PhantomData,
        }
    }

    /// The rectangle containing the hitbox, also after a change of the hitbox.
    pub fn bounding_box(&self) -> Rectangle<T, N>
    where
        H: ISpatialHitbox<T, N>,
        T: Number,
    {
        if self.dirty_hitbox { self.hitbox.bounding_box() } else { self.bounding_box }
    }
}

impl<'a, S, K, V, H, T, const N: usize> Drop for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: ISpatialMoveHook<K, H>,
{
    fn drop(&mut self) {
        if self.dirty_hitbox {
            unsafe { S::hitbox_moved(self.spatial, &self.key, self.hitbox, &self.extra) };
        }
    }
}

impl<'a, S, K, V, H, T, const N: usize> fmt::Debug for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: ISpatialMoveHook<K, H>,
    K: fmt::Debug,
    V: fmt::Debug,
    H: fmt::Debug + ISpatialHitbox<T, N>,
    T: Number + fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SpatialEntryMove")
            .field("key", &self.key)
            .field("value", &self.value)
            .field("hitbox", &self.hitbox)
            .field("bounding_box", &self.bounding_box())
            .finish()
    }
}

/// An entry: its key, its value, its hitbox and its bounding box.
/// Also a [`Hitbox`] itself: the one of the entry, its rectangle is the bounding box.
pub trait ISpatialEntry<K, V, H, T, const N: usize>: ISpatialHitbox<T, N>
where
    T: Number,
    H: ISpatialHitbox<T, N>,
{
    fn key(&self) -> K;
    fn value(&self) -> &V;
    fn hitbox(&self) -> &H;
}
pub trait ISpatialEntryMut<K, V, H, T, const N: usize>: ISpatialEntry<K, V, H, T, N>
where
    T: Number,
    H: ISpatialHitbox<T, N>,
{
    fn value_mut(&mut self) -> &mut V;
}
pub trait ISpatialEntryMove<K, V, H, T, const N: usize>: ISpatialEntryMut<K, V, H, T, N>
where
    T: Number,
    H: ISpatialHitbox<T, N>,
{
    /// The entry is moved in the spatial structure when dropped.
    fn hitbox_mut(&mut self) -> &mut H;

    /// Returns the old hitbox. The entry is moved in the spatial structure when dropped.
    fn set_hitbox(&mut self, hitbox: H) -> H {
        mem::replace(self.hitbox_mut(), hitbox)
    }
}

/// The rectangle of an entry is its bounding box.
macro_rules! impl_entry_hitbox {
    ([$($param:tt)*], $ty:ty) => {
        impl<$($param)*, T, const N: usize> GetPosition<T, N> for $ty
        where
            T: Number,
        {
            fn pos(&self) -> Vector<T, N> {
                self.bounding_box.pos
            }
        }
        impl<$($param)*, T, const N: usize> GetSize<T, N> for $ty
        where
            T: Number,
        {
            fn size(&self) -> Vector<T, N> {
                self.bounding_box.size
            }
        }
        impl<$($param)*, T, const N: usize> SpatialHitbox<T, N> for $ty
        where
            H: SpatialHitbox<T, N>,
            T: Number,
        {
            fn extra_margin(&self) -> T {
                self.hitbox.extra_margin()
            }
            fn bounding_box(&self) -> Rectangle<T, N> {
                self.bounding_box
            }
        }
        impl<$($param)*, T, const N: usize> ISpatialEntry<K, V, H, T, N> for $ty
        where
            K: Copy,
            H: SpatialHitbox<T, N>,
            T: Number,
        {
            fn key(&self) -> K {
                self.key
            }
            fn value(&self) -> &V {
                &self.value
            }
            fn hitbox(&self) -> &H {
                &self.hitbox
            }
        }
    };
}
impl_entry_hitbox!([K, V, H], SpatialEntry<K, V, H, T, N>);
impl_entry_hitbox!(['a, K, V, H], SpatialEntryRef<'a, K, V, H, T, N>);
impl_entry_hitbox!(['a, K, V, H], SpatialEntryMut<'a, K, V, H, T, N>);

impl<K, V, H, T, const N: usize> ISpatialEntryMut<K, V, H, T, N> for SpatialEntry<K, V, H, T, N>
where
    K: Copy,
    H: ISpatialHitbox<T, N>,
    T: Number,
{
    fn value_mut(&mut self) -> &mut V {
        &mut self.value
    }
}
impl<'a, K, V, H, T, const N: usize> ISpatialEntryMut<K, V, H, T, N> for SpatialEntryMut<'a, K, V, H, T, N>
where
    K: Copy,
    H: ISpatialHitbox<T, N>,
    T: Number,
{
    fn value_mut(&mut self) -> &mut V {
        self.value
    }
}

impl<'a, S, K, V, H, T, const N: usize> GetPosition<T, N> for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: ISpatialMoveHook<K, H>,
    H: ISpatialHitbox<T, N>,
    T: Number,
{
    fn pos(&self) -> Vector<T, N> {
        SpatialEntryMove::bounding_box(self).pos
    }
}
impl<'a, S, K, V, H, T, const N: usize> GetSize<T, N> for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: ISpatialMoveHook<K, H>,
    H: ISpatialHitbox<T, N>,
    T: Number,
{
    fn size(&self) -> Vector<T, N> {
        SpatialEntryMove::bounding_box(self).size
    }
}
impl<'a, S, K, V, H, T, const N: usize> ISpatialHitbox<T, N> for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: ISpatialMoveHook<K, H>,
    H: ISpatialHitbox<T, N>,
    T: Number,
{
    fn extra_margin(&self) -> T {
        self.hitbox.extra_margin()
    }
    fn bounding_box(&self) -> Rectangle<T, N> {
        SpatialEntryMove::bounding_box(self)
    }
}
/// Moves the hitbox: the entry is moved in the spatial structure when dropped.
impl<'a, S, K, V, H, T, const N: usize> SetPosition<T, N> for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: ISpatialMoveHook<K, H>,
    H: ISpatialHitbox<T, N> + SetPosition<T, N>,
    T: Number,
{
    fn set_pos(&mut self, pos: Vector<T, N>) -> bool {
        let applied = self.hitbox.set_pos(pos);
        self.dirty_hitbox |= applied;
        applied
    }
}
/// Resizes the hitbox: the entry is moved in the spatial structure when dropped.
impl<'a, S, K, V, H, T, const N: usize> SetSize<T, N> for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: ISpatialMoveHook<K, H>,
    H: ISpatialHitbox<T, N> + SetSize<T, N>,
    T: Number,
{
    fn set_size(&mut self, size: Vector<T, N>) -> bool {
        let applied = self.hitbox.set_size(size);
        self.dirty_hitbox |= applied;
        applied
    }
}
/// Changes the hitbox: the entry is moved in the spatial structure when dropped.
impl<'a, S, K, V, H, T, const N: usize> SetRectangle<T, N> for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: ISpatialMoveHook<K, H>,
    H: ISpatialHitbox<T, N> + SetRectangle<T, N>,
    T: Number,
{
    fn set_rect(&mut self, rect: Rectangle<T, N>) -> bool {
        let applied = self.hitbox.set_rect(rect);
        self.dirty_hitbox |= applied;
        applied
    }
    unsafe fn set_rect_unchecked(&mut self, rect: Rectangle<T, N>) {
        self.dirty_hitbox = true;
        unsafe { self.hitbox.set_rect_unchecked(rect) }
    }
}
impl<'a, S, K, V, H, T, const N: usize> ISpatialEntry<K, V, H, T, N> for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: ISpatialMoveHook<K, H>,
    K: Copy,
    H: ISpatialHitbox<T, N>,
    T: Number,
{
    fn key(&self) -> K {
        self.key
    }
    fn value(&self) -> &V {
        self.value
    }
    fn hitbox(&self) -> &H {
        self.hitbox
    }
}
impl<'a, S, K, V, H, T, const N: usize> ISpatialEntryMut<K, V, H, T, N> for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: ISpatialMoveHook<K, H>,
    K: Copy,
    H: ISpatialHitbox<T, N>,
    T: Number,
{
    fn value_mut(&mut self) -> &mut V {
        self.value
    }
}
impl<'a, S, K, V, H, T, const N: usize> ISpatialEntryMove<K, V, H, T, N> for SpatialEntryMove<'a, S, K, V, H, T, N>
where
    S: ISpatialMoveHook<K, H>,
    K: Copy,
    H: ISpatialHitbox<T, N>,
    T: Number,
{
    fn hitbox_mut(&mut self) -> &mut H {
        self.dirty_hitbox = true;
        self.hitbox
    }
}


/// Gives a view where the entries can move: only for the structures where they can (not the grids).
///
/// Implemented by the structure, and by its moving views (a reborrow).
pub trait ISpatialGetViewMove<K, V, H, T, const N: usize>: ISpatialGetViewMut<K, V, H, T, N>
where
    K: SpatialID,
    H: ISpatialHitbox<T, N>,
    T: Number,
{
    /// The structure whose acceleration is updated when an entry moves: `Self` for the structure itself.
    type Hook: ISpatialMoveHook<K, H>;

    type ViewMove<'a>: ISpatialViewMove<'a, Self::Hook, K, V, H, T, N>
    where
        Self: 'a,
        Self::Hook: 'a,
        V: 'a,
        H: 'a;
    fn view_move<'a>(&'a mut self) -> Self::ViewMove<'a>;
}

/// A spatial structure owning its entries: they can move ([`ISpatialGetViewMove`]), and be moved out ([`IntoIterator`]).
pub trait ISpatial<K, V, H, T, const N: usize>: ISpatialGetViewMove<K, V, H, T, N> + IntoIterator<Item = SpatialEntry<K, V, H, T, N>>
where
    K: SpatialID,
    H: ISpatialHitbox<T, N>,
    T: Number,
{
}
impl<S, K, V, H, T, const N: usize> ISpatial<K, V, H, T, N> for S
where
    S: ISpatialGetViewMove<K, V, H, T, N> + IntoIterator<Item = SpatialEntry<K, V, H, T, N>>,
    K: SpatialID,
    H: ISpatialHitbox<T, N>,
    T: Number,
{
}

// Note: speed (bounding box extra value) should be indicated inside the shape/hitbox it self, hitbox should define the average speed ?

/// The rectangle of the whole space, for a view of a structure without bounds (an infinite grid, a spatial) before a crop:
/// as large as the coordinates allow, without overflowing its end.
pub(crate) fn whole_space<T, const N: usize>() -> Rectangle<T, N>
where
    T: Primitive,
{
    Rectangle::new(Vector::splat(T::MIN / (T::ONE + T::ONE)), Vector::splat(T::MAX))
}

/// The rectangle to query for a view: `None` for the whole structure (no crop, or a crop to the whole space).
pub(crate) fn query_rect<T, const N: usize>(rect: Option<Rectangle<T, N>>) -> Option<Rectangle<T, N>>
where
    T: Primitive,
{
    rect.filter(|rect| *rect != whole_space())
}

/// The entry of a grid cell: its hitbox (and its bounding box) is the cell, a [`Rectangle`] of size one.
pub(crate) fn cell_entry<T, Idx, const N: usize>((pos, value): (Vector<Idx, N>, T)) -> SpatialEntry<Vector<Idx, N>, T, Rectangle<Idx, N>, Idx, N>
where
    Idx: Number,
{
    let cell = Rectangle::new(pos, Vector::ONE);
    SpatialEntry::with_bounding_box(pos, value, cell, cell)
}
/// The entry of a grid cell: its hitbox is the cell, a [`Rectangle`] of size one.
pub(crate) fn cell_entry_ref<'a, T, Idx, const N: usize>((pos, value): (Vector<Idx, N>, &'a T)) -> SpatialEntryRef<'a, Vector<Idx, N>, T, Rectangle<Idx, N>, Idx, N>
where
    Idx: Number,
{
    let cell = Rectangle::new(pos, Vector::ONE);
    SpatialEntryRef::with_bounding_box(pos, value, cell, cell)
}
/// The entry of a grid cell: its hitbox is the cell, a [`Rectangle`] of size one.
pub(crate) fn cell_entry_mut<'a, T, Idx, const N: usize>((pos, value): (Vector<Idx, N>, &'a mut T)) -> SpatialEntryMut<'a, Vector<Idx, N>, T, Rectangle<Idx, N>, Idx, N>
where
    Idx: Number,
{
    let cell = Rectangle::new(pos, Vector::ONE);
    SpatialEntryMut::with_bounding_box(pos, value, cell, cell)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Works with every spatial structure: a view, cropped, then iterated.
    fn keys_in<S, K, V, H>(spatial: &S, rect: Rectangle<int, 2>) -> Vec<K>
    where
        S: ISpatialGetView<K, V, H, int, 2>,
        K: SpatialID,
        H: ISpatialHitbox<int, 2>,
    {
        let mut view = spatial.view();
        view.crop(rect);
        view.into_iter().map(|entry| entry.key).collect()
    }

    #[test]
    fn grid_view() {
        let grid = Grid2::from_fn(vec2i(4, 4), |p| p.x + 10 * p.y);
        assert_eq!(keys_in(&grid, rect2i(1, 1, 2, 1)), [vec2i(1, 1), vec2i(2, 1)]);

        // Cropping a cropped view: relative to it, the keys stay the ones of the grid.
        let mut view = ISpatialGetView::view(&grid);
        view.crop(rect2i(1, 1, 3, 3));
        view.crop(rect2i(1, 1, 8, 8));
        let entries: Vec<_> = view.into_iter().map(|entry| (entry.key, *entry.value, entry.hitbox, entry.bounding_box)).collect();
        assert_eq!(entries[0], (vec2i(2, 2), 22, rect2i(2, 2, 1, 1), rect2i(2, 2, 1, 1)));
        assert_eq!(entries.len(), 4);
    }

    #[test]
    fn grid_view_mut() {
        let mut grid = Grid2::from_fn(vec2i(3, 3), |_| 0);
        let mut view = ISpatialGetViewMut::view_mut(&mut grid);
        view.crop(rect2i(1, 0, 2, 2));
        for entry in view {
            *entry.value = entry.key.x + entry.key.y;
        }
        assert_eq!(grid[vec2i(0, 0)], 0);
        assert_eq!(grid[vec2i(2, 1)], 3);
        assert_eq!(grid[vec2i(2, 2)], 0);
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
        assert_eq!(view.into_iter().count(), 3);

        let mut view = ISpatialGetViewMut::view_mut(&mut world);
        view.crop(rect2i(0, 0, 10, 10));
        view.into_iter().for_each(|entry| *entry.value = entry.value.to_ascii_uppercase());
        assert_eq!(world.get(vec2i(3, 3)), Some(&'C'));
        assert_eq!(world.get(vec2i(-100, 5)), Some(&'b'));
    }

    #[test]
    fn spatial_view() {
        let mut world = SpatialRect2i::<&str>::new();
        let a = world.insert(rect2i(0, 0, 2, 2), "a");
        let b = world.insert(rect2i(10, 0, 2, 2), "b");

        assert_eq!(keys_in(&world, rect2i(-5, -5, 6, 6)), [a]);
        // Touching counts for entities.
        assert_eq!(keys_in(&world, rect2i(2, 2, 8, 8)), [a, b]);

        let mut view = ISpatialGetViewMut::view_mut(&mut world);
        view.crop(rect2i(9, 0, 1, 1));
        for entry in view {
            *entry.value = "B";
        }
        assert_eq!(world[b], "B");
        assert_eq!(world[a], "a");

        let owned: Vec<_> = world.into_iter().map(|entry| (entry.key, entry.value, entry.hitbox)).collect();
        assert_eq!(owned, [(a, "a", rect2i(0, 0, 2, 2)), (b, "B", rect2i(10, 0, 2, 2))]);
    }

    /// The moved entities are found at their new place, also with a margin (a speed).
    fn spatial_view_move<A: SpatialAcceleration>() {
        let mut world = SpatialOf::<&str, int, 2, A>::new();
        let a = world.insert(rect2i(0, 0, 2, 2), "a");
        let fast = world.insert_with_speed(rect2i(1, 1, 1, 1), 3, "fast");
        let b = world.insert(rect2i(50, 50, 2, 2), "b");

        let mut view = ISpatialGetViewMove::view_move(&mut world);
        view.crop(rect2i(0, 0, 4, 4));
        let mut entries: Vec<_> = view.into_iter().collect();
        assert_eq!(entries.len(), 2);
        for entry in &mut entries {
            // Far from the old place: moved in the index.
            entry.hitbox_mut().move_by(vec2i(100, 0));
            // The bounding box follows the hitbox.
            assert_eq!(entry.bounding_box(), *entry.hitbox());
            *entry.value_mut() = "moved";
        }
        drop(entries);

        assert_eq!(world.rect(a), Some(rect2i(100, 0, 2, 2)));
        assert_eq!(world.rect(fast), Some(rect2i(101, 1, 1, 1)));
        assert_eq!(keys_in(&world, rect2i(0, 0, 4, 4)), []);
        assert_eq!(keys_in(&world, rect2i(99, 0, 4, 4)), [a, fast]);
        assert_eq!(world[a], "moved");

        // Inside its margin: not moved in the index, still found.
        let mut view = ISpatialGetViewMove::view_move(&mut world);
        view.crop(rect2i(101, 1, 0, 0));
        for mut entry in view {
            if entry.key() == fast {
                entry.move_by(vec2i(1, 0));
            }
        }
        assert_eq!(keys_in(&world, rect2i(102, 1, 0, 0)), [a, fast]);

        // Through the view, by key.
        let mut view = ISpatialGetViewMove::view_move(&mut world);
        assert_eq!(view.set_hitbox(b, rect2i(-50, -50, 1, 1)), Some(rect2i(50, 50, 2, 2)));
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
    fn spatial_view_move_without_margin() {
        let mut world = SpatialRect2i::<u8>::new();
        let ids: Vec<_> = (0..20).map(|i| world.insert(rect2i(i * 3, 0, 1, 1), i as u8)).collect();
        // Every entity moves, all the entries alive at the same time.
        let entries: Vec<_> = ISpatialGetViewMove::view_move(&mut world).into_iter().collect();
        for mut entry in entries {
            entry.move_by(vec2i(0, 1000));
        }
        assert_eq!(keys_in(&world, rect2i(-10, -10, 100, 100)), []);
        assert_eq!(keys_in(&world, rect2i(-10, 990, 100, 100)), ids);
    }
}


*/