//! [`SpatialLinear`]: no acceleration.
use super::*;

/// No acceleration: every query checks every entity, `O(n)`. The worst acceleration possible: only a reference to
/// check or compare the other ones against, never a good choice for real use (even for a few entities, prefer
/// [`SpatialAccelerationDefault`]).
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialLinear;

impl SpatialAcceleration for SpatialLinear {
    type Index<P, const N: usize>
        = LinearIndex
    where
        P: Number;
}

/// The [`SpatialIndex`] of [`SpatialLinear`]: the slots in use.
#[derive(Clone, Default, PartialEq, Eq, Hash, Debug)]
pub struct LinearIndex {
    used: Vec<bool>,
}

impl<P: Number, const N: usize> SpatialIndexInsert<usize, P, N> for LinearIndex {
    fn insert<H>(&mut self, slot: usize, _: H)
    where
        H: GetRectangle<P, N>,
    {
        if slot >= self.used.len() {
            self.used.resize(slot + 1, false);
        }
        self.used[slot] = true;
    }
}
impl<P: Number, const N: usize> SpatialIndexRemove<usize, P, N> for LinearIndex {
    fn remove<H>(&mut self, slot: usize, _: H)
    where
        H: GetRectangle<P, N>,
    {
        if let Some(used) = self.used.get_mut(slot) {
            *used = false;
        }
    }
}
impl<P: Number, const N: usize> SpatialIndexMove<usize, P, N> for LinearIndex {
    fn move_to<H>(&mut self, _: usize, _: H, _: H)
    where
        H: GetRectangle<P, N>,
    {
    }
}
impl Clear for LinearIndex {
    fn clear(&mut self) {
        self.used.clear();
    }
}
impl<P: Number, const N: usize> SpatialIndexQuery<usize, P, N> for LinearIndex {
    fn query_intersect_rect_non_determinist<'a>(&'a self, _: Rectangle<P, N>) -> impl Iterator<Item = usize> + 'a {
        self.used.iter().enumerate().filter(|(_, used)| **used).map(|(slot, _)| slot)
    }
}
