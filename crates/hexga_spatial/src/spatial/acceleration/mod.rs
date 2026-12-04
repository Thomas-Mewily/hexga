//! How a spatial finds the entities in a rectangle: a [`SpatialAcceleration`] marker, with its [`SpatialIndex`].
//!
//! - [`SpatialAccelerationDefault`]: the one used when none is chosen, good in most cases (which one is hidden).
//! - [`SpatialLinear`]: no acceleration, every query checks every entity: the worst one, only a reference for tests and comparisons.
//! - [`SpatialHashGrid`]: cells of a fixed size, for entities about the size of a cell or smaller. Also
//!   [`SpatialHashGridRuntime`] (a size chosen at runtime) and [`SpatialHashGridAdaptive`] (a size adapting to the entities).
//! - [`SpatialTreeBi`]: boxes split in 2 on every axis (an orthtree: a quadtree in 2D, an octree in 3D...), for entities of very different sizes.
//! - [`SpatialTreeR`]: an R-tree, a balanced tree of bounding boxes following the entities, for entities of any size spread unevenly.
//! - [`SpatialAdaptive`]: chooses itself between an adaptive hash grid, a [`SpatialTreeBi`] and a [`SpatialTreeR`].
use super::*;

mod default;
pub use default::*;

mod linear;
pub use linear::*;

mod hash_grid;
pub use hash_grid::*;

mod tree_bi;
pub use tree_bi::*;

mod tree_r;
pub use tree_r::*;

mod adaptive;
pub use adaptive::*;

/// Chooses how a [`SpatialOf`] finds the entities in a rectangle: a zero sized marker, with its [`SpatialIndex`].
pub trait SpatialAcceleration {
    type Index<P, const N: usize>: SpatialIndex<P, N>
    where
        P: SpatialScalar;
}

/// The acceleration structure of a [`SpatialOf`]. It only knows the entities by their slot in the [`GenVec`] and their rectangle.
///
/// [`SpatialIndex::query`] can give too many candidates, and the same one many times:
/// the [`SpatialOf`] removes the duplicates and checks the overlap.
pub trait SpatialIndex<P, const N: usize>: Default + Clone {
    fn insert(&mut self, slot: usize, rect: Rectangle<P, N>);
    /// `rect` is the rectangle of the entity: the one given when inserting or moving it.
    fn remove(&mut self, slot: usize, rect: Rectangle<P, N>);
    /// The entity moved (or was resized) from `old` to `new`.
    fn moved(&mut self, slot: usize, old: Rectangle<P, N>, new: Rectangle<P, N>) {
        self.remove(slot, old);
        self.insert(slot, new);
    }
    fn clear(&mut self);
    /// Gives the slot of every entity that can overlap `rect` (touching it included).
    fn query(&self, rect: Rectangle<P, N>, candidate: &mut dyn FnMut(usize));
}
