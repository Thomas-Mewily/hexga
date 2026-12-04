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
        P: SpatialScalar;
}

/// The [`SpatialIndex`] of [`SpatialLinear`]: the slots in use.
#[derive(Clone, Default, PartialEq, Eq, Hash, Debug)]
pub struct LinearIndex {
    used: Vec<bool>,
}

impl<P, const N: usize> SpatialIndex<P, N> for LinearIndex {
    fn insert(&mut self, slot: usize, _: Rectangle<P, N>) {
        if slot >= self.used.len() {
            self.used.resize(slot + 1, false);
        }
        self.used[slot] = true;
    }
    fn remove(&mut self, slot: usize, _: Rectangle<P, N>) {
        if let Some(used) = self.used.get_mut(slot) {
            *used = false;
        }
    }
    fn moved(&mut self, _: usize, _: Rectangle<P, N>, _: Rectangle<P, N>) {}
    fn clear(&mut self) {
        self.used.clear();
    }
    fn query(&self, _: Rectangle<P, N>, candidate: &mut dyn FnMut(usize)) {
        for (slot, _) in self.used.iter().enumerate().filter(|(_, used)| **used) {
            candidate(slot);
        }
    }
}
