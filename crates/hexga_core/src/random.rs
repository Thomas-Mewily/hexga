//! Baseline random traits, implemented by the generators (like the ones of `hexga_random`) and the random types:
//!
//! - [`RandomSource`]: a generator, giving random `u64`. The only one a generator implements.
//! - [`RandomSeed`]: a generator created from a seed: the same seed gives the same values.
//! - [`Random`]: a type with a random value ([`bool`], the integers, the floats in `0..1`, arrays, tuples up to 8...).
//! - [`RandomInside`]: a random value inside something (a range, a slice...).
//! - [`RandomExt`]: the methods of every generator: [`RandomExt::random`], [`RandomExt::random_inside`]...
//!
//! ```rust
//! use hexga_core::prelude::*;
//!
//! /// A generator always giving the same value: a test double.
//! struct Constant(u64);
//! impl RandomSource for Constant {
//!     fn next_u64(&mut self) -> u64 { self.0 }
//! }
//!
//! let mut rng = Constant(3);
//! let x: f32 = rng.random();
//! assert!((0. ..1.).contains(&x));
//! assert_eq!(rng.random_inside(&(10..20)), 13);
//! ```
use crate::*;
use core::ops::{Range, RangeInclusive};

pub mod prelude {
    pub use super::traits::*;
}

pub mod traits {
    pub use super::{Random, RandomExt, RandomInside, RandomSeed, RandomSource};
}

/// A random generator: gives random `u64`, every other random value is built from them ([`RandomExt`]).
pub trait RandomSource {
    /// A random `u64`: every bit random.
    fn next_u64(&mut self) -> u64;

    /// A random `u32`: the high bits of [`Self::next_u64`] (the best ones of many generators).
    fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// Fills `bytes` with random bytes.
    fn fill_bytes(&mut self, bytes: &mut [u8]) {
        for chunk in bytes.chunks_mut(8) {
            let random = self.next_u64().to_le_bytes();
            chunk.copy_from_slice(&random[..chunk.len()]);
        }
    }
}

impl<R: RandomSource + ?Sized> RandomSource for &mut R {
    fn next_u64(&mut self) -> u64 {
        (**self).next_u64()
    }
}

/// A generator created from a seed: the same seed gives the same values, on every platform.
pub trait RandomSeed: Sized {
    fn from_seed(seed: u64) -> Self;
}

/// A type with a random value. Every value is equally likely, except for the floats: in `0..1`.
pub trait Random: Sized {
    fn random<R: RandomSource + ?Sized>(rng: &mut R) -> Self;
}

impl Random for bool {
    fn random<R: RandomSource + ?Sized>(rng: &mut R) -> Self {
        // The highest bit: the best one of many generators.
        rng.next_u64() >> 63 == 1
    }
}

map_on!(
    (u8, u16, u32, u64, usize, i8, i16, i32, i64, isize),
    ($name:ident) => {
        impl Random for $name {
            fn random<R: RandomSource + ?Sized>(rng: &mut R) -> Self {
                // The high bits: the best ones of many generators.
                (rng.next_u64() >> (64 - <$name>::BITS)) as $name
            }
        }
    }
);
impl Random for u128 {
    fn random<R: RandomSource + ?Sized>(rng: &mut R) -> Self {
        (rng.next_u64() as u128) << 64 | rng.next_u64() as u128
    }
}
impl Random for i128 {
    fn random<R: RandomSource + ?Sized>(rng: &mut R) -> Self {
        u128::random(rng) as i128
    }
}

/// In `0..1`: the 24 high bits, so every value is a multiple of `2^-24`.
impl Random for f32 {
    fn random<R: RandomSource + ?Sized>(rng: &mut R) -> Self {
        (rng.next_u64() >> 40) as f32 * (1. / (1u32 << 24) as f32)
    }
}
/// In `0..1`: the 53 high bits, so every value is a multiple of `2^-53`.
impl Random for f64 {
    fn random<R: RandomSource + ?Sized>(rng: &mut R) -> Self {
        (rng.next_u64() >> 11) as f64 * (1. / (1u64 << 53) as f64)
    }
}

impl<T: Random, const N: usize> Random for [T; N] {
    fn random<R: RandomSource + ?Sized>(rng: &mut R) -> Self {
        core::array::from_fn(|_| T::random(rng))
    }
}

map_on!(
    ((A), (A, B), (A, B, C), (A, B, C, D), (A, B, C, D, E), (A, B, C, D, E, F), (A, B, C, D, E, F, G), (A, B, C, D, E, F, G, H)),
    (($($t:ident),*)) => {
        impl<$($t: Random),*> Random for ($($t,)*) {
            fn random<R: RandomSource + ?Sized>(rng: &mut R) -> Self {
                ($($t::random(rng),)*)
            }
        }
    }
);

/// A random value inside `self`: a range, a slice...
pub trait RandomInside<T> {
    /// Panics when there is no value inside (an empty range or slice).
    fn random_inside<R: RandomSource + ?Sized>(&self, rng: &mut R) -> T;
}

/// `0..len` without bias: a value of the multiple of `len` below `2^64` (rejection sampling).
fn below<R: RandomSource + ?Sized>(rng: &mut R, len: u64) -> u64 {
    assert!(len > 0, "a random value in an empty range");
    let zone = u64::MAX - u64::MAX % len;
    loop {
        let value = rng.next_u64();
        if value < zone {
            return value % len;
        }
    }
}

map_on!(
    ((u8, u8), (u16, u16), (u32, u32), (u64, u64), (usize, usize), (i8, u8), (i16, u16), (i32, u32), (i64, u64), (isize, usize)),
    (($name:ident, $unsigned:ident)) => {
        /// Every value equally likely. Panics when empty.
        impl RandomInside<$name> for Range<$name> {
            #[track_caller]
            fn random_inside<R: RandomSource + ?Sized>(&self, rng: &mut R) -> $name {
                assert!(self.start < self.end, "a random value in an empty range");
                let len = self.end.wrapping_sub(self.start) as $unsigned as u64;
                self.start.wrapping_add(below(rng, len) as $name)
            }
        }
        /// Every value equally likely. Panics when empty.
        impl RandomInside<$name> for RangeInclusive<$name> {
            #[track_caller]
            fn random_inside<R: RandomSource + ?Sized>(&self, rng: &mut R) -> $name {
                let (start, end) = (*self.start(), *self.end());
                assert!(start <= end, "a random value in an empty range");
                let len = end.wrapping_sub(start) as $unsigned as u64;
                if len == u64::MAX {
                    // The whole range of a 64 bits integer.
                    return <$name>::random(rng);
                }
                start.wrapping_add(below(rng, len + 1) as $name)
            }
        }
    }
);

map_on!(
    (f32, f64),
    ($name:ident) => {
        /// In `start..end` (rounded: can be `end` for a wide range). Panics when empty.
        impl RandomInside<$name> for Range<$name> {
            #[track_caller]
            fn random_inside<R: RandomSource + ?Sized>(&self, rng: &mut R) -> $name {
                assert!(self.start < self.end, "a random value in an empty range");
                self.start + (self.end - self.start) * <$name>::random(rng)
            }
        }
        /// In `start..=end`. Panics when empty.
        impl RandomInside<$name> for RangeInclusive<$name> {
            #[track_caller]
            fn random_inside<R: RandomSource + ?Sized>(&self, rng: &mut R) -> $name {
                let (start, end) = (*self.start(), *self.end());
                assert!(start <= end, "a random value in an empty range");
                start + (end - start) * <$name>::random(rng)
            }
        }
    }
);

/// A random element. Panics when empty.
impl<T: Clone> RandomInside<T> for [T] {
    #[track_caller]
    fn random_inside<R: RandomSource + ?Sized>(&self, rng: &mut R) -> T {
        self[below(rng, self.len() as u64) as usize].clone()
    }
}
/// A random element. Panics when empty.
impl<T: Clone, const N: usize> RandomInside<T> for [T; N] {
    #[track_caller]
    fn random_inside<R: RandomSource + ?Sized>(&self, rng: &mut R) -> T {
        self.as_slice().random_inside(rng)
    }
}

/// The methods of every generator.
pub trait RandomExt: RandomSource {
    /// A random value: see [`Random`] (every value equally likely, the floats in `0..1`).
    fn random<T: Random>(&mut self) -> T {
        T::random(self)
    }
    /// A random value inside `inside`: a range (`0..10`, `0. ..=1.`), a slice...
    #[track_caller]
    fn random_inside<T, I: RandomInside<T> + ?Sized>(&mut self, inside: &I) -> T {
        inside.random_inside(self)
    }
    /// `true` with this probability (`0` never, `1` always), in the float type of `probability` (like `float`).
    fn random_chance<F: Random + PartialOrd>(&mut self, probability: F) -> bool {
        self.random::<F>() < probability
    }
    /// `1` or `-1`, equally likely.
    fn random_sign<T: From<i8>>(&mut self) -> T {
        if self.random() { T::from(1) } else { T::from(-1) }
    }
}
impl<R: RandomSource + ?Sized> RandomExt for R {}
