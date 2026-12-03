//! A bit set stored in a slice (`&[W]`) or in a mutable slice (`&mut [W]`):
//! it reads or changes the bits of something else, without copying them.
//!
//! Run with `cargo run -p hexga_bit_set --example slice`.

use hexga_bit_set::prelude::*;
use hexga_core::prelude::*;

/// The width of the sprite: one byte per row, the bit 0 of a byte is the left pixel of its row.
const WIDTH: usize = 8;

fn main()
{
    // A 8x4 black and white sprite.
    let mut sprite: [u8; 4] = [
        0b0001_1000,
        0b0011_1100,
        0b0111_1110,
        0b1111_1111,
    ];
    print(&sprite);

    // Read: the bits of all the rows.
    let pixels = BitSet(&sprite[..]);
    assert_eq!(pixels.capacity(), 32);
    assert_eq!(pixels.len(), 20); // the pixels that are on
    let second_row: Vec<_> = pixels.iter_ones().filter(|i| i / WIDTH == 1).map(|i| i % WIDTH).collect();
    assert_eq!(second_row, [2, 3, 4, 5]);

    // Write: the bits of the 2 bottom rows only, changed in place.
    let mut bottom = BitSet(&mut sprite[2..]);
    for mut pixel in &mut bottom
    {
        *pixel = !*pixel;
    }
    assert_eq!(sprite, [0b0001_1000, 0b0011_1100, 0b1000_0001, 0b0000_0000]);
    print(&sprite);
}

/// Prints the sprite, one row per line.
fn print(sprite: &[u8])
{
    let pixels = BitSet(sprite);
    for row in 0..sprite.len()
    {
        let line: String = (0..WIDTH).map(|x| if pixels[row * WIDTH + x] { '#' } else { '.' }).collect();
        println!("{line}");
    }
    println!();
}
