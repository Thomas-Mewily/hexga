//! How a spatial finds the entities in a rectangle: a [`SpatialAcceleration`] marker, with its [`SpatialIndex`].
//!
//! - [`SpatialAccelerationDefault`]: the one used when none is chosen, good in most cases (which one is hidden).
//! - [`SpatialLinear`]: no acceleration, every query checks every entity: the worst one, only a reference for tests and comparisons.
//! - [`SpatialHashGrid`]: cells of a fixed size, for entities about the size of a cell or smaller. Also
//!   [`SpatialHashGridRuntime`] (a size chosen at runtime) and [`SpatialHashGridAdaptive`] (a size adapting to the entities).
//! - [`SpatialTreeBi`]: boxes split in 2 on every axis (an orthtree: a quadtree in 2D, an octree in 3D...), for entities of very different sizes.
//! - [`SpatialTreeR`]: an R-tree, a balanced tree of bounding boxes following the entities, for entities of any size spread unevenly.
//! - [`SpatialTreeKD`]: a k-d tree, balanced, 2 children per box in any dimension, for many entities that mostly stay in place.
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

mod tree_kd;
pub use tree_kd::*;

mod adaptive;
pub use adaptive::*;

/// Chooses how a [`SpatialOf`] finds the entities in a rectangle: a zero sized marker, with its [`SpatialIndex`].
///
/// The index only knows the entities by their slot in the storage and their rectangle in the index. A query
/// ([`SpatialIndexQuery`]) can give too many candidates, and the same one many times: the [`SpatialOf`] removes the
/// duplicates and checks the overlap.
pub trait SpatialAcceleration {
    type Index<P, const N: usize>: SpatialIndex<usize, P, N>
    where
        P: Number;
}
