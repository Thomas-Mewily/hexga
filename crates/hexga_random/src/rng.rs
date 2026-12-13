//! [`Rng`]: the generator of the current thread.
use crate::*;
use hexga_core::utils::singleton_zst;
use std::{
    hash::{BuildHasher, RandomState},
    thread_local,
};

/// Not stable: what is behind [`Rng`].
pub mod experimental {
    use super::*;
    use core::cell::Cell;

    thread_local! {
        // TODO: use a better rng, or even a box dyn rng ?

        /// The generator that [`Rng`] uses on this thread, seeded differently for each thread and each run.
        pub static RNG: Cell<RngDummy64> = Cell::new(RngDummy64::from_seed(RandomState::new().hash_one(0_u8)));
    }
}

singleton_zst!(
    /// The random generator of the current thread, to draw random values without keeping a generator.
    ///
    /// ```
    /// use hexga_random::{RandomExt, Rng};
    ///
    /// let die = Rng.random_inside(&(1..=6));
    /// assert!((1..=6).contains(&die));
    ///
    /// // The same seed: the same values.
    /// Rng.set_seed(42);
    /// let first: u64 = Rng.random();
    /// Rng.set_seed(42);
    /// assert_eq!(Rng.random::<u64>(), first);
    /// ```
    ///
    /// It is a [`RngDummy64`]: not for security, see its documentation.
    pub struct Rng;
);

impl Rng {
    /// Restarts the generator of this thread from this seed.
    pub fn set_seed(self, seed: u64) {
        experimental::RNG.set(RngDummy64::from_seed(seed));
    }
}

impl RandomSource for Rng {
    fn next_u64(&mut self) -> u64 {
        let mut rng = experimental::RNG.get();
        let value = rng.next_u64();
        experimental::RNG.set(rng);
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_thread_has_its_own_generator() {
        Rng.set_seed(7);
        let mut same = RngDummy64::from_seed(7);
        assert_eq!(Rng.next_u64(), same.next_u64());
        // Seeding another thread doesn't move the one of this thread.
        std::thread::spawn(|| Rng.set_seed(8)).join().unwrap();
        assert_eq!(Rng.next_u64(), same.next_u64());
    }
}
