//! A bit set stored in a `Vec` of integers: as many bits as needed, chosen at runtime.
//!
//! Run with `cargo run -p hexga_bit_set --example vec`.

use hexga_bit_set::prelude::*;
use hexga_core::prelude::*;

/// The prime numbers below `n`, with the sieve of Eratosthenes: one bit per number.
fn primes_below(n: usize) -> Vec<usize>
{
    // `composite[i]`: `i` is a multiple of a smaller prime. All 0 at the start.
    let mut composite = BitSet::<Vec<u64>>::with_capacity(n);
    for i in 2..n
    {
        if !composite[i]
        {
            for multiple in (i * i..n).step_by(i)
            {
                composite.set(multiple, true);
            }
        }
    }
    // The capacity is rounded up to whole words: the numbers after `n` are skipped.
    composite.iter_zeros().filter(|&i| i >= 2 && i < n).collect()
}

fn main()
{
    let primes = primes_below(100);
    assert_eq!(&primes[..10], [2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
    assert_eq!(primes.len(), 25);
    println!("{} primes below 100: {primes:?}", primes.len());

    // One bit per number: a million numbers fit in 125 kB.
    let million = BitSet::<Vec<u64>>::with_capacity(1_000_000);
    assert_eq!(million.0.len() * size_of::<u64>(), 125_000);
    println!("{} bits in {} bytes", million.capacity(), million.0.len() * size_of::<u64>());
}
