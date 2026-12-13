#![doc = include_str!("../README.md")]
//!
//! All the easing functions can be stored as fn pointers:
//!
//! ```
//! use hexga_easing::*;
//! let easing: fn(f32) -> f32 = cubic_in;
//! assert_eq!(easing(1.0), 1.0);
//! ```
mod easing;
pub use easing::*;

mod tween;
pub use tween::*;

mod animation;
pub use animation::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{Easing, Spring, Tween};
}

pub mod traits {
    pub use super::{Ease, IAnimation, ITween};
    pub use hexga_time::{Finishable, UpdateDt, Update};
    pub use hexga_utils::Restart;
    pub use hexga_number::{EvalWithCoef, Lerp};
}
