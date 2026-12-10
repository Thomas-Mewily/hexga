use hexga_fixed_float::prelude::*;

fn main() {
    // The default i32 format keeps 16 fractional bits.
    type Q = FixedFloat<i32>;
    let distance = Q::from(7.5);
    let time = Q::from(2.0);
    let speed = distance / time;

    assert_eq!(speed, Q::from(3.75));
    println!("{distance} units / {time} seconds = {speed} units/s");
    println!("stored numerator: {}", speed.to_bits());
}
