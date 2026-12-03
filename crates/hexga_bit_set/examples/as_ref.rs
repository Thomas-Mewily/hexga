//! Every bit set can be borrowed as a `BitSet<[W]>`, the bits of a slice of words, like a `PathBuf` as a `Path`:
//! a function taking an `impl AsRef<BitSet<[W]>>` (or an `impl AsMut<BitSet<[W]>>`) works with every storage.
//!
//! Run with `cargo run -p hexga_bit_set --example as_ref`.

use hexga_bit_set::prelude::*;
use hexga_core::prelude::*;

/// Written once, for the bit sets of every storage of `u64`.
fn describe(name: &str, bits: &impl AsRef<BitSet<[u64]>>) -> Vec<BitIndex>
{
    let bits = bits.as_ref();
    let ones: Vec<_> = bits.iter_ones().collect();
    println!("{name:>7}: {} bits, {} set: {ones:?}", bits.capacity(), bits.len());
    ones
}

/// Written once too: sets one bit every `step` bits.
fn set_every(bits: &mut impl AsMut<BitSet<[u64]>>, step: usize)
{
    let bits = bits.as_mut();
    for index in (0..bits.capacity()).step_by(step)
    {
        bits.set(index, true);
    }
}

fn main()
{
    let mut integer = BitSet(0u64);
    let mut array = BitSet([0u64; 2]);
    let mut vector = BitSet::<Vec<u64>>::with_capacity(192);
    let mut words = [0u64; 4];

    set_every(&mut integer, 20);
    set_every(&mut array, 50);
    set_every(&mut vector, 70);
    set_every(&mut BitSet(&mut words[..]), 100);

    assert_eq!(describe("integer", &integer), [0, 20, 40, 60]);
    assert_eq!(describe("array", &array), [0, 50, 100]);
    assert_eq!(describe("vector", &vector), [0, 70, 140]);
    assert_eq!(describe("slice", &BitSet(&words[..])), [0, 100, 200]);
}
