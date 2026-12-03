//! A bit set stored in an array of integers: a fixed number of bits, without allocation.
//!
//! Run with `cargo run -p hexga_bit_set --example array`.

use hexga_bit_set::prelude::*;
use hexga_core::prelude::*;

// Some key codes of a keyboard, between 0 and 255.
const ESCAPE: BitIndex = 27;
const SPACE: BitIndex = 32;
const A: BitIndex = 65;
const F12: BitIndex = 123;

fn main()
{
    // The keys that are pressed: 256 bits, 4 words of 64 bits, on the stack.
    let mut pressed = BitSet([0u64; 4]);
    assert_eq!(pressed.capacity(), 256);

    pressed.set(SPACE, true);
    pressed.set(A, true);
    pressed.set(F12, true);
    assert!(pressed[A]);
    assert!(!pressed[ESCAPE]);

    // F12 is released.
    pressed.set(F12, false);

    let keys: Vec<_> = pressed.iter_ones().collect();
    assert_eq!(keys, [SPACE, A]);
    println!("Pressed keys: {keys:?} ({} of {})", pressed.len(), pressed.capacity());

    // A copy is cheap: it is only 4 words.
    let previous_frame = pressed;
    pressed.clear();
    assert_eq!(pressed.len(), 0);
    assert_eq!(previous_frame.len(), 2);
}
