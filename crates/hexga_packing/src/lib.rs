#![doc = include_str!("../README.md")]
use hexga_core::allocation::{AllocFromLayout, DeallocFromLayout};
use hexga_math::prelude::*;


mod allocator;
pub use allocator::*;

mod pages;
pub use pages::*;

// The common implementations of [`RectAllocator`], ready to use.
mod common;
pub use common::*;

mod named_rectangle_packer;
pub use named_rectangle_packer::*;

#[cfg(test)]
mod tests;

pub mod prelude {
    pub use super::{NamedRectanglePacker, PackID, Packed};
    pub use super::traits::*;
}

pub mod traits {
    pub use super::{Pages, RectAllocator};
    // What a `RectAllocator` is used with: it has no method of its own.
    pub use hexga_core::allocation::{AllocFromLayout, DeallocFromLayout};
}
