#![doc = include_str!("../README.md")]
#![allow(unused)]
#![allow(dead_code)]

use hexga_bit_flags::bit_index;
use hexga_core::prelude::*;
use hexga_math::prelude::*;
use hexga_utils::prelude::*;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize, Serializer};
use std::any::Any;
use std::collections::HashSet;
use std::fmt::Debug;
use std::marker::PhantomData;
use std::ops::*;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, LazyLock};

#[cfg(target_os = "android")]
pub mod android;
pub mod app;
mod crash;
pub mod input;
pub mod log;
pub mod monitor;
pub mod window;
pub mod utils;

use prelude::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{app::prelude::*, input::prelude::*, log::prelude::*, monitor::prelude::*, window::prelude::*, utils::prelude::*};
}

pub mod traits {
    pub use super::{app::traits::*,input::traits::*,monitor::traits::*,window::traits::*,utils::traits::*};
}
