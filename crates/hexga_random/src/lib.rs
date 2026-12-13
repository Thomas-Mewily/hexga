//! Random generators, implementing the random traits of `hexga_core` ([`RandomSource`], [`RandomSeed`]): every
//! random method ([`RandomExt::random`], [`RandomExt::random_inside`]...) works with them.
//!
//! - [`RngDummy64`]: tiny and fast, but a poor quality. For tests, examples and visual noise only.
//! - `Rng` (with the `std` feature, on by default): a [`RngDummy64`] for each thread, used without keeping it.
//!
//! ```rust
//! use hexga_core::prelude::*;
//! use hexga_random::RngDummy64;
//!
//! let mut rng = RngDummy64::from_seed(42);
//! let x: f32 = rng.random();
//! let die = rng.random_inside(&(1..=6));
//! assert!((0. ..1.).contains(&x) && (1..=6).contains(&die));
//! // The same seed: the same values.
//! assert_eq!(RngDummy64::from_seed(42).random::<u64>(), RngDummy64::from_seed(42).random::<u64>());
//! ```
#![no_std]

pub use hexga_core::random::{Random, RandomExt, RandomInside, RandomSeed, RandomSource};

mod rng_dummy64;
pub use rng_dummy64::RngDummy64;

#[cfg(feature = "std")]
extern crate std;
#[cfg(feature = "std")]
mod rng;
#[cfg(feature = "std")]
pub use rng::{Rng, experimental};

/// Without the generators: import them explicitly.
pub mod prelude {
    pub use hexga_core::random::prelude::*;
}

