#![doc = include_str!("../README.md")]
#![allow(unused)]
#![allow(dead_code)]

use hexga_bit_flags::bit_index;
use hexga_core::prelude::*;
use hexga_event::prelude::*;
use hexga_image::prelude::*;
use hexga_math::prelude::*;
use hexga_utils::prelude::*;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize, Serializer};
use std::collections::HashSet;
use std::fmt::Debug;
use std::ops::*;
use std::path::PathBuf;

pub mod app;
pub mod input;
pub mod window;

use prelude::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{app::prelude::*, input::prelude::*, window::prelude::*};
}

pub mod traits {
    pub use super::input::traits::*;
    pub use super::window::traits::*;
}
