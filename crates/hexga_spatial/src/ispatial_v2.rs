use core::{cmp::Ordering, fmt};
use std::{marker::PhantomData, mem};
use hexga_core::prelude::*;
use hexga_math::prelude::*;
use hexga_utils::dirty::Dirty;

/*
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpatialEntry<Idx, K, V, const N: usize> // + ID
{
    /// A rectangle where the key is contained inside
    pub(crate) bounding_box: Rectangle<Idx, N>,
    pub(crate) key: K, //Rectangle<Idx, N>,
    pub value: V,
}
*/


pub trait GetShape<Idx,const N: usize>: GetRectangle<Idx,N> where Idx: Number {}
impl<S,T,const N: usize> GetShape<T,N> for S where S: GetRectangle<T,N>, T: Number {}

/*
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpatialEntry<K, V, S, const N: usize>
{
    pub key: K,
    pub value: V,
    pub shape: S,
    //pub : K, //Rectangle<Idx, N>,
}

pub trait ISpatialIter<K, V, S, const N: usize> : 
    IntoIterator<Item = SpatialEntry<K, V, S, N>> + 
    GetRectangle<K, N> +  SetRectangle<K, N>
    where K: Number
{
    //type IterGuard<'a> : Deref<Target = SpatialEntry<K, >;
}

//pub trait ISpatialRef<'a, P, K, V, const N: usize> : ISpatialIter<P, K, &'a V, N>


pub trait ISpatialView
{

}

/*
pub trait ISpatial<V> : GetManyMut<Self::Key, Output = V> + ISpatialIter<
{
    type Key;
}
*/

pub trait ISpatialView: IntoIterator<Item = 
{

}

pub trait ISpatialGetView
{
    type View<'a> 
}

pub trait ISpatial<K,V,GetShape,const N:  usize> : GetManyMut<K, Output = V> //+ ISpatialIter<
{
}

// Currently just a rectangle
*/

pub trait ISpatialID : Copy {}

#[derive(Clone, Copy, Debug)]
pub struct SpatialEntry<K, V, H, T, const N: usize>
    where K: ISpatialID, H: Hitbox<T,N>, T: Number
{
    pub key  : K,
    pub value: V,
    pub hitbox: H,
    pub bounding_box : Rectangle<T, N>,
}

#[derive(Debug)]
pub struct SpatialEntryRef<'a,K, V, H, T, const N: usize>
    where K: ISpatialID, H: Hitbox<T,N>, T: Number
{
    pub(crate) key : K,
    pub(crate) value: &'a V,
    pub(crate) hitbox: &'a H,
    pub(crate) bounding_box : Rectangle<T, N>,
}
#[derive(Debug)]
pub struct SpatialEntryMut<'a,K, V, H, T, const N: usize> 
    where K: ISpatialID, H: Hitbox<T,N>, T: Number
{
    pub(crate) key : K,
    pub(crate) value: &'a mut V,
    pub(crate) hitbox: &'a H,
    pub(crate) bounding_box : Rectangle<T, N>,
}

pub struct SpatialEntryMove<'a,S, K, V, H, T, const N: usize>
    where S: ISpatialViewMove<'a,K,V,H,T,N>, K: ISpatialID, H: Hitbox<T, N>, T: Number, V: 'a, H: 'a
{
    pub(crate) key : K,
    //pub value: &'a mut V,
    //pub(crate) hitbox: Dirty<&'a mut H>,
    //pub(crate) bounding_box : Dirty<Rectangle<T, N>>,
    /// Is the hitbox dirty. If true, when dropped, will update the hitbox in the spatial structure
    pub(crate) spatial : &'a mut S,
    pub(crate) dirty_hitbox: bool, 
    pub(crate) phantom: PhantomData<(V,H,T)>,
}
impl<'a,S, K, V, H, T, const N: usize> Drop for SpatialEntryMove<'a,S, K, V, H, T, N>
    where S: ISpatialViewMove<'a,K,V,H,T,N>, K: ISpatialID, H: Hitbox<T, N>, T: Number, V: 'a, H: 'a
{
    fn drop(&mut self) {
        if self.dirty_hitbox
        {
            let Self { key, spatial, dirty_hitbox: _, phantom: _ } = self;
            spatial.view_move().update_bounding_box(*key);
        }
    }
}

pub trait ISpatialEntry<K, V, H, T, const N: usize> : Hitbox<T,N>
    where T: Number, H: Hitbox<T,N>
{
    fn key(&self) -> K;
    fn bounding_box(&self) -> Rectangle<T, N> { self.rect() }
    fn value(&self) -> &V;
    fn hitbox(&self) -> &H;
}
pub trait ISpatialEntryMut<K, V, H, T, const N: usize> : ISpatialEntry<K, V, H, T, N>
    where T: Number, H: Hitbox<T,N>
{
    fn value_mut(&mut self) -> &mut V;
}
pub trait ISpatialEntryMove<'a, S, K, V, H, T, const N: usize> : 
    ISpatialEntryMut<K, V, H, T, N>  + SetRectangle<T,N>
    where K: ISpatialID, H: Hitbox<T,N>, T: Number, S: ISpatialViewMove<'a,K,V,H,T,N>, V: 'a, H: 'a
{
    //fn bounding_box(&mut self) -> &mut Rectangle<T, N>;
    //fn hitbox_mut(&mut self) -> &mut H;

    fn hitbox_mut(&mut self) -> &mut H;

    /*
    fn set_hitbox(&mut self, hitbox: H) -> H {
        let key: K = self.key();
        unsafe { self.view_move_unchecked() }.set_hitbox(key, hitbox).unwrap()
    }

    fn hitbox_map<F,R>(&mut self, f: F) -> R
    where
        F: FnOnce(&mut H) -> R
    {
        let key: K = self.key();
        unsafe { self.view_move_unchecked() }.hitbox_map(key, f).unwrap()
    }
    */

    #[doc(hidden)]
    /// # Safety
    /// This function is unsafe because it allows to get a multiple mutable reference to the spatial structure.
    /// It also make sure to only mutate the hitbox of the current entry, and not any other entry.
    unsafe fn view_move_unchecked(&mut self) -> &mut S;
}


pub trait Hitbox<T, const N: usize> : GetRectangle<T,N>
    where T: Number
{
    /// Generally
    fn extra_margin(&self) -> T { T::ZERO }
    fn bounding_box(&self) -> Rectangle<T,N> { self.rect() }
    fn bounding_box_with_margin(&self) -> Rectangle<T,N> { self.bounding_box().expand(self.extra_margin()) }
}



pub trait ISpatialView<'a,K, V: 'a, H:'a, T, const N: usize> : 
    Iterator<Item = SpatialEntryRef<'a, K, V, H, T, N>> + 
    ISpatialGetView<K, V, H, T, N> +
    GetRectangle<T,N> + SetRectangle<T,N>
    where 
    K: ISpatialID,
    H: Hitbox<T,N>,
    T: Number, 
{
}
pub trait ISpatialViewMut<'a,K, V: 'a, H:'a, T, const N: usize> : 
    Iterator<Item = SpatialEntryMut<'a, K, V, H, T, N>> +
    ISpatialGetViewMut<K, V, H, T, N>
    + GetRectangle<T,N> + SetRectangle<T,N>
    where 
    K: ISpatialID,
    H: Hitbox<T,N>,
    T: Number, 
{
}

pub trait ISpatialViewMove<'a, K, V: 'a, H: 'a, T, const N: usize>:
    Sized +
    Iterator<Item = SpatialEntryMove<'a, Self, K, V, H, T, N>> +
    ISpatialGetViewMove<K, V, H, T, N>
    + GetRectangle<T, N>
    + SetRectangle<T, N>
where
    K: ISpatialID,
    H: Hitbox<T, N>,
    T: Number,
    Self: 'a
{
    fn set_hitbox(&mut self, id: K, hitbox: H) -> Option<H> {
        self.hitbox_map(id, |h| mem::replace(h, hitbox))
    }

    fn hitbox_map<F,R>(&mut self, id: K, f: F) -> Option<R>
    where
        F: FnOnce(&mut H) -> R;

    #[doc(hidden)]
    unsafe fn hitbox_mut_no_update(&mut self, id: K) -> &mut H;
    #[doc(hidden)]
    fn update_bounding_box(&mut self, id: K);
}

pub trait ISpatialGetView<K, V, H, T, const N: usize>
    where 
    K: ISpatialID,
    H: Hitbox<T,N>,
    T: Number, 
{
    type View<'a>: ISpatialView<'a,K,V,H,T,N> where Self: 'a, V:'a, H:'a;
    fn view<'a>(&'a self) -> Self::View<'a>;
}
pub trait ISpatialGetViewMut<K, V, H, T, const N: usize> : ISpatialGetView<K,V,H,T,N>
    where 
    K: ISpatialID,
    H: Hitbox<T,N>,
    T: Number, 
{
    type ViewMut<'a>: ISpatialViewMut<'a,K,V,H,T,N> where Self: 'a, V:'a, H:'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a>;
}

pub trait ISpatialGetViewMove<K, V, H, T, const N: usize> : ISpatialGetView<K,V,H,T,N>
    where 
    K: ISpatialID,
    H: Hitbox<T,N>,
    T: Number, 
{
    type ViewMove<'a>: ISpatialViewMove<'a,K,V,H,T,N> where Self: 'a, V:'a, H:'a;
    fn view_move<'a>(&'a mut self) -> Self::ViewMove<'a>;
}

// By value
pub trait ISpatial<K, V, H, T, const N: usize> : 
    ISpatialGetViewMove<K,V,H,T,N> + 
    IntoIterator<Item = SpatialEntry<K,V,H,T,N>>
    where 
    K: ISpatialID,
    H: Hitbox<T,N>,
    T: Number, 
{
    //fn set_bounding_box(&mut self, bounding_box: Rectangle<T,N>);
    //fn set_bounding_box(&mut self, key: K, bounding_box: Rectangle<T,N>);
}




















/*
pub struct SpatialShapeGuardMut<'a, S>,
{
    shape : &mut S


}
*/

//pub trait ISpatialIterPoint<K, V, S> : IntoIterator<Item = SpatialEntry<K,V,S>> {}
//pub trait ISpatialIterPointRef<'a, K, V: 'a, S> : IntoIterator<Item = SpatialEntry<K,&'a V,S>> {}
//pub trait ISpatialIterPointMut<'a, K, V: 'a, S> : IntoIterator<Item = SpatialEntry<K,&'a mut V,S>> {}

/*
pub struct SpatialGetMut<K, V, S>
{
    pub key: K,
    pub value: V,
    pub shape: S,
}
*/

/*
pub trait ISpatialBase<K, V, S, T, const N: usize> : GetRectangle<T,N> + SetRectangle<T,N>
    where T: Number
{
}

pub trait ISpatialGetView<K, V, S, T, const N: usize> : 
    ISpatialBase<K,V,S,T,N>
    where T: Number
{
    type View<'a>: ISpatialView<'a,K,V,S,T,N> where Self: 'a;
    fn view<'a>(&'a self) -> Self::View<'a>;
}
/// Read only view to a rectangle portion of the space
pub trait ISpatialView<'a, K, V: 'a, S: 'a, T, const N: usize> : 
    ISpatialBase<K,V,S,T,N>
    where
    &'a Self: IntoIterator<Item =  SpatialEntry<K,&'a V,&'a S,T,N>>,
    T: Number, Self: 'a
{
    fn entries(&self) -> <&'a Self as IntoIterator<Item =  SpatialEntry<K,&'a V,&'a S,T,N>>>::IntoIter { self.into_iter() }
    // fn at(self, point: Vector<T, N>) -> 
    //fn key<'a>(&'a self) -> impl Iterator<Item = K> where V: 'a, S: 'a { self.entries().map(|e| e.key) } 
    //fn entries<'a>(&'a self) -> impl Iterator<Item = SpatialEntry<K,&'a V,&'a S,T,N>> where V: 'a, S: 'a;
}
*/


/*
pub trait ISpatialQueryMut<K, V, S, T, const N: usize> : ISpatialView<K,V,S,T,N>
    where T: Number
{
    fn entries_mut<'a>(&'a self) -> impl Iterator<Item = SpatialEntry<K,&'a V,&'a S,T,N>> where V: 'a, S: 'a;
}

pub trait ISpatialQueryMutMove<K, V, S, T, const N: usize> : GetRectangle<T,N> + SetRectangle<T,N>
{

}
*/



// Note: speed (bounding box extra value) should be indicated inside the shape/hitbox it self, hitbox should define the average speed ?

/*
pub trait ISpatial<K, V, S, T, const N: usize> : 
    ISpatialBase<K,V,S,T,N>
    //ISpatialView<K,V,S,T,N> +
    //ISpatialQueryMut<K,V,S,T,N> +
    //ISpatialQueryMutMove<K,V,S,T,N> +

    //Insert
    where T: Number,
    for<'a> &'a Self: View<'a>,
    for<'a> &'a mut Self: ViewMut<'a>,
{
    type View<'a>: ISpatialView<K,V,S,T,N>;
    /// Can mutate the data, without changing the position/size/rectangle/shape
    type ViewMut<'a>: ISpatialViewMut<K,V,S,T,N>;
    /// Can mutate the data, as well as changing the position/size/rectangle/shape
    type ViewMove<'a>: ISpatialViewMove<K,V,S,T,N>; 



    //fn bounding_box(&self) -> Rectangle<T,N>;
    //fn into_iter(self) ->  impl IntoIterator<Item = SpatialEntry<K,V,S>>
    //fn 
}
*/

fn foo<S: >(mut s: S)
{
    
}


/*

query point -> impl Iterator
query rectangle -> impl Iterator
*/
