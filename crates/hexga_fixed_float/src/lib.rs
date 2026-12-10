//! Binary fixed-point numbers with deterministic arithmetic.
//!
//! The public field stores a two's-complement numerator, including on unsigned
//! backing types. With the default [`WITH_SPECIAL_VALUES`] policy its least encoding in signed order denotes NaN, the next
//! denotes negative infinity, and the greatest denotes positive infinity.
//! Multiplication and division truncate toward zero. Square roots round to the
//! nearest representable value. Overflow produces signed infinity with the default policy.
//! [`FINITE_ONLY`] uses every encoding for finite values and saturates overflow.
//! Under this policy conversion from infinity saturates, and NaN results and
//! zero divisors panic. It implements [`hexga_number::Floating`] without
//! requiring NaN or infinity values.
//! Transcendental functions use binary64 arithmetic. Their last few bits can
//! vary between targets. Pointer-sized formats depend on the target width.
//!
//! Powers also use binary64 intermediates before conversion to the chosen
//! fixed-point format. Values with more than 53 significant bits can lose
//! precision during transcendental calculations.
//!
//! ```
//! use hexga_fixed_float::prelude::*;
//! type Q = FixedFloat<i32>;
//! assert_eq!(Q::FRACTION_BITS, 16);
//! assert_eq!(Q::cast_from(1.5).0, 98_304);
//! assert_eq!(Q::cast_from(9).sqrt(), Q::cast_from(3));
//!
//! type Finite = FixedFloat<i8, 4, FINITE_ONLY>;
//! assert!(Finite::from_bits(i8::MAX).is_finite());
//! assert_eq!((Finite::MAX + Finite::from(1)).0, i8::MAX);
//! ```
//!
//! Hexga's [`hexga_number::Float`] adds NaN and infinity constants to
//! [`hexga_number::Floating`]. Only the special-value policy implements it.
//! ```compile_fail
//! use hexga_fixed_float::{FixedFloat, FINITE_ONLY};
//! fn requires_float<T: hexga_number::Float>() {}
//! requires_float::<FixedFloat<i16, 8, FINITE_ONLY>>();
//! ```
mod wide;
use hexga_number::Integer;
use wide::{SignedWide, Wide};
type Real = f64;

// TODO: Share BitIndex with hexga_bit_set and migrate it to u64.
pub type BitIndex = usize;

/// Reserve three encodings for NaN and signed infinities (the default policy).
pub const WITH_SPECIAL_VALUES: bool = true;
/// Use the entire signed numerator range and saturate on overflow.
pub const FINITE_ONLY: bool = false;

/// A fixed-point number with `OFFSET` fractional bits. The default uses half
/// the storage width. Explicit offsets range from zero through width minus two,
/// leaving space for the sign and multiplicative identity. Stable Rust uses
/// `usize::MAX` to select this default. The default and the corresponding
/// explicit offset have identical encodings and distinct Rust types. Use
/// [`hexga_number::CastFrom`] to convert between offsets.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default)]
pub struct FixedFloat<T: Integer, const OFFSET: BitIndex = { usize::MAX }, const SPECIAL: bool = WITH_SPECIAL_VALUES>(pub T);

impl<T: Integer, const O: BitIndex, const SPECIAL: bool> FixedFloat<T, O, SPECIAL> {
    pub const SUPPORTS_SPECIAL_VALUES: bool = SPECIAL;
    pub const FRACTION_BITS: BitIndex = {
        let width = size_of::<T>() * 8;
        let bits = if O == usize::MAX { T::HALF_BIT } else { O };
        assert!(bits <= width - 2, "too many fractional bits");
        bits
    };

    pub const fn from_bits(bits: T) -> Self {
        Self(bits)
    }

    pub const fn to_bits(self) -> T {
        self.0
    }
}

/// Numeric traits implemented by fixed-point values.
pub use hexga_number::traits;

pub mod prelude {
    pub use crate::{BitIndex, FINITE_ONLY, FixedFloat, WITH_SPECIAL_VALUES};
    pub use hexga_number::prelude::*;
}

// Specialize on the primitive word so encoding is also available in constants.
macro_rules! storage {
    ($module:ident, $raw:ty, $signed:ty) => {
        mod $module {
            use super::*;
            use hexga_number::*;
            use std::{
                cmp::Ordering,
                fmt,
                iter::{Product, Sum},
                ops::*,
            };
            type Raw = $raw;
            type Signed = $signed;
            type Fixed<const O: usize, const S: bool> = FixedFloat<Raw, O, S>;
            include!("arithmetic.rs");
            include!("convert.rs");
            include!("float.rs");
        }
    };
}

storage!(signed8, i8, i8);
storage!(signed16, i16, i16);
storage!(signed32, i32, i32);
storage!(signed64, i64, i64);
storage!(signed_size, isize, isize);
storage!(unsigned8, u8, i8);
storage!(unsigned16, u16, i16);
storage!(unsigned32, u32, i32);
storage!(unsigned64, u64, i64);
storage!(unsigned_size, usize, isize);

// A power-of-two denominator has a terminating decimal expansion. Keeping the
// remainder exact preserves all digits even for 64-bit words.
fn format_decimal(n: i64, scale: i64, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let magnitude = n.unsigned_abs();
    let scale = scale as u64;
    let mut whole = magnitude / scale;
    let mut remainder = magnitude % scale;
    let mut fraction = Vec::new();
    let precision = f.precision().unwrap_or(usize::MAX);
    while remainder != 0 && fraction.len() < precision {
        let (digit, _) = Wide::mul(remainder, 10).div_u64(scale);
        fraction.push(digit as u8);
        remainder = Wide::mul(remainder, 10).sub(Wide::mul(digit, scale)).lo;
    }
    let last = fraction.last().copied().unwrap_or((whole % 10) as u8);
    if remainder * 2 > scale || (remainder * 2 == scale && last % 2 == 1) {
        let mut carry = true;
        for digit in fraction.iter_mut().rev() {
            if *digit != 9 {
                *digit += 1;
                carry = false;
                break;
            }
            *digit = 0;
        }
        if carry {
            whole += 1;
        }
    }
    if let Some(precision) = f.precision() {
        fraction.resize(precision, 0);
    }
    let mut decimal = whole.to_string();
    if !fraction.is_empty() {
        decimal.push('.');
        decimal.extend(fraction.into_iter().map(|digit| char::from(b'0' + digit)));
    }
    f.pad_integral(n >= 0, "", &decimal)
}
