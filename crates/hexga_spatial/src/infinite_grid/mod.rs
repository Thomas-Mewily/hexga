//! [`InfiniteGridOf`]: a grid without bounds, with a customizable storage ([`InfiniteStorage`]).
use super::*;

mod storage;
pub use storage::*;

mod infinite_grid;
pub use infinite_grid::*;

mod chunk;
pub use chunk::*;

mod hash_map;
pub use hash_map::*;

mod origin;
pub use origin::*;

mod ispatial;
pub use ispatial::{InfiniteGridNearestCells, InfiniteGridNearestCellsMut, InfiniteGridView, InfiniteGridViewMut};

pub mod prelude {
    pub use super::chunk::InfiniteStorageChunk;
    pub use super::hash_map::InfiniteStorageHashMap;
    pub use super::infinite_grid::{InfiniteGrid, InfiniteGrid1, InfiniteGrid2, InfiniteGrid3, InfiniteGrid4, InfiniteGridOf};
    pub use super::origin::InfiniteStorageSpanningFromOrigin;
}

pub mod traits {
    pub use super::storage::{InfiniteStorage, InfiniteStore, InfiniteStoreMut, InfiniteStoreRef};
}

#[cfg(test)]
mod tests;
