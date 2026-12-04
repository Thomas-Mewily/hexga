//! [`SpatialAccelerationDefault`]: the acceleration used when none is chosen.
use super::*;

/// The acceleration behind [`SpatialAccelerationDefault`]: an implementation detail, it can change.
type Inner = SpatialTreeR;

/// The acceleration of a [`SpatialOf`] when none is chosen: good in most cases.
///
/// Which one it uses is an implementation detail, hidden behind [`SpatialIndexDefault`]: it can change in any
/// version. Choose one explicitly ([`SpatialHashGrid`], [`SpatialTreeBi`], [`SpatialTreeR`]...) to rely on its
/// behavior or to inspect its structure.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialAccelerationDefault;

impl SpatialAcceleration for SpatialAccelerationDefault {
    type Index<P, const N: usize>
        = SpatialIndexDefault<P, N>
    where
        P: SpatialScalar;
}

/// The [`SpatialIndex`] of [`SpatialAccelerationDefault`]: opaque.
pub struct SpatialIndexDefault<P: SpatialScalar, const N: usize>(<Inner as SpatialAcceleration>::Index<P, N>);

impl<P: SpatialScalar, const N: usize> Default for SpatialIndexDefault<P, N> {
    fn default() -> Self {
        Self(Default::default())
    }
}
impl<P: SpatialScalar, const N: usize> Clone for SpatialIndexDefault<P, N> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<P: SpatialScalar, const N: usize> fmt::Debug for SpatialIndexDefault<P, N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SpatialIndexDefault")
    }
}

impl<P: SpatialScalar, const N: usize> SpatialIndex<P, N> for SpatialIndexDefault<P, N> {
    fn insert(&mut self, slot: usize, rect: Rectangle<P, N>) {
        self.0.insert(slot, rect);
    }
    fn remove(&mut self, slot: usize, rect: Rectangle<P, N>) {
        self.0.remove(slot, rect);
    }
    fn moved(&mut self, slot: usize, old: Rectangle<P, N>, new: Rectangle<P, N>) {
        self.0.moved(slot, old, new);
    }
    fn clear(&mut self) {
        self.0.clear();
    }
    fn query(&self, rect: Rectangle<P, N>, candidate: &mut dyn FnMut(usize)) {
        self.0.query(rect, candidate);
    }
}
