use hexga_fixed_float::prelude::*;

fn square_root<T: Floating>(value: T) -> T {
    value.sqrt()
}

fn main() {
    // Finite-only values use every storage bit and saturate on overflow.
    type Q = FixedFloat<i8, 4, FINITE_ONLY>;
    let maximum = Q::MAX;
    let saturated = maximum + Q::ONE;

    assert_eq!(saturated, maximum);
    assert_eq!(square_root(Q::from(4)), Q::from(2));
    assert_eq!(Q::from_bits(i8::MIN).to_string(), "-8");
    println!("{maximum} + 1 = {saturated}");
}
