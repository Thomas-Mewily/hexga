//! Rotation types for Euclidean geometry.
//!
//! HexGa prefers [`Rotor`] for rotations because it uses the same plane-based API
//! from 2D through 8D. Two directions and an angle describe the rotation
//! directly, which makes the geometry easier to reason about.
//! [`Rotor2`] and [`Rotor3`] are aliases for the 2D and 3D layouts of [`Rotor`].
//! [`Quaternion`] supports 3D rotations and quaternion-based APIs.
//!
//! The [ultraviolet rotor documentation] introduced HexGa's author to rotors
//! and gives a clear explanation of the geometric algebra behind them.
//!
//! [ultraviolet rotor documentation]: https://docs.rs/ultraviolet/latest/ultraviolet/rotor/index.html

use super::*;

mod interpolation;
pub mod quaternion;
pub mod rotor;

pub use prelude::*;

pub mod prelude {
    pub use super::{
        quaternion::Quaternion,
        rotor::{BiVector2, BiVector3, Rotor, Rotor2, Rotor3, RotorDimension},
    };
}

pub mod traits {
    pub use super::{interpolation::LerpNormized, rotor::RotorLayout};
}
