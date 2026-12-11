//! The common implementations of [`RectAllocator`](crate::RectAllocator): what most users need, ready to use.
//!
//! - [`GuillotineAllocator`]: for rectangles of different sizes. Adapted from [guillotiere](https://github.com/nical/guillotiere).
//! - [`ShelfAllocator`]: for rectangles of similar heights.
//! - [`Packers`]: several of them, when one is not enough.
use super::*;

mod guillotine;
pub use guillotine::*;

mod shelf;
pub use shelf::*;

mod packers;
pub use packers::*;
