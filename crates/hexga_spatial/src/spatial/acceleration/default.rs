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
        P: Number;
}

/// The [`SpatialIndex`] of [`SpatialAccelerationDefault`]: opaque.
pub struct SpatialIndexDefault<P: Number, const N: usize>(<Inner as SpatialAcceleration>::Index<P, N>);

impl<P: Number, const N: usize> Default for SpatialIndexDefault<P, N> {
    fn default() -> Self {
        Self(Default::default())
    }
}
impl<P: Number, const N: usize> Clone for SpatialIndexDefault<P, N> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<P: Number, const N: usize> fmt::Debug for SpatialIndexDefault<P, N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SpatialIndexDefault")
    }
}

impl<P: Number, const N: usize> SpatialIndexInsert<usize, P, N> for SpatialIndexDefault<P, N> {
    fn insert<H>(&mut self, slot: usize, rect: H)
    where
        H: GetRectangle<P, N>,
    {
        self.0.insert(slot, rect);
    }
}
impl<P: Number, const N: usize> SpatialIndexRemove<usize, P, N> for SpatialIndexDefault<P, N> {
    fn remove<H>(&mut self, slot: usize, rect: H)
    where
        H: GetRectangle<P, N>,
    {
        self.0.remove(slot, rect);
    }
}
impl<P: Number, const N: usize> SpatialIndexMove<usize, P, N> for SpatialIndexDefault<P, N> {
    fn move_to<H>(&mut self, slot: usize, old: H, new: H)
    where
        H: GetRectangle<P, N>,
    {
        self.0.move_to(slot, old, new);
    }
}
impl<P: Number, const N: usize> Clear for SpatialIndexDefault<P, N> {
    fn clear(&mut self) {
        self.0.clear();
    }
}
impl<P: Number, const N: usize> SpatialIndexQuery<usize, P, N> for SpatialIndexDefault<P, N> {
    fn query_intersect_rect_non_determinist<'a>(&'a self, rect: Rectangle<P, N>) -> impl Iterator<Item = usize> + 'a {
        self.0.query_intersect_rect_non_determinist(rect)
    }
}
