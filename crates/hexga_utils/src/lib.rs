//! Stuff inside this crate need to be moved somewhere else/other subcrate...
#![allow(unused_imports)]
use hexga_core::prelude::*;
use std::marker::PhantomData;
use std::ops::*;

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer, ser::SerializeSeq};

pub mod non_empty_stack;
pub mod non_empty_vec;
pub mod non_empty_vec_deque;
mod non_empty_update;
pub mod non_empty_policy;
mod restart;
pub use restart::Restart;
// pub mod asset;
pub mod control;
pub mod button;
pub use hexga_core::byte_str;
pub mod dirty;
pub mod evolution;
pub use hexga_core::intern;
pub mod lazy;
pub mod focus;
//pub mod interned_map;
//pub mod owned_slice;
//pub mod factorized;

// TODO : impl common hexga trait on these:
pub mod stable_map;
pub mod stable_set;
//pub mod string_interned;

use prelude::*;
pub mod prelude {
    pub use super::non_empty_stack::prelude::*;
    pub use super::non_empty_vec::prelude::*;
    pub use super::non_empty_vec_deque::prelude::*;
    // pub use super::asset::*;
    pub use super::control::prelude::*;
    pub use super::button::prelude::*;
    pub use super::dirty::prelude::*;
    pub use super::evolution::prelude::*;
    pub use super::intern::prelude::*;
    pub use super::lazy::prelude::*;
    pub use super::focus::prelude::*;
    //pub use super::interned_map::prelude;
}

pub mod traits {
    pub use super::Restart;
    pub use super::control::traits::*;
    pub use super::button::traits::*;
    pub use super::dirty::traits::*;
    pub use super::evolution::traits::*;
    pub use super::intern::traits::*;
    pub use super::lazy::traits::*;
}
