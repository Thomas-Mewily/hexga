🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

# Hexga Bit Set

`BitSet<S>`: a set of bits, stored in

- an integer: `BitSet(0b0011u8)`, 8 bits,
- an array of integers: `BitSet([0u64; 4])`, 256 bits, without allocation,
- a vector of integers: `BitSet::<Vec<u64>>::with_capacity(1000)`, as many bits as needed,
- a slice or a mutable slice of integers: `BitSet(&words[..])`, `BitSet(&mut words[..])`, to read or change the bits of something else.

They all have the same API: the collection traits of `hexga_core` (`get`, `get_mut`, `set`, `bits[i]`, `len`, `capacity`, `clear`...),
`iter`, `iter_mut`, `iter_ones` and `iter_zeros`.

```rust
use hexga_bit_set::prelude::*;
use hexga_core::prelude::*;

let mut seen = BitSet::<Vec<u64>>::with_capacity(1000); // all 0
seen.set(700, true);
assert!(seen[700]);
assert_eq!(seen.len(), 1); // the number of bits with value 1
assert_eq!(seen.iter_ones().collect::<Vec<_>>(), [700]);

let mut words = [0u8; 2];
BitSet(&mut words[..]).set(9, true); // changes the bits of `words`
assert_eq!(words, [0, 0b10]);
```

Every bit set can also be borrowed as a `BitSet<[W]>`, the bits of a slice of words, with `as_ref()` and `as_mut()`
(like a `PathBuf` as a `Path`): a function taking an `impl AsRef<BitSet<[u64]>>` works with every storage of `u64`.

```rust
use hexga_bit_set::prelude::*;
use hexga_core::prelude::*;

fn count(bits: &impl AsRef<BitSet<[u64]>>) -> usize {
    bits.as_ref().len()
}
assert_eq!(count(&BitSet(0b11u64)), 2);
assert_eq!(count(&BitSet([0b1u64, 0b1])), 2);
assert_eq!(count(&BitSet(vec![u64::MAX])), 64);
```

## Examples

- `cargo run -p hexga_bit_set --example permissions`: in an integer.
- `cargo run -p hexga_bit_set --example array`: in an array, the keys of a keyboard.
- `cargo run -p hexga_bit_set --example vec`: in a vector, the sieve of Eratosthenes.
- `cargo run -p hexga_bit_set --example slice`: in a slice and a mutable slice, the pixels of a sprite.
- `cargo run -p hexga_bit_set --example as_ref`: one function for every storage.

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.