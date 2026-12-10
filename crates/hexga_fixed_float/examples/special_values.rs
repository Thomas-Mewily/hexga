use hexga_fixed_float::prelude::*;

fn reciprocal<T: Float>(value: T) -> T {
    T::ONE / value
}

fn main() {
    // The default policy reserves encodings for NaN and signed infinities.
    type Q = FixedFloat<i16, 8>;

    let positive_infinity = reciprocal(Q::ZERO);
    let negative_infinity = Q::MINUS_ONE / Q::ZERO;
    let undefined = positive_infinity + negative_infinity;

    assert_eq!(positive_infinity, Q::INFINITY);
    assert_eq!(negative_infinity, Q::MINUS_INFINITY);
    assert!(undefined.is_nan());
    assert!(!undefined.is_finite());

    println!("1 / 0 = {positive_infinity}");
    println!("-1 / 0 = {negative_infinity}");
    println!("infinity + -infinity = {undefined}");
}
