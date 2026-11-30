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
use std::cmp::Ordering;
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

pub mod grid;
pub use grid::*;

//pub mod experimental_grid;

use crate::prelude::*;
pub mod prelude {
    pub use super::grid::prelude::*;
    pub use super::traits::*;
}

pub mod traits {
    pub use super::grid::traits::*;
}
