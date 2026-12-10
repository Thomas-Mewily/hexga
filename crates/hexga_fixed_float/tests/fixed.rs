use hexga_fixed_float::FixedFloat;
use hexga_number::*;

#[test]
fn float_bound_and_default_offset() {
    fn check<F: Floating>() {
        assert_eq!(F::cast_from(1.5) * F::TWO, F::cast_from(3));
    }
    fn check_special<F: Float>() {}
    fn check_special_constants<F: FloatingConst>() {
        let _ = (F::INFINITY, F::MINUS_INFINITY, F::NAN, F::THREE);
    }
    macro_rules! storage {
        ($($ty:ty),+) => { $(
            check::<FixedFloat<$ty>>();
            check_special::<FixedFloat<$ty>>();
            check_special_constants::<FixedFloat<$ty>>();
            assert_eq!(FixedFloat::<$ty>::FRACTION_BITS, <$ty>::BITS as usize / 2);
            assert_eq!(size_of::<FixedFloat<$ty>>(), size_of::<$ty>());
        )+ };
    }
    storage!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);
    check_special_constants::<f32>();
    check_special_constants::<f64>();
    check::<FixedFloat<i16, 8, { hexga_fixed_float::FINITE_ONLY }>>();
}

#[test]
fn exhaustive_finite_i8_arithmetic() {
    type F = FixedFloat<i8, 3>;
    let encode = |n: i32| Ord::clamp(n, -127, 127) as i8;
    for a in -126..=126 {
        for b in -126..=126 {
            let (x, y) = (F::from_bits(a as i8), F::from_bits(b as i8));
            assert_eq!((x + y).0, encode(a + b));
            assert_eq!((x - y).0, encode(a - b));
            assert_eq!((x * y).0, encode(a * b / 8));
            if b != 0 {
                assert_eq!((x / y).0, encode(a * 8 / b));
                assert_eq!((x % y).0, (a % b) as i8);
                assert_eq!(x.rem_euclid(y).0, a.rem_euclid(b) as i8);
            }
        }
    }
}

#[test]
fn special_values_and_wide_intermediates() {
    type F = FixedFloat<i64>;
    assert!((F::ZERO / F::ZERO).is_nan());
    assert_eq!(F::MINUS_ONE / F::ZERO, F::MINUS_INFINITY);
    assert!((F::INFINITY + F::MINUS_INFINITY).is_nan());
    assert!((F::INFINITY * F::ZERO).is_nan());
    assert_eq!(F::MAX % F::INFINITY, F::MAX);
    assert_eq!(F::MAX * F::ONE, F::MAX);
    assert_eq!(F::MIN / F::ONE, F::MIN);
    assert_eq!(F::MIN.lerp(F::MAX, F::HALF), F::ZERO);
    assert_eq!(F::MAX.lerp_unclamped(F::MIN, F::MIN), F::INFINITY);
    assert_eq!(F::component_length([F::MAX]), F::MAX);
    assert!(F::NAN.partial_cmp(&F::ZERO).is_none());
    assert_eq!(F::NAN.total_cmp(&F::NAN), std::cmp::Ordering::Equal);
}

#[test]
fn rounding_casts_and_formatting() {
    type F = FixedFloat<i64, 4>;
    assert_eq!(F::from(-1.5).round(), F::from(-2));
    assert_eq!(F::from(-1.5).ceil(), F::from(-1));
    assert_eq!(F::from(-1.5).floor(), F::from(-2));
    assert_eq!(F::from(-1.5).fract(), F::from(-0.5));
    assert_eq!(F::from(-1.5).to_i8(), -1);
    assert_eq!(F::from_bits(1).to_string(), "0.0625");
    assert_eq!(format!("{:.1}", F::from(1.25)), "1.2");
    assert_eq!(format!("{:.0}", F::from(9.5)), "10");
    assert_eq!(F::MAX.to_string(), "576460752303423487.875");
    assert_eq!(F::ONE.to_u64_range(), u64::MAX);
    assert_eq!(F::cast_range_from(u64::MAX), F::ONE);
    assert_eq!(F::cast_from(FixedFloat::<i64>::from(-1.5)), F::from(-1.5));
}

#[test]
fn fixed_math_results() {
    type F = FixedFloat<i32, 16>;
    assert_eq!(F::from(2).sqrt().0, 92682);
    assert!(F::MINUS_ONE.sqrt().is_nan());
    assert_eq!(F::ONE.sin().0, 55146);
    assert_eq!(F::ONE.cos().0, 35409);
    assert_eq!(F::ONE.exp().0, 178145);
    assert_eq!(F::from(8).log2(), F::from(3));
    assert_eq!(F::from(2).pow(F::from(3)), F::from(8));
    assert_eq!(F::component_length([F::from(3), F::from(4)]), F::from(5));
}

#[test]
fn finite_only_uses_every_encoding() {
    type F = FixedFloat<i8, 3, { hexga_fixed_float::FINITE_ONLY }>;
    fn requires_signed_number<T: PrimitiveSigned>() {}
    requires_signed_number::<F>();
    assert_eq!(size_of::<F>(), 1);
    for a in i8::MIN..=i8::MAX {
        let x = F::from_bits(a);
        assert!(x.is_finite());
        assert_eq!(x.to_f64(), f64::from(a) / 8.0);
        for b in i8::MIN..=i8::MAX {
            let y = F::from_bits(b);
            let (n, m) = (i32::from(a), i32::from(b));
            let encode = |v| Ord::clamp(v, -128, 127) as i8;
            assert_eq!((x + y).0, encode(n + m));
            assert_eq!((x - y).0, encode(n - m));
            assert_eq!((x * y).0, encode(n * m / 8));
            if b != 0 {
                assert_eq!((x / y).0, encode(n * 8 / m));
                assert_eq!(x.rem_euclid(y).0, n.rem_euclid(m) as i8);
            }
        }
    }
    assert_eq!(F::MIN.copysign(F::MINUS_ONE), F::MIN);
    assert_eq!(F::MIN.ceil(), F::MIN);
    assert_eq!(F::from(4).sqrt(), F::from(2));
}

#[test]
fn conversions_apply_destination_policy() {
    use hexga_fixed_float::{FINITE_ONLY, WITH_SPECIAL_VALUES};
    type F = FixedFloat<u8, 4, FINITE_ONLY>;
    type S = FixedFloat<u8, 4, WITH_SPECIAL_VALUES>;
    assert_eq!(F::cast_from(S::INFINITY), F::MAX);
    assert_eq!(F::cast_from(S::MINUS_INFINITY), F::MIN);
    assert_eq!(S::cast_from(F::MAX), S::INFINITY);
    assert_eq!(S::cast_from(F::MIN), S::MINUS_INFINITY);
    assert_eq!(F::cast_from(S::MINUS_HALF), F::MINUS_HALF);
}

#[cfg(panic = "unwind")]
#[test]
fn finite_only_rejects_undefined_results() {
    type F = FixedFloat<u8, 4, { hexga_fixed_float::FINITE_ONLY }>;
    type S = FixedFloat<u8, 4>;
    assert!(std::panic::catch_unwind(|| F::cast_from(S::NAN)).is_err());
    assert!(std::panic::catch_unwind(|| F::ONE / F::ZERO).is_err());
    assert!(std::panic::catch_unwind(|| F::ONE % F::ZERO).is_err());
    assert!(std::panic::catch_unwind(|| F::MINUS_ONE.sqrt()).is_err());
    assert!(std::panic::catch_unwind(|| F::MINUS_ONE.pow(F::HALF)).is_err());
}

#[test]
fn transcendental_reference_bits() {
    // MPFR at 256-bit precision, scaled by 2^48 and truncated toward zero.
    // Binary64 evaluation can differ by a few destination units.
    type F = FixedFloat<i64, 48>;
    let x = F::from_bits(3 << 46);
    let expected = [
        (x.sin(), 191864254102648),
        (x.cos(), 205952107325704),
        (x.tan(), 262221091866487),
        (x.sinh(), 231461582970420),
        (x.cosh(), 364420947402090),
        (x.tanh(), 178778536581009),
        (x.asin(), 238708253930502),
        (x.acos(), 203431605571274),
        (x.atan(), 181129459610871),
        (x.exp(), 595882530372510),
        (x.exp2(), 473382597799226),
        (x.ln(), -80975304643438),
        (x.log2(), -116822670443561),
        (x.log10(), -35167127977080),
        ((-x).atan2(F::MINUS_ONE), -703150259392683),
        (x.pow(F::from_bits(5 << 46)), 196456485781940),
    ];
    for (actual, bits) in expected {
        assert!(actual.0.abs_diff(bits) <= 2, "actual: {}, reference: {bits}", actual.0);
    }
    assert_eq!(x.sin_cos(), (x.sin(), x.cos()));
    assert!(FixedFloat::<i64, 16>::MAX.sin().0.abs_diff(-4250) <= 2);
}

#[test]
fn wide_inputs_and_ieee_boundaries() {
    type F = FixedFloat<i64, 0>;
    assert_eq!(F::MINUS_ONE.pow(F::from_bits((1 << 60) + 1)), F::MINUS_ONE);
    assert_eq!(F::from_bits((1 << 60) + 129).to_f64().to_bits(), ((1u64 << 60) as f64).to_bits() + 1);
    assert_eq!(F::NAN.to_f32().to_bits(), 0x7fc00000);
    assert_eq!(F::NAN.to_f64().to_bits(), 0x7ff8000000000000);
    assert!(F::from(f64::from_bits(0xfff0000000000001)).is_nan());
    assert_eq!(F::from(f64::from_bits(1)), F::ZERO);
    type Q = FixedFloat<i64, 32>;
    let (a, b) = (Q::from(3), Q::from(4));
    assert_eq!(Q::component_normalized([a, b]).map(Q::to_bits), [2576980377, 3435973836]);
    assert_eq!(Q::from(1).lerp_unclamped(Q::from(4), 0.1f64).0, 5583457484);
    assert!(Q::INFINITY.sin().is_nan());
    assert_eq!(Q::MINUS_INFINITY.tanh(), Q::MINUS_ONE);
}

#[test]
fn pow_reference_for_every_eight_bit_pair() {
    // FNV-1a over MPFR pow at 256-bit precision in signed raw-bit order.
    // Quantize each result toward zero with the destination policy. Finite-only
    // domain errors panic, so their outputs are omitted from its fingerprint.
    fn fingerprint<const SPECIAL: bool>() -> u64 {
        let mut hash = 0xcbf29ce484222325u64;
        for base in i8::MIN..=i8::MAX {
            for exponent in i8::MIN..=i8::MAX {
                if !SPECIAL && base < 0 && exponent % 16 != 0 {
                    continue;
                }
                let x = FixedFloat::<i8, 4, SPECIAL>(base);
                let result = x.pow(FixedFloat(exponent));
                hash = (hash ^ u64::from(result.0 as u8)).wrapping_mul(0x100000001b3);
            }
        }
        hash
    }
    assert_eq!(fingerprint::<true>(), 0x08f0e3376989ef2b);
    assert_eq!(fingerprint::<false>(), 0x19a8c8c0a978e1a9);
}

#[test]
fn pow_handles_exact_roots_and_extreme_exponents() {
    type F = FixedFloat<i64, 32>;
    assert_eq!(F::from(16).pow(F::from(0.75)), F::from(8));
    assert_eq!(F::from(16).pow(F::from(-0.75)), F::from(0.125));
    assert!(F::from(-16).pow(F::from(0.75)).is_nan());
    assert_eq!(F::ZERO.pow(F::MINUS_ONE), F::INFINITY);
    assert_eq!(F::MINUS_ONE.pow(F::INFINITY), F::ONE);
    assert_eq!(F::NAN.pow(F::ZERO), F::ONE);
    type HighPrecision = FixedFloat<i64, 62>;
    assert_eq!(HighPrecision::HALF.pow(HighPrecision::from_bits(1)).0, (1 << 62) - 1);
    type Finite = FixedFloat<i64, 0, false>;
    assert_eq!(Finite::MINUS_ONE.pow(Finite::MIN), Finite::ONE);
}

#[test]
fn sixty_four_bit_boundaries_without_primitive_widening() {
    use hexga_fixed_float::FINITE_ONLY;
    type Integer = FixedFloat<i64, 0, FINITE_ONLY>;
    assert_eq!(Integer::from(i64::MIN), Integer::MIN);
    assert_eq!(Integer::from(u64::MAX), Integer::MAX);
    assert_eq!(Integer::MIN / Integer::ONE, Integer::MIN);
    assert_eq!(Integer::MIN % Integer::MINUS_ONE, Integer::ZERO);
    assert_eq!(-Integer::MIN, Integer::MAX);
    assert_eq!(Integer::MIN.abs(), Integer::MAX);
    assert_eq!(Integer::MAX / Integer::MAX, Integer::ONE);
    assert_eq!(Integer::MAX * Integer::MAX, Integer::MAX);
    assert_eq!(Integer::MIN.to_string(), "-9223372036854775808");

    type Fraction = FixedFloat<i64, 62, FINITE_ONLY>;
    assert_eq!(Fraction::TWO, Fraction::MAX);
    assert_eq!(Fraction::MIN.round(), Fraction::MIN);
    assert_eq!(Fraction::MIN.ceil(), Fraction::MIN);
    assert_eq!(Fraction::MAX.round(), Fraction::MAX);
    assert_eq!(Fraction::MIN.copysign(Fraction::ONE), Fraction::MAX);
    assert_eq!(Fraction::MAX / Fraction::MAX, Fraction::ONE);
    assert_eq!((Fraction::from_bits(i64::MAX - 1) * Fraction::HALF).to_bits(), (i64::MAX - 1) / 2);
    assert_eq!(Fraction::ONE.to_u64_range(), u64::MAX);
    assert_eq!(Fraction::cast_range_from(u64::MAX), Fraction::ONE);
}
