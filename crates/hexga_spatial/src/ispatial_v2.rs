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


/*

query point -> impl Iterator
query rectangle -> impl Iterator
*/
