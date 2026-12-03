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
use rayon::prelude::*;
use hexga_generational::{gen_id::GenID, gen_seq::GenVec};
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

//mod ispatial_v2;

pub mod grid;
pub use grid::*;

pub mod infinite_grid;
pub use infinite_grid::*;

pub mod spatial;
pub use spatial::*;

//pub mod experimental_grid;

use crate::prelude::*;
pub mod prelude {
    pub use super::grid::prelude::*;
    pub use super::infinite_grid::prelude::*;
    pub use super::ispatial::{SpatialEntry, SpatialEntryMut, SpatialEntryRef};
    pub use super::spatial::prelude::*;
    pub use super::traits::*;
}

pub mod traits {
    pub use super::grid::traits::*;
    pub use super::infinite_grid::traits::*;
    pub use super::ispatial::{ISpatial, ISpatialKey, ISpatialMut, ISpatialRef};
    pub use super::spatial::traits::*;
}
