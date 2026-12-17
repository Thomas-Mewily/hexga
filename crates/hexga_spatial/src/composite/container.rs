//! The containers a [`SpatialLayersOf`] can be made of.
use super::*;
use hexga_generational::{gen_map::GenMapOf, gen_seq::{Entry, GenSeq}, gen_seq_dense::GenSeqDense, gen_set::GenSetOf};
use std::collections::{BTreeMap, VecDeque};

/// A container of layers, each one with a key: what a [`SpatialLayersOf`] is made of.
///
/// | Container                                          | Key of a layer   |
/// |----------------------------------------------------|------------------|
/// | [`Vec`], array, [`VecDeque`], `Box<[S]>`           | its index        |
/// | [`GenVec`], [`GenSeqDense`]                        | its id           |
/// | [`HashMap`], [`BTreeMap`] (the key is a [`SpatialKey`]) | its key     |
/// | [`GenHashMap`](hexga_generational::gen_map::GenHashMap) | its id      |
/// | [`GenHashSet`](hexga_generational::gen_set::GenHashSet) | its id, read only: the value of a set can't change |
///
/// A `HashSet` has no small key for its values: use a set with ids.
pub trait SpatialContainer {
    type Key: SpatialKey;
    type Layer;

    fn get_layer(&self, key: Self::Key) -> Option<&Self::Layer>;
    /// Every layer, in the order of the container.
    fn iter_layers(&self) -> impl Iterator<Item = (Self::Key, &Self::Layer)>;
}
pub trait SpatialContainerMut: SpatialContainer {
    fn get_layer_mut(&mut self, key: Self::Key) -> Option<&mut Self::Layer>;
    fn iter_layers_mut(&mut self) -> impl Iterator<Item = (Self::Key, &mut Self::Layer)>;
}
pub trait SpatialIntoLayers: SpatialContainer {
    type IntoLayers: Iterator<Item = (Self::Key, Self::Layer)>;
    fn into_iter_layers(self) -> Self::IntoLayers;
}

macro_rules! impl_sequence {
    ([$($param:tt)*] $container:ty) => {
        impl<$($param)*> SpatialContainer for $container {
            type Key = usize;
            type Layer = S;
            fn get_layer(&self, key: usize) -> Option<&S> {
                self.get(key)
            }
            fn iter_layers(&self) -> impl Iterator<Item = (usize, &S)> {
                self.iter().enumerate()
            }
        }
        impl<$($param)*> SpatialContainerMut for $container {
            fn get_layer_mut(&mut self, key: usize) -> Option<&mut S> {
                self.get_mut(key)
            }
            fn iter_layers_mut(&mut self) -> impl Iterator<Item = (usize, &mut S)> {
                self.iter_mut().enumerate()
            }
        }
        impl<$($param)*> SpatialIntoLayers for $container {
            type IntoLayers = std::iter::Enumerate<<Self as IntoIterator>::IntoIter>;
            fn into_iter_layers(self) -> Self::IntoLayers {
                self.into_iter().enumerate()
            }
        }
    };
}
impl_sequence!([S] Vec<S>);
impl_sequence!([S] VecDeque<S>);
impl_sequence!([S] Box<[S]>);
impl_sequence!([S, const LAYERS: usize] [S; LAYERS]);

macro_rules! impl_map {
    ([$($param:tt)*] $container:ty, where $($bound:tt)*) => {
        impl<$($param)*> SpatialContainer for $container where $($bound)* {
            type Key = Q;
            type Layer = S;
            fn get_layer(&self, key: Q) -> Option<&S> {
                self.get(&key)
            }
            fn iter_layers(&self) -> impl Iterator<Item = (Q, &S)> {
                self.iter().map(|(key, layer)| (*key, layer))
            }
        }
        impl<$($param)*> SpatialContainerMut for $container where $($bound)* {
            fn get_layer_mut(&mut self, key: Q) -> Option<&mut S> {
                self.get_mut(&key)
            }
            fn iter_layers_mut(&mut self) -> impl Iterator<Item = (Q, &mut S)> {
                self.iter_mut().map(|(key, layer)| (*key, layer))
            }
        }
        impl<$($param)*> SpatialIntoLayers for $container where $($bound)* {
            type IntoLayers = <Self as IntoIterator>::IntoIter;
            fn into_iter_layers(self) -> Self::IntoLayers {
                self.into_iter()
            }
        }
    };
}
impl_map!([Q, S, Hasher] HashMap<Q, S, Hasher>, where Q: SpatialKey, Hasher: std::hash::BuildHasher);
impl_map!([Q, S] BTreeMap<Q, S>, where Q: SpatialKey + Ord);

macro_rules! impl_gen {
    ([$($param:tt)*] $container:ty, where $($bound:tt)*) => {
        impl<$($param)*> SpatialContainer for $container where $($bound)* {
            type Key = GenIDOf<S, Gen>;
            type Layer = S;
            fn get_layer(&self, key: Self::Key) -> Option<&S> {
                GenStorage::get_value(self, key)
            }
            fn iter_layers(&self) -> impl Iterator<Item = (Self::Key, &S)> {
                GenStorage::iter(self)
            }
        }
        impl<$($param)*> SpatialContainerMut for $container where $($bound)* {
            fn get_layer_mut(&mut self, key: Self::Key) -> Option<&mut S> {
                GenStorage::get_value_mut(self, key)
            }
            fn iter_layers_mut(&mut self) -> impl Iterator<Item = (Self::Key, &mut S)> {
                GenStorage::iter_mut(self)
            }
        }
        impl<$($param)*> SpatialIntoLayers for $container where $($bound)* {
            type IntoLayers = <Self as IntoIterator>::IntoIter;
            fn into_iter_layers(self) -> Self::IntoLayers {
                self.into_iter()
            }
        }
    };
}
impl_gen!(
    [S, Gen, C] GenSeq<S, Gen, C>,
    where
        Gen: GenerationalIndex,
        C: AsRef<[Entry<S, Gen>]> + AsMut<[Entry<S, Gen>]> + Default + Clear + Push<Entry<S, Gen>> + IntoIterator<Item = Entry<S, Gen>>
);
impl_gen!([S, Gen] GenSeqDense<S, Gen>, where Gen: GenerationalIndex);

/// By id: the id of a layer is small and stays valid when the map changes, its key can be anything.
impl<Q, S, Gen, Lookup> SpatialContainer for GenMapOf<Q, S, Gen, Lookup>
where
    Q: Clone,
    Gen: GenerationalIndex,
{
    type Key = GenIDOf<S, Gen>;
    type Layer = S;
    fn get_layer(&self, key: Self::Key) -> Option<&S> {
        Get::get(self, key)
    }
    fn iter_layers(&self) -> impl Iterator<Item = (Self::Key, &S)> {
        self.iter().map(|(id, _, layer)| (id, layer))
    }
}
impl<Q, S, Gen, Lookup> SpatialContainerMut for GenMapOf<Q, S, Gen, Lookup>
where
    Q: Clone,
    Gen: GenerationalIndex,
{
    fn get_layer_mut(&mut self, key: Self::Key) -> Option<&mut S> {
        GetMut::get_mut(self, key)
    }
    fn iter_layers_mut(&mut self) -> impl Iterator<Item = (Self::Key, &mut S)> {
        self.iter_mut().map(|(id, _, layer)| (id, layer))
    }
}
impl<Q, S, Gen, Lookup> SpatialIntoLayers for GenMapOf<Q, S, Gen, Lookup>
where
    Q: Clone,
    Gen: GenerationalIndex,
{
    type IntoLayers = std::iter::Map<<Self as IntoIterator>::IntoIter, fn((GenIDOf<S, Gen>, Q, S)) -> (GenIDOf<S, Gen>, S)>;
    fn into_iter_layers(self) -> Self::IntoLayers {
        self.into_iter().map(|(id, _, layer)| (id, layer))
    }
}

/// Read only: the value of a set can't change.
impl<S, Gen, Lookup> SpatialContainer for GenSetOf<S, Gen, Lookup>
where
    S: Clone,
    Gen: GenerationalIndex,
{
    type Key = GenIDOf<S, Gen>;
    type Layer = S;
    fn get_layer(&self, key: Self::Key) -> Option<&S> {
        Get::get(self, key)
    }
    fn iter_layers(&self) -> impl Iterator<Item = (Self::Key, &S)> {
        self.iter()
    }
}
