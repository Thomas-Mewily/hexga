impl<const O: usize, const S: bool> PrimitiveType for Fixed<O, S> {
    const PRIMITIVE_TYPE: NumberType = NumberType::Float;
}
impl<const O: usize, const S: bool> OverflowBehavior for Fixed<O, S> {
    const OVERFLOW_BEHAVIOR: OverflowPolicy = if S {
        OverflowPolicy::None
    } else {
        OverflowPolicy::Saturating
    };
}
impl<const O: usize, const S: bool> Unit for Fixed<O, S> {
    type Precision = Self;
    fn inner_value(self) -> Self {
        self
    }
    fn from_inner_value(value: Self) -> Self {
        value
    }
}
impl<const O: usize, const S: bool> RangeDefault for Fixed<O, S> {
    const RANGE_MIN: Self = Self::ZERO;
    const RANGE_MAX: Self = Self::ONE;
    const RANGE: Self = Self::ONE;
    const RANGE_HALF: Self = Self::HALF;
}

macro_rules! conversion_methods {
    ($ty:ty, $trait:ident, $cast:ident, $range:ident) => {
        impl<const O: usize, const S: bool> $trait for Fixed<O, S> {
            type Output = $ty;
            fn $cast(self) -> $ty {
                self.cast_into()
            }
            fn $range(self) -> $ty {
                self.cast_range_into()
            }
        }
        impl<const O: usize, const S: bool> From<$ty> for Fixed<O, S> {
            fn from(value: $ty) -> Self {
                Self::cast_from(value)
            }
        }
    };
}

macro_rules! integer_cast {
    ($ty:ty, $trait:ident, $cast:ident, $range:ident, $signed:expr) => {
        conversion_methods!($ty, $trait, $cast, $range);
        impl<const O: usize, const S: bool> CastFrom<$ty> for Fixed<O, S> {
            fn cast_from(n: $ty) -> Self {
                let negative = $signed && (n as i64) < 0;
                let magnitude = if negative { (n as i64).unsigned_abs() } else { n as u64 };
                Self::encode_wide(Wide::mul(magnitude, Self::SCALE as u64), negative)
            }
        }
        impl<const O: usize, const S: bool> CastRangeFrom<$ty> for Fixed<O, S> {
            fn cast_range_from(n: $ty) -> Self {
                let negative = $signed && (n as i64) < 0;
                let magnitude = if negative { (n as i64).unsigned_abs() } else { n as u64 };
                let (quotient, overflow) = Wide::mul(magnitude, Self::SCALE as u64).div_u64(<$ty>::MAX as u64);
                Self::encode_wide(Wide { hi: u64::from(overflow), lo: quotient }, negative)
            }
        }
        impl<const O: usize, const S: bool> CastFrom<Fixed<O, S>> for $ty {
            fn cast_from(n: Fixed<O, S>) -> Self {
                if !n.is_finite() {
                    return if n.has_nan_encoding() {
                        0
                    } else if n.numerator() < 0 {
                        Self::MIN
                    } else {
                        Self::MAX
                    };
                }
                let upper = i64::try_from(Self::MAX).unwrap_or(i64::MAX);
                Ord::clamp(n.numerator() / Fixed::<O, S>::SCALE, Self::MIN as i64, upper) as Self
            }
        }
        impl<const O: usize, const S: bool> CastRangeFrom<Fixed<O, S>> for $ty {
            fn cast_range_from(n: Fixed<O, S>) -> Self {
                if !n.is_finite() {
                    return if n.has_nan_encoding() {
                        0
                    } else if n.numerator() < 0 {
                        Self::MIN
                    } else {
                        Self::MAX
                    };
                }
                let negative = n.numerator() < 0;
                let (magnitude, overflow) = Wide::mul(n.numerator().unsigned_abs(), Self::MAX as u64)
                    .div_u64(Fixed::<O, S>::SCALE as u64);
                let limit = if negative { (Self::MIN as i64).unsigned_abs() } else { Self::MAX as u64 };
                let magnitude = if overflow { limit } else { Ord::min(magnitude, limit) };
                if negative {
                    (0u64.wrapping_sub(magnitude) as i64) as Self
                } else {
                    magnitude as Self
                }
            }
        }
    };
}
integer_cast!(i8, ToI8, to_i8, to_i8_range, true);
integer_cast!(i16, ToI16, to_i16, to_i16_range, true);
integer_cast!(i32, ToI32, to_i32, to_i32_range, true);
integer_cast!(i64, ToI64, to_i64, to_i64_range, true);
integer_cast!(isize, ToISize, to_isize, to_isize_range, true);
integer_cast!(u8, ToU8, to_u8, to_u8_range, false);
integer_cast!(u16, ToU16, to_u16, to_u16_range, false);
integer_cast!(u32, ToU32, to_u32, to_u32_range, false);
integer_cast!(u64, ToU64, to_u64, to_u64_range, false);
integer_cast!(usize, ToUSize, to_usize, to_usize_range, false);

macro_rules! float_cast {
    ($ty:ty, $trait:ident, $cast:ident, $range:ident) => {
        conversion_methods!($ty, $trait, $cast, $range);
        impl<const O: usize, const S: bool> CastFrom<$ty> for Fixed<O, S> {
            fn cast_from(n: $ty) -> Self {
                Self::from_real(n as Real)
            }
        }
        impl<const O: usize, const S: bool> CastFrom<Fixed<O, S>> for $ty {
            fn cast_from(n: Fixed<O, S>) -> Self {
                n.real() as Self
            }
        }
        impl<const O: usize, const S: bool> Lerp<$ty> for Fixed<O, S> {
            type Output = Self;
            fn lerp_unclamped(self, dest: Self, coef: $ty) -> Self {
                let coef = coef as Real;
                if coef == 0.0 {
                    return self;
                }
                if coef == 1.0 {
                    return dest;
                }
                let fixed_coef = Self::from_real(coef);
                if fixed_coef.is_finite() && fixed_coef.real() == coef {
                    return self.lerp_unclamped(dest, fixed_coef);
                }
                Self::from_real(self.real() + (dest.real() - self.real()) * coef)
            }
        }
    };
}
float_cast!(f32, ToF32, to_f32, to_f32_range);
float_cast!(f64, ToF64, to_f64, to_f64_range);

conversion_methods!(bool, ToBool, to_bool, to_bool_range);
impl<const O: usize, const S: bool> CastFrom<bool> for Fixed<O, S> {
    fn cast_from(value: bool) -> Self {
        if value { Self::ONE } else { Self::ZERO }
    }
}
impl<const O: usize, const S: bool> CastFrom<Fixed<O, S>> for bool {
    fn cast_from(n: Fixed<O, S>) -> Self {
        !n.has_nan_encoding() && n.numerator() >= (Fixed::<O, S>::SCALE + 1) / 2
    }
}
macro_rules! normalized_cast {
    ($ty:ty) => {
        impl<const O: usize, const S: bool> CastRangeFrom<$ty> for Fixed<O, S> {
            fn cast_range_from(n: $ty) -> Self {
                Self::cast_from(n)
            }
        }
        impl<const O: usize, const S: bool> CastRangeFrom<Fixed<O, S>> for $ty {
            fn cast_range_from(n: Fixed<O, S>) -> Self {
                Self::cast_from(n)
            }
        }
    };
}
normalized_cast!(bool);
normalized_cast!(f32);
normalized_cast!(f64);

impl<const O: usize, const P: usize, const S: bool, const SRC: bool> CastFrom<Fixed<P, SRC>> for Fixed<O, S> {
    fn cast_from(n: Fixed<P, SRC>) -> Self {
        if !n.is_finite() {
            return Self::from_real(n.real());
        }
        let (quotient, overflow) = Wide::mul(n.numerator().unsigned_abs(), Self::SCALE as u64)
            .div_u64(Fixed::<P, SRC>::SCALE as u64);
        Self::encode_wide(Wide { hi: u64::from(overflow), lo: quotient }, n.numerator() < 0)
    }
}

impl<const O: usize, const S: bool> fmt::Display for Fixed<O, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.is_finite() {
            return fmt::Display::fmt(&self.real(), f);
        }
        crate::format_decimal(self.numerator(), Self::SCALE, f)
    }
}
