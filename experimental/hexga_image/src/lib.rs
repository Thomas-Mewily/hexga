//! ## Definitions
//!
//! - [`Rgba`] and [`Hsla`] using [`float`] precision.
//! - [`Image`] for storing and loading images.
//!   (A `hexga_spatial` grid with the memory layout, the formatting and the encoding of an image: it supports additional formats when saving.)
//!
//! ### Advanced Types
//!
//! For finer control over precision, each color type also provides a more generic base form:
//!
//! - [`Rgba`] and [`Hsla`] are type aliases for [`RgbaOf<float>`] and [`HslaOf<float>`], respectively.
//!
//! Likewise, image types are built on a generic base:
//!
//! - [`Image`] is an alias for [`ImageOf<RgbaU8>`] or [`ImageBaseOf<RgbaU8, int>`].

#![allow(unused_mut)]
#![allow(unused_variables)]
#![allow(dead_code)]
#![allow(unused_imports)]
//#![feature(formatting_options)] // For image, to display aligned value they need to be fomatted in a temporary formatter

use std::{
    io::Write,
    marker::PhantomData,
    ops::{Deref, DerefMut, Index, IndexMut, Range},
};

use hexga_core::{cfg::*, prelude::*};
use hexga_encoding::prelude::*;
use hexga_spatial::grid::*;
use hexga_spatial::prelude::*;
use hexga_math::prelude::*;

#[allow(unused_imports)]
#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Visitor, ser::SerializeStruct};

use std::ops::*;

pub mod image;
use image::*;
pub mod color;
pub mod animation;

use prelude::*;
pub mod prelude {
    pub use super::color::prelude::*;
    pub use super::image::prelude::*;
    pub use super::animation::prelude::*;
    pub use super::traits::*;
}

pub mod traits {
    pub use super::color::traits::*;
    pub use super::image::traits::*;
    pub use super::animation::traits::*;
}
