#![no_std]
#![doc = include_str!("../README.md")]

mod identity;
pub use identity::{Identity, identity};

mod double_deref;
pub use double_deref::*;

pub mod scope;
pub use scope::*;

mod on_wasm;

mod enable;
pub use enable::*;

pub type Never = !;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{Never, Identity, identity, on_wasm};
}

pub mod traits {
    pub use super::{Enable, EnableExt, SetEnable, SetEnableExt};
    pub use super::scope::traits::*;
}
mod zst;

