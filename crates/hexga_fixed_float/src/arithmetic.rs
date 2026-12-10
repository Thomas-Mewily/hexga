impl<const O: usize, const S: bool> Fixed<O, S> {
    const SCALE: i64 = 1 << Self::FRACTION_BITS;

    const fn numerator(self) -> i64 {
        self.0 as Signed as i64
    }

    const fn encode_magnitude(magnitude: u64, negative: bool) -> Self {
        let lower = (Signed::MIN as i64 + 2 * S as i64).unsigned_abs();
        let upper = (Signed::MAX as i64 - S as i64) as u64;
        if negative {
            if magnitude > lower {
                Self((Signed::MIN + S as Signed) as Raw)
            } else {
                Self((0u64.wrapping_sub(magnitude) as i64) as Raw)
            }
        } else if magnitude > upper {
            Self(Signed::MAX as Raw)
        } else {
            Self(magnitude as Raw)
        }
    }

    const fn encode(n: i64) -> Self {
        Self::encode_magnitude(n.unsigned_abs(), n < 0)
    }

    fn encode_wide(n: Wide, negative: bool) -> Self {
        if n.hi != 0 {
            Self::encode_magnitude(u64::MAX, negative)
        } else {
            Self::encode_magnitude(n.lo, negative)
        }
    }

    const fn nan_result() -> Self {
        assert!(S, "NaN is not representable in a finite-only fixed float");
        Self(Signed::MIN as Raw)
    }

    fn has_nan_encoding(self) -> bool {
        S && self.0 == Signed::MIN as Raw
    }

    const fn from_float(value: f64) -> Self {
        // Decode the IEEE bits directly so constants and runtime casts have
        // identical truncation, including for subnormals and NaN payloads.
        let bits = value.to_bits();
        let exponent = ((bits >> 52) & 0x7ff) as i32;
        let fraction = bits & ((1 << 52) - 1);
        let negative = bits >> 63 != 0;
        if exponent == 0x7ff {
            if fraction != 0 {
                return Self::nan_result();
            }
            return Self::encode_magnitude(u64::MAX, negative);
        }
        if exponent == 0 {
            return Self::ZERO;
        }
        let mantissa = (1 << 52) | fraction;
        let shift = exponent - 1023 - 52 + Self::FRACTION_BITS as i32;
        let magnitude = if shift >= 11 {
            // At least 2^64, outside every supported backing type.
            u64::MAX
        } else if shift >= 0 {
            mantissa << shift
        } else if shift <= -53 {
            0
        } else {
            mantissa >> -shift
        };
        Self::encode_magnitude(magnitude, negative)
    }

    fn from_real(value: Real) -> Self {
        if value.is_nan() {
            return Self::nan_result();
        }
        let scaled = value * 2.0_f64.powi(Self::FRACTION_BITS as i32);
        if scaled.is_infinite() || scaled >= 9223372036854775808.0 || scaled <= -9223372036854775808.0 {
            return Self::encode_magnitude(u64::MAX, scaled.is_sign_negative());
        }
        Self::encode(scaled.trunc() as i64)
    }

    fn real(self) -> Real {
        match self.0 {
            bits if S && bits == Signed::MIN as Raw => Real::NAN,
            bits if S && bits == Signed::MAX as Raw => Real::INFINITY,
            bits if S && bits == (Signed::MIN + 1) as Raw => -Real::INFINITY,
            _ => self.numerator() as Real * 2.0_f64.powi(-(Self::FRACTION_BITS as i32)),
        }
    }
}

impl<const O: usize, const S: bool> PartialEq for Fixed<O, S> {
    fn eq(&self, rhs: &Self) -> bool {
        self.0 == rhs.0 && !self.has_nan_encoding()
    }
}
impl<const O: usize, const S: bool> PartialOrd for Fixed<O, S> {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        if self.has_nan_encoding() || rhs.has_nan_encoding() {
            None
        } else {
            Some(self.numerator().cmp(&rhs.numerator()))
        }
    }
}
impl<const O: usize, const S: bool> IsFinite for Fixed<O, S> {
    fn is_finite(self) -> bool {
        self.numerator() >= Self::MIN.numerator() && self.numerator() <= Self::MAX.numerator()
    }
}
impl<const O: usize> NaNValue for Fixed<O, WITH_SPECIAL_VALUES> {
    const NAN: Self = Self(Signed::MIN as Raw);
    fn is_nan(&self) -> bool {
        self.has_nan_encoding()
    }
}
impl<const O: usize> Infinity for Fixed<O, WITH_SPECIAL_VALUES> {
    const INFINITY: Self = Self(Signed::MAX as Raw);
}
impl<const O: usize> MinusInfinity for Fixed<O, WITH_SPECIAL_VALUES> {
    const MINUS_INFINITY: Self = Self((Signed::MIN + 1) as Raw);
}
impl<const O: usize, const S: bool> MinValue for Fixed<O, S> {
    const MIN: Self = Self((Signed::MIN + 2 * S as Signed) as Raw);
}
impl<const O: usize, const S: bool> MaxValue for Fixed<O, S> {
    const MAX: Self = Self((Signed::MAX - S as Signed) as Raw);
}
impl<const O: usize, const S: bool> Zero for Fixed<O, S> {
    const ZERO: Self = Self(0);
}
impl<const O: usize, const S: bool> One for Fixed<O, S> {
    const ONE: Self = Self(Self::SCALE as Raw);
}
impl<const O: usize, const S: bool> Two for Fixed<O, S> {
    const TWO: Self = Self::encode_magnitude(2 * Self::SCALE as u64, false);
}
impl<const O: usize, const S: bool> Half for Fixed<O, S> {
    const HALF: Self = Self((Self::SCALE / 2) as Raw);
}
impl<const O: usize, const S: bool> HalfOrOne for Fixed<O, S> {
    const HALF_OR_ONE: Self = if Self::FRACTION_BITS == 0 { Self::ONE } else { Self::HALF };
}
impl<const O: usize, const S: bool> MinusHalf for Fixed<O, S> {
    const MINUS_HALF: Self = Self((-Self::SCALE / 2) as Raw);
}
impl<const O: usize, const S: bool> MinusOne for Fixed<O, S> {
    const MINUS_ONE: Self = Self((-Self::SCALE) as Raw);
}
impl<const O: usize, const S: bool> Neg for Fixed<O, S> {
    type Output = Self;
    fn neg(self) -> Self {
        if self.has_nan_encoding() {
            Self::nan_result()
        } else {
            Self::encode_magnitude(self.numerator().unsigned_abs(), self.numerator() >= 0)
        }
    }
}
impl<const O: usize, const S: bool> Abs for Fixed<O, S> {
    type Output = Self;
    fn abs(self) -> Self {
        if self < Self::ZERO { -self } else { self }
    }
}

// Finite operands use pairs of 64-bit limbs where a product needs more than
// one word. IEEE arithmetic handles special operands and zero divisors.
impl<const O: usize, const S: bool> Fixed<O, S> {
    fn add_finite(a: i64, b: i64) -> Self {
        match a.checked_add(b) {
            Some(n) => Self::encode(n),
            None => Self::encode_magnitude(u64::MAX, a < 0),
        }
    }
    fn sub_finite(a: i64, b: i64) -> Self {
        match a.checked_sub(b) {
            Some(n) => Self::encode(n),
            None => Self::encode_magnitude(u64::MAX, a < 0),
        }
    }
    fn mul_finite(a: i64, b: i64) -> Self {
        let product = Wide::mul(a.unsigned_abs(), b.unsigned_abs());
        let (quotient, overflow) = product.div_u64(Self::SCALE as u64);
        Self::encode_wide(Wide { hi: u64::from(overflow), lo: quotient }, (a < 0) != (b < 0))
    }
    fn div_finite(a: i64, b: i64) -> Self {
        let dividend = Wide::mul(a.unsigned_abs(), Self::SCALE as u64);
        let (quotient, overflow) = dividend.div_u64(b.unsigned_abs());
        Self::encode_wide(Wide { hi: u64::from(overflow), lo: quotient }, (a < 0) != (b < 0))
    }
}
macro_rules! binary {
    ($op:ident, $method:ident, $assign:ident, $update:ident, $symbol:tt, $finite:ident, $zero_divisor:expr) => {
        impl<const O: usize, const S: bool> $op for Fixed<O, S> {
            type Output = Self;
            fn $method(self, rhs: Self) -> Self {
                if $zero_divisor && !S && rhs.0 == 0 {
                    panic!("division by zero in a finite-only fixed float");
                }
                if !self.is_finite() || !rhs.is_finite() || ($zero_divisor && rhs.0 == 0) {
                    return Self::from_real(self.real() $symbol rhs.real());
                }
                Self::$finite(self.numerator(), rhs.numerator())
            }
        }
        impl<const O: usize, const S: bool> $assign for Fixed<O, S> {
            fn $update(&mut self, rhs: Self) { *self = *self $symbol rhs; }
        }
    };
}
binary!(Add, add, AddAssign, add_assign, +, add_finite, false);
binary!(Sub, sub, SubAssign, sub_assign, -, sub_finite, false);
binary!(Mul, mul, MulAssign, mul_assign, *, mul_finite, false);
binary!(Div, div, DivAssign, div_assign, /, div_finite, true);
impl<const O: usize, const S: bool> Rem for Fixed<O, S> {
    type Output = Self;
    fn rem(self, rhs: Self) -> Self {
        if !self.is_finite() || rhs.has_nan_encoding() || rhs == Self::ZERO {
            Self::nan_result()
        } else if !rhs.is_finite() {
            self
        } else if rhs.numerator() == -1 {
            Self::ZERO
        } else {
            Self::encode(self.numerator() % rhs.numerator())
        }
    }
}
impl<const O: usize, const S: bool> RemAssign for Fixed<O, S> {
    fn rem_assign(&mut self, rhs: Self) {
        *self = *self % rhs;
    }
}

impl<const O: usize, const S: bool> RemEuclid for Fixed<O, S> {
    type Output = Self;
    fn rem_euclid(self, rhs: Self) -> Self {
        let rem = self % rhs;
        if rem < Self::ZERO && rhs.is_finite() {
            Self::encode_magnitude(rhs.numerator().unsigned_abs() - rem.numerator().unsigned_abs(), false)
        } else if rem < Self::ZERO {
            rhs.abs()
        } else {
            rem
        }
    }
}
impl<const O: usize, const S: bool> Sum for Fixed<O, S> {
    fn sum<I: Iterator<Item = Self>>(it: I) -> Self {
        it.fold(Self::ZERO, Add::add)
    }
}
impl<const O: usize, const S: bool> Product for Fixed<O, S> {
    fn product<I: Iterator<Item = Self>>(it: I) -> Self {
        it.fold(Self::ONE, Mul::mul)
    }
}
impl<const O: usize, const S: bool> Min for Fixed<O, S> {
    fn min(self, rhs: Self) -> Self {
        if self <= rhs || rhs.has_nan_encoding() { self } else { rhs }
    }
}
impl<const O: usize, const S: bool> Max for Fixed<O, S> {
    fn max(self, rhs: Self) -> Self {
        if self >= rhs || rhs.has_nan_encoding() { self } else { rhs }
    }
}
impl<const O: usize, const S: bool> Lerp<Self> for Fixed<O, S> {
    type Output = Self;
    fn lerp_unclamped(self, dest: Self, coef: Self) -> Self {
        if coef == Self::ZERO {
            return self;
        }
        if coef == Self::ONE {
            return dest;
        }
        if self.is_finite() && dest.is_finite() && coef.is_finite() {
            let a = SignedWide {
                magnitude: Wide::mul(self.numerator().unsigned_abs(), Self::SCALE as u64),
                negative: self.numerator() < 0,
            };
            let mut neg_start = SignedWide::from_i64(self.numerator());
            neg_start.negative = !neg_start.negative;
            let delta = SignedWide::from_i64(dest.numerator()).add(neg_start);
            let term = SignedWide {
                magnitude: Wide::mul(delta.magnitude.lo, coef.numerator().unsigned_abs()),
                negative: delta.negative != (coef.numerator() < 0),
            };
            let sum = a.add(term);
            let (quotient, overflow) = sum.magnitude.div_u64(Self::SCALE as u64);
            return Self::encode_wide(Wide { hi: u64::from(overflow), lo: quotient }, sum.negative);
        }
        self + (dest - self) * coef
    }
}
