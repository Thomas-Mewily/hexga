#![doc = include_str!("../README.md")]
#![allow(unused_imports)]

use hexga_core::cfg::*;
use hexga_core::prelude::*;
use hexga_math::prelude::*;
use hexga_math::bijection::prelude::*;
use hexga_math::*;
use hexga_encoding::prelude::*;
use hexga_encoding::cfg::*;
use hexga_encoding::{DeducedExtension, MediaType};
#[cfg(feature = "rayon")]
use rayon::prelude::*;
use hexga_generational::{
    gen_id::{GenID, GenIDOf, Generation, GenerationalIndex},
    gen_seq::{GenVec, GenVecOf},
    storage::{GenDisjointMut, GenStorage},
};
use std::borrow::BorrowMut;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::iter::{ExactSizeIterator, FusedIterator};
use std::marker::PhantomData;
use std::ops::*;
use std::{
    fmt,
    num::{Saturating, Wrapping},
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Visitor, ser::SerializeStruct};

mod utils;
use utils::*;

mod ispatial;
pub use ispatial::*;

pub mod grid;
pub use grid::*;

pub mod infinite_grid;
pub use infinite_grid::*;

pub mod spatial;
pub use spatial::*;

pub mod composite;
pub use composite::*;

//pub mod experimental_grid;

use crate::prelude::*;
pub mod prelude {
    pub use super::composite::prelude::*;
    pub use super::grid::prelude::*;
    pub use super::infinite_grid::prelude::*;
    pub use super::ispatial::prelude::*;
    pub use super::spatial::prelude::*;
    pub use super::traits::*;
}

pub mod traits {
    pub use super::composite::traits::*;
    pub use super::grid::traits::*;
    pub use super::infinite_grid::traits::*;
    pub use super::ispatial::traits::*;
    pub use super::spatial::traits::*;
}
