//! Random generators, implementing the random traits of `hexga_core` ([`RandomSource`], [`RandomSeed`]): every
//! random method ([`RandomExt::random`], [`RandomExt::random_inside`]...) works with them.
//!
//! - [`DummyRng64`]: tiny and fast, but a poor quality. For tests, examples and visual noise only.
//!
//! ```rust
//! use hexga_core::prelude::*;
//! use hexga_random::DummyRng64;
//!
//! let mut rng = DummyRng64::from_seed(42);
//! let x: f32 = rng.random();
//! let die = rng.random_inside(&(1..=6));
//! assert!((0. ..1.).contains(&x) && (1..=6).contains(&die));
//! // The same seed: the same values.
//! assert_eq!(DummyRng64::from_seed(42).random::<u64>(), DummyRng64::from_seed(42).random::<u64>());
//! ```
#![no_std]

pub use hexga_core::random::{Random, RandomExt, RandomInside, RandomSeed, RandomSource};

pub mod prelude {
    pub use super::DummyRng64;
    pub use hexga_core::random::prelude::*;
}

/// A xorshift64 generator (Marsaglia, shifts 13, 7, 17): 8 bytes of state, a few instructions per value, the same
/// values for the same seed on every platform. Good enough for tests, examples, and the placement of a scene.
///
/// # Why it is a "dummy"
///
/// Don't use it where the randomness matters:
///
/// - **Predictable**: one output is its whole state, so every following value is known. Never use it for security
///   (keys, tokens, passwords, shuffling for money...).
/// - **Poor statistics**: it is linear (each bit is a XOR of bits of the state), so it fails the standard statistical
///   tests (the linear complexity and matrix rank tests of TestU01 BigCrush, PractRand). Its low bits are the worst:
///   the [`Random`] impls use the high bits for that reason.
/// - **Similar seeds, similar starts**: two seeds close to each other give related first values; [`RandomSeed`] mixes
///   the seed first to reduce it.
/// - **Zero is a trap**: a state of `0` gives `0` forever. [`RandomSeed::from_seed`] never creates it.
///
/// For a better one, use a generator from a dedicated crate (`rand_xoshiro`, `rand_chacha`...) behind [`RandomSource`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DummyRng64 {
    /// Never `0`.
    state: u64,
}

impl DummyRng64 {
    /// The state used for a seed giving `0` after mixing.
    const NOT_ZERO: u64 = 0x2545_F491_4F6C_DD1D;

    /// The generator with this exact state (no mixing), `0` being replaced: [`RandomSeed::from_seed`] is usually better.
    pub const fn from_state(state: u64) -> Self {
        Self { state: if state == 0 { Self::NOT_ZERO } else { state } }
    }
    pub const fn state(&self) -> u64 {
        self.state
    }
}

impl Default for DummyRng64 {
    /// Always the same values: seeded with `0`.
    fn default() -> Self {
        Self::from_seed(0)
    }
}

impl RandomSeed for DummyRng64 {
    /// The seed is mixed (splitmix64) so that close seeds give unrelated values.
    fn from_seed(seed: u64) -> Self {
        let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        Self::from_state(z ^ (z >> 31))
    }
}

impl RandomSource for DummyRng64 {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_stuck_at_zero_and_reproducible() {
        let mut zero = DummyRng64::from_state(0);
        assert_ne!(zero.next_u64(), 0);
        let a: [u64; 4] = DummyRng64::from_seed(7).random();
        let b: [u64; 4] = DummyRng64::from_seed(7).random();
        assert_eq!(a, b);
        assert_ne!(a, DummyRng64::from_seed(8).random::<[u64; 4]>());
    }

    #[test]
    fn ranges_stay_inside() {
        let mut rng = DummyRng64::default();
        for _ in 0..1000 {
            assert!((-3..5).contains(&rng.random_inside(&(-3..5))));
            assert!((0..=255u8).contains(&rng.random_inside(&(0..=255u8))));
            let x = rng.random_inside(&(2.0f64..3.0));
            assert!((2.0..=3.0).contains(&x));
            assert!(['a', 'b'].contains(&rng.random_inside(&['a', 'b'])));
        }
    }
}
