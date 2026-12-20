use super::*;
use crate::utils::DoubleDerefOption;

macro_rules! forward_collection_read {
    ([$($parameters:tt)*] $wrapper:ty => $inner:ty, $read:path) => {
        impl<$($parameters)*, Output: ?Sized> Collection<Output> for $wrapper
        where $inner: Collection<Output>,
        {
            type Ref<'a> = <$inner as Collection<Output>>::Ref<'a>
            where Self: 'a, Output: 'a;
        }

        impl<$($parameters)*, Idx> CollectionIndex<Idx> for $wrapper
        where $inner: CollectionIndex<Idx>,
        {
            type Output = <$inner as CollectionIndex<Idx>>::Output;
            type Ref<'a> = <$inner as CollectionIndex<Idx>>::Ref<'a>
            where Self: 'a, Self::Output: 'a;
        }

        impl<$($parameters)*, Idx> Get<Idx> for $wrapper
        where $inner: Get<Idx>,
        {
            fn get<'a>(&'a self, index: Idx) -> Option<Self::Ref<'a>>
            where Self::Output: 'a,
            {
                Get::get($read(self), index)
            }
        }

        impl<$($parameters)*, Idx> TryGet<Idx> for $wrapper
        where $inner: TryGet<Idx>,
        {
            type Error = <$inner as TryGet<Idx>>::Error;

            fn try_get<'a>(&'a self, index: Idx) -> Result<Self::Ref<'a>, Self::Error>
            where Self::Output: 'a,
            {
                TryGet::try_get($read(self), index)
            }
        }

        forward_collection_peek!([$($parameters)*] $wrapper => $inner, $read, First, first);
        forward_collection_peek!([$($parameters)*] $wrapper => $inner, $read, Last, last);

        forward_collection_inspect!([$($parameters)*] $wrapper => $inner, $read);
    };
}

/// Forward the collection traits that read a collection ([`Length`], [`Capacity`]...)
/// from a wrapper to its inner collection, accessed with `$read(&wrapper)` (ex: a lock guard).
///
/// ```ignore
/// forward_collection_inspect!([C] MyWrapper<C> => C, MyWrapper::read);
/// ```
///
/// The generic parameters of the wrapper can't be named `T` (used by the generated impls).
#[doc(hidden)]
#[macro_export]
macro_rules! forward_collection_inspect {
    ([$($parameters:tt)*] $wrapper:ty => $inner:ty, $read:path) => {
        impl<$($parameters)*> $crate::collections::Length for $wrapper
        where $inner: $crate::collections::Length,
        {
            fn len(&self) -> usize { $crate::collections::Length::len(&*$read(self)) }
            fn is_empty(&self) -> bool { $crate::collections::Length::is_empty(&*$read(self)) }
        }

        impl<$($parameters)*, T> $crate::collections::Capacity<T> for $wrapper
        where $inner: $crate::collections::Capacity<T>,
        {
            fn capacity(&self) -> usize { $crate::collections::Capacity::capacity(&*$read(self)) }
        }

        impl<$($parameters)*> $crate::collections::CollectionBijective for $wrapper where $inner: $crate::collections::CollectionBijective {}
    };
}

macro_rules! forward_collection_peek {
    ([$($parameters:tt)*] $wrapper:ty => $inner:ty, $read:path, $trait:ident, $method:ident) => {
        impl<$($parameters)*, Idx> $trait<Idx> for $wrapper
        where $inner: $trait<Idx>,
        {
            fn $method<'a>(&'a self) -> Option<Self::Ref<'a>>
            where Self::Output: 'a,
            {
                $trait::$method($read(self))
            }
        }
    };
}

macro_rules! forward_collection_mut_peek {
    ([$($parameters:tt)*] $wrapper:ty => $inner:ty, ($receiver:ident => $access:expr), $trait:ident, $method:ident) => {
        impl<$($parameters)*, Idx> $trait<Idx> for $wrapper
        where $inner: $trait<Idx>,
        {
            fn $method<'a>(&'a mut self) -> Option<Self::RefMut<'a>>
            where Self::OutputMut: 'a,
            {
                $trait::$method({ let $receiver = self; $access })
            }
        }
    };
}

macro_rules! forward_collection_write {
    ([$($parameters:tt)*] $wrapper:ty => $inner:ty, ($receiver:ident => $access:expr)) => {
        impl<$($parameters)*, Output: ?Sized> CollectionMut<Output> for $wrapper
        where $inner: CollectionMut<Output>,
        {
            type RefMut<'a> = <$inner as CollectionMut<Output>>::RefMut<'a>
            where Self: 'a, Output: 'a;
        }

        impl<$($parameters)*, Idx> CollectionIndexMut<Idx> for $wrapper
        where $inner: CollectionIndexMut<Idx>,
        {
            type OutputMut = <$inner as CollectionIndexMut<Idx>>::OutputMut;
            type RefMut<'a> = <$inner as CollectionIndexMut<Idx>>::RefMut<'a>
            where Self: 'a, Self::OutputMut: 'a;
        }

        impl<$($parameters)*, Idx> GetMut<Idx> for $wrapper
        where $inner: GetMut<Idx>,
        {
            fn get_mut<'a>(&'a mut self, index: Idx) -> Option<Self::RefMut<'a>>
            where Self::OutputMut: 'a,
            {
                GetMut::get_mut({ let $receiver = self; $access }, index)
            }
        }

        impl<$($parameters)*, Idx> TryGetMut<Idx> for $wrapper
        where $inner: TryGetMut<Idx>,
        {
            fn try_get_mut<'a>(&'a mut self, index: Idx) -> Result<Self::RefMut<'a>, Self::Error>
            where Self::OutputMut: 'a,
            {
                TryGetMut::try_get_mut({ let $receiver = self; $access }, index)
            }
        }

        impl<$($parameters)*, Idx> GetManyMut<Idx> for $wrapper
        where $inner: GetManyMut<Idx>,
        {
            fn try_get_many_mut<'a, const N: usize>(&'a mut self, indices: [Idx; N]) -> Result<[Self::RefMut<'a>; N], ManyMutError>
            where Self::OutputMut: 'a,
            {
                GetManyMut::try_get_many_mut({ let $receiver = self; $access }, indices)
            }

            fn get_many_mut<'a, const N: usize>(&'a mut self, indices: [Idx; N]) -> Option<[Self::RefMut<'a>; N]>
            where Self::OutputMut: 'a,
            {
                GetManyMut::get_many_mut({ let $receiver = self; $access }, indices)
            }
        }

        forward_collection_mut_peek!([$($parameters)*] $wrapper => $inner, ($receiver => $access), FirstMut, first_mut);
        forward_collection_mut_peek!([$($parameters)*] $wrapper => $inner, ($receiver => $access), LastMut, last_mut);

        forward_collection_edit!([$($parameters)*] $wrapper => $inner, ($receiver => $access));
    };
}

/// Forward the collection traits that modify a collection ([`Push`], [`Pop`], [`Clear`], [`Insert`], [`Remove`]...)
/// from a wrapper to its inner collection, accessed with `$access` (ex: a lock guard).
///
/// ```ignore
/// forward_collection_edit!([C] MyWrapper<C> => C, (wrapper => wrapper.write()));
/// ```
///
/// The generic parameters of the wrapper can't be named `T`, `K`, `V` or `Idx` (used by the generated impls).
#[doc(hidden)]
#[macro_export]
macro_rules! forward_collection_edit {
    ([$($parameters:tt)*] $wrapper:ty => $inner:ty, ($receiver:ident => $access:expr)) => {
        $crate::forward_collection_push!([$($parameters)*] $wrapper => $inner, ($receiver => $access), Push, push, push_dup, TryPush, try_push);
        $crate::forward_collection_push!([$($parameters)*] $wrapper => $inner, ($receiver => $access), PushFront, push_front, push_front_dup, TryPushFront, try_push_front);
        $crate::forward_collection_pop!([$($parameters)*] $wrapper => $inner, ($receiver => $access), Pop, pop);
        $crate::forward_collection_pop!([$($parameters)*] $wrapper => $inner, ($receiver => $access), PopFront, pop_front);

        impl<$($parameters)*> $crate::collections::Clear for $wrapper where $inner: $crate::collections::Clear {
            fn clear(&mut self) { $crate::collections::Clear::clear(&mut *{ let $receiver = self; $access }) }
        }

        impl<$($parameters)*, T> $crate::collections::Reserve<T> for $wrapper where $inner: $crate::collections::Reserve<T> {
            type Error = <$inner as $crate::collections::Reserve<T>>::Error;
            fn reserve(&mut self, additional: usize) { $crate::collections::Reserve::reserve(&mut *{ let $receiver = self; $access }, additional) }
            fn reserve_exact(&mut self, additional: usize) { $crate::collections::Reserve::reserve_exact(&mut *{ let $receiver = self; $access }, additional) }
            fn try_reserve(&mut self, additional: usize) -> Result<(), Self::Error> {
                $crate::collections::Reserve::try_reserve(&mut *{ let $receiver = self; $access }, additional)
            }
            fn try_reserve_exact(&mut self, additional: usize) -> Result<(), Self::Error> {
                $crate::collections::Reserve::try_reserve_exact(&mut *{ let $receiver = self; $access }, additional)
            }
        }

        impl<$($parameters)*, T> $crate::collections::Shrink<T> for $wrapper where $inner: $crate::collections::Shrink<T> {
            fn shrink_to_fit(&mut self) { $crate::collections::Shrink::shrink_to_fit(&mut *{ let $receiver = self; $access }) }
            fn shrink_to(&mut self, minimum: usize) { $crate::collections::Shrink::shrink_to(&mut *{ let $receiver = self; $access }, minimum) }
        }

        impl<$($parameters)*, T> $crate::collections::Truncate<T> for $wrapper where $inner: $crate::collections::Truncate<T> {
            fn truncate(&mut self, len: usize) { $crate::collections::Truncate::truncate(&mut *{ let $receiver = self; $access }, len) }
        }

        impl<$($parameters)*, T> $crate::collections::RetainMut<T> for $wrapper where $inner: $crate::collections::RetainMut<T> {
            fn retain_mut<Predicate: FnMut(&mut T) -> bool>(&mut self, f: Predicate) {
                $crate::collections::RetainMut::retain_mut(&mut *{ let $receiver = self; $access }, f)
            }
        }

        impl<$($parameters)*, K, V> $crate::collections::Insert<K, V> for $wrapper where $inner: $crate::collections::Insert<K, V> {
            fn insert(&mut self, key: K, value: V) -> Option<V> {
                $crate::collections::Insert::insert(&mut *{ let $receiver = self; $access }, key, value)
            }
        }

        impl<$($parameters)*, Idx> $crate::collections::Remove<Idx> for $wrapper where $inner: $crate::collections::Remove<Idx> {
            type Output = <$inner as $crate::collections::Remove<Idx>>::Output;
            fn remove(&mut self, index: Idx) -> Option<Self::Output> {
                $crate::collections::Remove::remove(&mut *{ let $receiver = self; $access }, index)
            }
        }

        impl<$($parameters)*> $crate::collections::CollectionPushStableKey for $wrapper where $inner: $crate::collections::CollectionPushStableKey {}
        impl<$($parameters)*> $crate::collections::CollectionPopStableKey for $wrapper where $inner: $crate::collections::CollectionPopStableKey {}
        impl<$($parameters)*> $crate::collections::CollectionInsertStableKey for $wrapper where $inner: $crate::collections::CollectionInsertStableKey {}
        impl<$($parameters)*> $crate::collections::CollectionRemoveStableKey for $wrapper where $inner: $crate::collections::CollectionRemoveStableKey {}
        impl<$($parameters)*> $crate::collections::CollectionGetMutStableKey for $wrapper where $inner: $crate::collections::CollectionGetMutStableKey {}

    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! forward_collection_push {
    ([$($parameters:tt)*] $wrapper:ty => $inner:ty, ($receiver:ident => $access:expr), $trait:ident, $method:ident, $dup_method:ident, $try_trait:ident, $try_method:ident) => {
        impl<$($parameters)*, T> $crate::collections::$trait<T> for $wrapper where $inner: $crate::collections::$trait<T> {
            type Output = <$inner as $crate::collections::$trait<T>>::Output;
            fn $method(&mut self, value: T) -> Self::Output {
                $crate::collections::$trait::$method(&mut *{ let $receiver = self; $access }, value)
            }
            fn $dup_method(&mut self, copy: T) -> Self::Output {
                $crate::collections::$trait::$dup_method(&mut *{ let $receiver = self; $access }, copy)
            }
        }

        impl<$($parameters)*, T> $crate::collections::$try_trait<T> for $wrapper where $inner: $crate::collections::$try_trait<T> {
            type Error = <$inner as $crate::collections::$try_trait<T>>::Error;
            fn $try_method(&mut self, value: T) -> Result<Self::Output, Self::Error> {
                $crate::collections::$try_trait::$try_method(&mut *{ let $receiver = self; $access }, value)
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! forward_collection_pop {
    ([$($parameters:tt)*] $wrapper:ty => $inner:ty, ($receiver:ident => $access:expr), $trait:ident, $method:ident) => {
        impl<$($parameters)*, T> $crate::collections::$trait<T> for $wrapper where $inner: $crate::collections::$trait<T> {
            fn $method(&mut self) -> Option<T> {
                $crate::collections::$trait::$method(&mut *{ let $receiver = self; $access })
            }
        }
    };
}

forward_collection_read!([G: Deref<Target = Option<C>>, C] DoubleDerefOption<G, C> => C, Deref::deref);
forward_collection_write!([G: DerefMut<Target = Option<C>>, C] DoubleDerefOption<G, C> => C, (guard => DerefMut::deref_mut(guard)));

#[cfg(feature = "std")]
mod guarded;
