#![doc = include_str!("../README.md")]
use std::ops::{Index, IndexMut};

mod array;
pub use array::*;

mod extension;
pub use extension::*;

pub mod prelude {
    pub use super::traits::*;
}

pub mod traits {
    pub use super::{array::*, extension::*};
}
