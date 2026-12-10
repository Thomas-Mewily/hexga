use super::*;

/*
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
/// To avoid any problem, avoid NaN value.
///
/// The Hash implementation treats all NaN values as equal for hashing purposes (impl detail/can be changed),
/// so different NaN patterns (signaling NaN, quiet NaN, payloads) will all collide to the same hash value.
pub struct OrderedFloat<F>(pub F);

map_on_float!(
    ($type_name: tt) =>
    {
        impl Eq for OrderedFloat<$type_name> {}
    }
);

impl Hash for OrderedFloat<f32>
{
    fn hash<H: Hasher>(&self, state: &mut H)
    {
        match self.0.classify()
        {
            std::num::FpCategory::Nan =>
            {
                // All NaN values hash to the same value
                0x7fc00000u32.hash(state); // Canonical NaN bits
            }
            std::num::FpCategory::Infinite =>
            {
                // Distinguish between +inf and -inf
                if self.0.is_sign_positive()
                {
                    0x7f800000u32.hash(state); // +inf
                }
                else
                {
                    0xff800000u32.hash(state); // -inf
                }
            }
            std::num::FpCategory::Zero =>
            {
                // +0.0 and -0.0 hash to the same value
                0x00000000u32.hash(state); // +0
            }
            std::num::FpCategory::Normal | std::num::FpCategory::Subnormal =>
            {
                // Normal and subnormal numbers: preserve sign
                let bits = self.0.to_bits();
                bits.hash(state);
            }
        }
    }
}

impl Hash for OrderedFloat<f64>
{
    fn hash<H: Hasher>(&self, state: &mut H)
    {
        match self.0.classify()
        {
            std::num::FpCategory::Nan =>
            {
                // All NaN values hash to the same value
                0x7ff8000000000000u64.hash(state); // Canonical NaN bits
            }
            std::num::FpCategory::Infinite =>
            {
                // Distinguish between +inf and -inf
                if self.0.is_sign_positive()
                {
                    0x7ff0000000000000u64.hash(state); // +inf
                }
                else
                {
                    0xfff0000000000000u64.hash(state); // -inf
                }
            }
            std::num::FpCategory::Zero =>
            {
                // +0.0 and -0.0 hash to the same value
                0x0000000000000000u64.hash(state); // +0
            }
            std::num::FpCategory::Normal | std::num::FpCategory::Subnormal =>
            {
                // Normal and subnormal numbers: preserve sign
                let bits = self.0.to_bits();
                bits.hash(state);
            }
        }
    }
}
*/

/// Trigonometric and inverse trigonometric functions for floating point-like values.
pub trait Trigo<T> {
    /// Computes the sine of a number (in radians).
    ///
    /// # Unspecified precision
    ///
    /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
    /// can even differ within the same execution from one invocation to the next.
    ///
    /// # Examples
    ///
    /// ```
    /// let x = std::f32::consts::FRAC_PI_2;
    ///
    /// let abs_difference = (x.sin() - 1.0).abs();
    ///
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[must_use]
    fn sin(self) -> T;
    /// Computes the cosine of a number (in radians).
    ///
    /// # Unspecified precision
    ///
    /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
    /// can even differ within the same execution from one invocation to the next.
    ///
    /// # Examples
    ///
    /// ```
    /// let x = 2.0 * std::f32::consts::PI;
    ///
    /// let abs_difference = (x.cos() - 1.0).abs();
    ///
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[must_use]
    fn cos(self) -> T;
    /// Computes the tangent of a number (in radians).
    ///
    /// # Unspecified precision
    ///
    /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
    /// can even differ within the same execution from one invocation to the next.
    /// This function currently corresponds to the `tanf` from libc on Unix and
    /// Windows. Note that this might change in the future.
    ///
    /// # Examples
    ///
    /// ```
    /// let x = std::f32::consts::FRAC_PI_4;
    /// let abs_difference = (x.tan() - 1.0).abs();
    ///
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[must_use]
    fn tan(self) -> T;
    /// Computes the cotangent of a number (in radians).
    ///
    /// Defined as `1 / tan(x)` or equivalently `cos(x) / sin(x)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hexga_number::prelude::*;
    ///
    /// let x = std::f32::consts::FRAC_PI_4; // 45°
    ///
    /// let abs_difference = (x.cot() - 1.0).abs();
    ///
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[must_use]
    fn cot(self) -> T;
    /// Hyperbolic sine function.
    ///
    /// # Unspecified precision
    ///
    /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
    /// can even differ within the same execution from one invocation to the next.
    /// This function currently corresponds to the `sinhf` from libc on Unix
    /// and Windows. Note that this might change in the future.
    ///
    /// # Examples
    ///
    /// ```
    /// let e = std::f32::consts::E;
    /// let x = 1.0f32;
    ///
    /// let f = x.sinh();
    /// // Solving sinh() at 1 gives `(e^2-1)/(2e)`
    /// let g = ((e * e) - 1.0) / (2.0 * e);
    /// let abs_difference = (f - g).abs();
    ///
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[must_use]
    fn sinh(self) -> T;
    /// Hyperbolic cosine function.
    ///
    /// # Unspecified precision
    ///
    /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
    /// can even differ within the same execution from one invocation to the next.
    /// This function currently corresponds to the `coshf` from libc on Unix
    /// and Windows. Note that this might change in the future.
    ///
    /// # Examples
    ///
    /// ```
    /// let e = std::f32::consts::E;
    /// let x = 1.0f32;
    /// let f = x.cosh();
    /// // Solving cosh() at 1 gives this result
    /// let g = ((e * e) + 1.0) / (2.0 * e);
    /// let abs_difference = (f - g).abs();
    ///
    /// // Same result
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[must_use]
    fn cosh(self) -> T;
    /// Hyperbolic tangent function.
    ///
    /// # Unspecified precision
    ///
    /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
    /// can even differ within the same execution from one invocation to the next.
    /// This function currently corresponds to the `tanhf` from libc on Unix
    /// and Windows. Note that this might change in the future.
    ///
    /// # Examples
    ///
    /// ```
    /// let e = std::f32::consts::E;
    /// let x = 1.0f32;
    ///
    /// let f = x.tanh();
    /// // Solving tanh() at 1 gives `(1 - e^(-2))/(1 + e^(-2))`
    /// let g = (1.0 - e.powi(-2)) / (1.0 + e.powi(-2));
    /// let abs_difference = (f - g).abs();
    ///
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[must_use]
    fn tanh(self) -> T;
    /// Computes the sine and cosine of an angle in radians, in that order.
    fn sin_cos(self) -> (T, T);

    /// Computes the arcsine of a number. Return value is in radians in
    /// the range [-pi/2, pi/2] or NaN if the number is outside the range
    /// [-1, 1].
    ///
    /// # Unspecified precision
    ///
    /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
    /// can even differ within the same execution from one invocation to the next.
    /// This function currently corresponds to the `asinf` from libc on Unix
    /// and Windows. Note that this might change in the future.
    ///
    /// # Examples
    ///
    /// ```
    /// let f = std::f32::consts::FRAC_PI_2;
    ///
    /// // asin(sin(pi/2))
    /// let abs_difference = (f.sin().asin() - std::f32::consts::FRAC_PI_2).abs();
    ///
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[must_use]
    fn asin(self) -> T;
    /// Computes the arccosine of a number. Return value is in radians in
    /// the range [0, pi] or NaN if the number is outside the range
    /// [-1, 1].
    ///
    /// # Unspecified precision
    ///
    /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
    /// can even differ within the same execution from one invocation to the next.
    /// This function currently corresponds to the `acosf` from libc on Unix
    /// and Windows. Note that this might change in the future.
    ///
    /// # Examples
    ///
    /// ```
    /// let f = std::f32::consts::FRAC_PI_4;
    ///
    /// // acos(cos(pi/4))
    /// let abs_difference = (f.cos().acos() - std::f32::consts::FRAC_PI_4).abs();
    ///
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[must_use]
    fn acos(self) -> T;
    /// Computes the arctangent of a number. Return value is in radians in the
    /// range [-pi/2, pi/2];
    ///
    /// # Unspecified precision
    ///
    /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
    /// can even differ within the same execution from one invocation to the next.
    /// This function currently corresponds to the `atanf` from libc on Unix
    /// and Windows. Note that this might change in the future.
    ///
    /// # Examples
    ///
    /// ```
    /// let f = 1.0f32;
    ///
    /// // atan(tan(1))
    /// let abs_difference = (f.tan().atan() - 1.0).abs();
    ///
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[must_use]
    fn atan(self) -> T;
    /// Computes the four quadrant arctangent of `self` (`y`) and `other` (`x`) in radians.
    ///
    /// * `x = 0`, `y = 0`: `0`
    /// * `x >= 0`: `arctan(y/x)` -> `[-pi/2, pi/2]`
    /// * `y >= 0`: `arctan(y/x) + pi` -> `(pi/2, pi]`
    /// * `y < 0`: `arctan(y/x) - pi` -> `(-pi, -pi/2)`
    ///
    /// # Unspecified precision
    ///
    /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
    /// can even differ within the same execution from one invocation to the next.
    /// This function currently corresponds to the `atan2f` from libc on Unix
    /// and Windows. Note that this might change in the future.
    ///
    /// # Examples
    ///
    /// ```
    /// // Positive angles measured counter-clockwise
    /// // from positive x axis
    /// // -pi/4 radians (45 deg clockwise)
    /// let x1 = 3.0f32;
    /// let y1 = -3.0f32;
    ///
    /// // 3pi/4 radians (135 deg counter-clockwise)
    /// let x2 = -3.0f32;
    /// let y2 = 3.0f32;
    ///
    /// let abs_difference_1 = (y1.atan2(x1) - (-std::f32::consts::FRAC_PI_4)).abs();
    /// let abs_difference_2 = (y2.atan2(x2) - (3.0 * std::f32::consts::FRAC_PI_4)).abs();
    ///
    /// assert!(abs_difference_1 <= f32::EPSILON);
    /// assert!(abs_difference_2 <= f32::EPSILON);
    /// ```
    #[must_use]
    fn atan2(self, other: Self) -> T;
}
/// Non official constants of the floats, used to implement generic code (angle, color, easing...).
///
/// Not in the prelude. Reachable through a [`Floating`] bound.
#[doc(hidden)]
pub trait FloatConst: Sized + One + MinusOne + Two + Half + MinusHalf {
    /// 3.
    #[doc(hidden)]
    const THREE: Self;
    /// 6.
    #[doc(hidden)]
    const SIX: Self;
    /// 60.
    #[doc(hidden)]
    const SIXTY: Self;
    /// 24.
    #[doc(hidden)]
    const TWENTY_FOUR: Self;
    /// 4.
    #[doc(hidden)]
    const FOUR: Self;
    /// 8.
    #[doc(hidden)]
    const EIGHT: Self;
    /// 10.
    #[doc(hidden)]
    const TEN: Self;
    /// 16.
    #[doc(hidden)]
    const SIXTEEN: Self;
    /// 20.
    #[doc(hidden)]
    const TWENTY: Self;

    #[doc(hidden)]
    const ANGLE_ZERO_RADIAN: Self;
    #[doc(hidden)]
    const ANGLE_FULL_RADIAN: Self;
    #[doc(hidden)]
    const ANGLE_HALF_RADIAN: Self;
    #[doc(hidden)]
    const ANGLE_FLAT_RADIAN: Self;
    #[doc(hidden)]
    const ANGLE_RIGHT_RADIAN: Self;

    #[doc(hidden)]
    const ANGLE_ZERO_DEGREE: Self;
    #[doc(hidden)]
    const ANGLE_FULL_DEGREE: Self;
    #[doc(hidden)]
    const ANGLE_HALF_DEGREE: Self;
    #[doc(hidden)]
    const ANGLE_FLAT_DEGREE: Self = Self::ANGLE_HALF_DEGREE;
    #[doc(hidden)]
    const ANGLE_RIGHT_DEGREE: Self;

    #[doc(hidden)]
    const ANGLE_ZERO_TURN: Self;
    #[doc(hidden)]
    const ANGLE_FULL_TURN: Self;
    #[doc(hidden)]
    const ANGLE_HALF_TURN: Self;
    #[doc(hidden)]
    const ANGLE_FLAT_TURN: Self = Self::ANGLE_HALF_TURN;
    #[doc(hidden)]
    const ANGLE_RIGHT_TURN: Self;

    #[doc(hidden)]
    const COLOR_30_DIV_360: Self;
    #[doc(hidden)]
    const COLOR_60_DIV_360: Self;
    #[doc(hidden)]
    const COLOR_90_DIV_360: Self;
    #[doc(hidden)]
    const COLOR_120_DIV_360: Self;
    #[doc(hidden)]
    const COLOR_150_DIV_360: Self;
    #[doc(hidden)]
    const COLOR_180_DIV_360: Self;
    #[doc(hidden)]
    const COLOR_210_DIV_360: Self;
    #[doc(hidden)]
    const COLOR_240_DIV_360: Self;
    #[doc(hidden)]
    const COLOR_270_DIV_360: Self;
    #[doc(hidden)]
    const COLOR_300_DIV_360: Self;
    #[doc(hidden)]
    const COLOR_330_DIV_360: Self;

    // Constants of the easing functions, see <https://easings.net>
    #[doc(hidden)]
    const EASING_BACK_C1: Self;
    #[doc(hidden)]
    const EASING_BACK_C2: Self;
    #[doc(hidden)]
    const EASING_BACK_C3: Self;
    #[doc(hidden)]
    const EASING_BOUNCE_N1: Self;
    #[doc(hidden)]
    const EASING_BOUNCE_D1: Self;
    #[doc(hidden)]
    const EASING_BOUNCE_LIMIT_3: Self;
    #[doc(hidden)]
    const EASING_BOUNCE_OFFSET_1: Self;
    #[doc(hidden)]
    const EASING_BOUNCE_OFFSET_2: Self;
    #[doc(hidden)]
    const EASING_BOUNCE_OFFSET_3: Self;
    #[doc(hidden)]
    const EASING_BOUNCE_ADD_1: Self;
    #[doc(hidden)]
    const EASING_BOUNCE_ADD_2: Self;
    #[doc(hidden)]
    const EASING_BOUNCE_ADD_3: Self;
    #[doc(hidden)]
    const EASING_ELASTIC_C4: Self;
    #[doc(hidden)]
    const EASING_ELASTIC_C5: Self;
    #[doc(hidden)]
    const EASING_ELASTIC_IN_OFFSET: Self;
    #[doc(hidden)]
    const EASING_ELASTIC_OUT_OFFSET: Self;
    #[doc(hidden)]
    const EASING_ELASTIC_IN_OUT_OFFSET: Self;
}

/// Floating-point operations for types with or without special values.
///
/// The func impl and documentation are copied from the Rust std because those are the same function, generalized in this trait
pub trait Floating: FloatConst + PrimitiveSigned + CastPrimitive + Pow<Self, Output = Self> + ClampUnit + Lerp<Self> + Trigo<Self> {
    /// Archimedes' constant (π)
    const PI: Self;

    /// `2.0 * PI`
    const TWO_PI: Self;
    /// `0.5 * PI`
    const HALF_PI: Self;


    /// Returns the square root of a number.
    ///
    /// Returns NaN for a negative input when the type supports NaN. A finite-only
    /// implementation may reject that input instead.
    ///
    /// # Precision
    ///
    /// The result of this operation is guaranteed to be the rounded
    /// infinite-precision result. It is specified by IEEE 754 as `squareRoot`
    /// and guaranteed not to change.
    ///
    /// # Examples
    ///
    /// ```
    /// let positive = 4.0_f32;
    /// let negative = -4.0_f32;
    /// let negative_zero = -0.0_f32;
    ///
    /// assert_eq!(positive.sqrt(), 2.0);
    /// assert!(negative.sqrt().is_nan());
    /// assert!(negative_zero.sqrt() == negative_zero);
    /// ```
    #[must_use]
    fn sqrt(self) -> Self;

    /// Computes the absolute value of `self`.
    ///
    /// This function always returns the precise result.
    ///
    /// # Examples
    ///
    /// ```
    /// let x = 3.5_f32;
    /// let y = -3.5_f32;
    ///
    /// assert_eq!(x.abs(), x);
    /// assert_eq!(y.abs(), -y);
    ///
    /// assert!(f32::NAN.abs().is_nan());
    /// ```
    #[must_use]
    fn fract(self) -> Self;

    /// Returns a number that represents the sign of `self`.
    ///
    /// - `1.0` if the number is positive, `+0.0` or positive infinity
    /// - `-1.0` if the number is negative, `-0.0` or negative infinity
    /// - NaN if the type supports NaN and the number is NaN
    ///
    /// # Examples
    ///
    /// ```
    /// let f = 3.5_f32;
    ///
    /// assert_eq!(f.signum(), 1.0);
    /// assert_eq!(f32::NEG_INFINITY.signum(), -1.0);
    ///
    /// assert!(f32::NAN.signum().is_nan());
    /// ```
    #[must_use]
    fn signum(self) -> Self;

    /// Returns a number composed of the magnitude of `self` and the sign of
    /// `sign`.
    ///
    /// Equal to `self` if the sign of `self` and `sign` are the same, otherwise equal to `-self`.
    /// If `self` is a NaN, then a NaN with the same payload as `self` and the sign bit of `sign` is
    /// returned.
    ///
    /// If `sign` is a NaN, then this operation will still carry over its sign into the result. Note
    /// that IEEE 754 doesn't assign any meaning to the sign bit in case of a NaN, and as Rust
    /// doesn't guarantee that the bit pattern of NaNs are conserved over arithmetic operations, the
    /// result of `copysign` with `sign` being a NaN might produce an unexpected or non-portable
    /// result. See the [specification of NaN bit patterns](primitive@f32#nan-bit-patterns) for more
    /// info.
    ///
    /// # Examples
    ///
    /// ```
    /// let f = 3.5_f32;
    ///
    /// assert_eq!(f.copysign(0.42), 3.5_f32);
    /// assert_eq!(f.copysign(-0.42), -3.5_f32);
    /// assert_eq!((-f).copysign(0.42), 3.5_f32);
    /// assert_eq!((-f).copysign(-0.42), -3.5_f32);
    ///
    /// assert!(f32::NAN.copysign(1.0).is_nan());
    /// ```
    #[must_use]
    fn copysign(self, sign: Self) -> Self;

    /*
    /// Raises a number to a floating point power.
    ///
    /// # Unspecified precision
    ///
    /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
    /// can even differ within the same execution from one invocation to the next.
    ///
    /// # Examples
    ///
    /// ```
    /// let x = 2.0_f32;
    /// let abs_difference = (x.powf(2.0) - (x * x)).abs();
    ///
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[must_use]
    fn pow(self, n: Self) -> Self;
    */

    /// Returns `e^(self)`, (the exponential function).
    ///
    /// # Unspecified precision
    ///
    /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
    /// can even differ within the same execution from one invocation to the next.
    ///
    /// # Examples
    ///
    /// ```
    /// let one = 1.0f32;
    /// // e^1
    /// let e = one.exp();
    ///
    /// // ln(e) - 1 == 0
    /// let abs_difference = (e.ln() - 1.0).abs();
    ///
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[must_use]
    fn exp(self) -> Self;

    /// Returns `2^(self)`.
    ///
    /// # Unspecified precision
    ///
    /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
    /// can even differ within the same execution from one invocation to the next.
    ///
    /// # Examples
    ///
    /// ```
    /// let f = 2.0f32;
    ///
    /// // 2^2 - 4 == 0
    /// let abs_difference = (f.exp2() - 4.0).abs();
    ///
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[must_use]
    fn exp2(self) -> Self;

    /// Returns the natural logarithm of the number.
    ///
    /// # Unspecified precision
    ///
    /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
    /// can even differ within the same execution from one invocation to the next.
    ///
    /// # Examples
    ///
    /// ```
    /// let one = 1.0f32;
    /// // e^1
    /// let e = one.exp();
    ///
    /// // ln(e) - 1 == 0
    /// let abs_difference = (e.ln() - 1.0).abs();
    ///
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[must_use]
    fn ln(self) -> Self;

    /// Returns the logarithm of the number with respect to an arbitrary base.
    ///
    /// The result might not be correctly rounded owing to implementation details;
    /// `self.log2()` can produce more accurate results for base 2, and
    /// `self.log10()` can produce more accurate results for base 10.
    ///
    /// # Unspecified precision
    ///
    /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
    /// can even differ within the same execution from one invocation to the next.
    ///
    /// # Examples
    ///
    /// ```
    /// let five = 5.0f32;
    ///
    /// // log5(5) - 1 == 0
    /// let abs_difference = (five.log(5.0) - 1.0).abs();
    ///
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[must_use]
    fn log(self, base: Self) -> Self;

    /// Returns the base 2 logarithm of the number.
    ///
    /// # Unspecified precision
    ///
    /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
    /// can even differ within the same execution from one invocation to the next.
    ///
    /// # Examples
    ///
    /// ```
    /// let two = 2.0f32;
    ///
    /// // log2(2) - 1 == 0
    /// let abs_difference = (two.log2() - 1.0).abs();
    ///
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[must_use]
    fn log2(self) -> Self;

    /// Returns the base 10 logarithm of the number.
    ///
    /// # Unspecified precision
    ///
    /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
    /// can even differ within the same execution from one invocation to the next.
    ///
    /// # Examples
    ///
    /// ```
    /// let ten = 10.0f32;
    ///
    /// // log10(10) - 1 == 0
    /// let abs_difference = (ten.log10() - 1.0).abs();
    ///
    /// assert!(abs_difference <= f32::EPSILON);
    /// ```
    #[must_use]
    fn log10(self) -> Self;

    /// between [0., 1.]
    fn normalize(self) -> Self
    where
        Self: One,
    {
        self.min_partial(Self::ONE).max_partial(Self::ZERO)
    }

    fn floor(self) -> Self;
    fn round(self) -> Self;
    fn ceil(self) -> Self;

    fn trunc(self) -> Self;

    fn total_cmp(&self, other: &Self) -> ::std::cmp::Ordering;

    fn round_toward_zero(self) -> Self
    where
        Self: PositiveOrNegative,
    {
        if self.is_positive_or_zero() {
            self.floor()
        } else {
            self.ceil()
        }
    }
    fn round_away_from_zero(self) -> Self
    where
        Self: PositiveOrNegative,
    {
        if self.is_positive_or_zero() {
            self.ceil()
        } else {
            self.floor()
        }
    }
}

/// Floating-point constants including NaN and signed infinities.
pub trait FloatingConst: FloatConst + Infinity + MinusInfinity + NaNValue {}

impl<T> FloatingConst for T where T: FloatConst + Infinity + MinusInfinity + NaNValue {}

/// A [`Floating`] type with NaN and signed infinities.
pub trait Float: Floating + FloatingConst {}

impl<T> Float for T where T: Floating + FloatingConst {}

macro_rules! impl_floating_number {
    ($primitive_name: ident) => {
        impl Trigo<$primitive_name> for $primitive_name {
            /// Computes the sine of a number (in radians).
            ///
            /// # Unspecified precision
            ///
            /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
            /// can even differ within the same execution from one invocation to the next.
            ///
            /// # Examples
            ///
            /// ```
            /// let x = std::f32::consts::FRAC_PI_2;
            ///
            /// let abs_difference = (x.sin() - 1.0).abs();
            ///
            /// assert!(abs_difference <= f32::EPSILON);
            /// ```
            fn sin(self) -> $primitive_name {
                self.sin()
            }
            /// Computes the cosine of a number (in radians).
            ///
            /// # Unspecified precision
            ///
            /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
            /// can even differ within the same execution from one invocation to the next.
            ///
            /// # Examples
            ///
            /// ```
            /// let x = 2.0 * std::f32::consts::PI;
            ///
            /// let abs_difference = (x.cos() - 1.0).abs();
            ///
            /// assert!(abs_difference <= f32::EPSILON);
            /// ```
            fn cos(self) -> $primitive_name {
                self.cos()
            }
            /// Computes the tangent of a number (in radians).
            ///
            /// # Unspecified precision
            ///
            /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
            /// can even differ within the same execution from one invocation to the next.
            /// This function currently corresponds to the `tanf` from libc on Unix and
            /// Windows. Note that this might change in the future.
            ///
            /// # Examples
            ///
            /// ```
            /// let x = std::f32::consts::FRAC_PI_4;
            /// let abs_difference = (x.tan() - 1.0).abs();
            ///
            /// assert!(abs_difference <= f32::EPSILON);
            /// ```
            fn tan(self) -> $primitive_name {
                self.tan()
            }
            /// Computes the cotangent of a number (in radians).
            ///
            /// Defined as `1 / tan(x)` or equivalently `cos(x) / sin(x)`.
            ///
            /// # Examples
            ///
            /// ```
            /// use hexga_number::prelude::*;
            ///
            /// let x = std::f32::consts::FRAC_PI_4; // 45°
            ///
            /// let abs_difference = (x.cot() - 1.0).abs();
            ///
            /// assert!(abs_difference <= f32::EPSILON);
            /// ```
            fn cot(self) -> $primitive_name {
                <$primitive_name as One>::ONE / self.tan()
            }
            /// Hyperbolic sine function.
            ///
            /// # Unspecified precision
            ///
            /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
            /// can even differ within the same execution from one invocation to the next.
            /// This function currently corresponds to the `sinhf` from libc on Unix
            /// and Windows. Note that this might change in the future.
            ///
            /// # Examples
            ///
            /// ```
            /// let e = std::f32::consts::E;
            /// let x = 1.0f32;
            ///
            /// let f = x.sinh();
            /// // Solving sinh() at 1 gives `(e^2-1)/(2e)`
            /// let g = ((e * e) - 1.0) / (2.0 * e);
            /// let abs_difference = (f - g).abs();
            ///
            /// assert!(abs_difference <= f32::EPSILON);
            /// ```
            fn sinh(self) -> $primitive_name {
                self.sinh()
            }
            /// Hyperbolic cosine function.
            ///
            /// # Unspecified precision
            ///
            /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
            /// can even differ within the same execution from one invocation to the next.
            /// This function currently corresponds to the `coshf` from libc on Unix
            /// and Windows. Note that this might change in the future.
            ///
            /// # Examples
            ///
            /// ```
            /// let e = std::f32::consts::E;
            /// let x = 1.0f32;
            /// let f = x.cosh();
            /// // Solving cosh() at 1 gives this result
            /// let g = ((e * e) + 1.0) / (2.0 * e);
            /// let abs_difference = (f - g).abs();
            ///
            /// // Same result
            /// assert!(abs_difference <= f32::EPSILON);
            /// ```
            fn cosh(self) -> $primitive_name {
                self.cosh()
            }
            /// Hyperbolic tangent function.
            ///
            /// # Unspecified precision
            ///
            /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
            /// can even differ within the same execution from one invocation to the next.
            /// This function currently corresponds to the `tanhf` from libc on Unix
            /// and Windows. Note that this might change in the future.
            ///
            /// # Examples
            ///
            /// ```
            /// let e = std::f32::consts::E;
            /// let x = 1.0f32;
            ///
            /// let f = x.tanh();
            /// // Solving tanh() at 1 gives `(1 - e^(-2))/(1 + e^(-2))`
            /// let g = (1.0 - e.powi(-2)) / (1.0 + e.powi(-2));
            /// let abs_difference = (f - g).abs();
            ///
            /// assert!(abs_difference <= f32::EPSILON);
            /// ```
            fn tanh(self) -> $primitive_name {
                self.tanh()
            }
            fn sin_cos(self) -> ($primitive_name, $primitive_name) {
                self.sin_cos()
            }

            /// Computes the arcsine of a number. Return value is in radians in
            /// the range [-pi/2, pi/2] or NaN if the number is outside the range
            /// [-1, 1].
            ///
            /// # Unspecified precision
            ///
            /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
            /// can even differ within the same execution from one invocation to the next.
            /// This function currently corresponds to the `asinf` from libc on Unix
            /// and Windows. Note that this might change in the future.
            ///
            /// # Examples
            ///
            /// ```
            /// let f = std::f32::consts::FRAC_PI_2;
            ///
            /// // asin(sin(pi/2))
            /// let abs_difference = (f.sin().asin() - std::f32::consts::FRAC_PI_2).abs();
            ///
            /// assert!(abs_difference <= f32::EPSILON);
            /// ```
            fn asin(self) -> $primitive_name {
                self.asin()
            }
            /// Computes the arccosine of a number. Return value is in radians in
            /// the range [0, pi] or NaN if the number is outside the range
            /// [-1, 1].
            ///
            /// # Unspecified precision
            ///
            /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
            /// can even differ within the same execution from one invocation to the next.
            /// This function currently corresponds to the `acosf` from libc on Unix
            /// and Windows. Note that this might change in the future.
            ///
            /// # Examples
            ///
            /// ```
            /// let f = std::f32::consts::FRAC_PI_4;
            ///
            /// // acos(cos(pi/4))
            /// let abs_difference = (f.cos().acos() - std::f32::consts::FRAC_PI_4).abs();
            ///
            /// assert!(abs_difference <= f32::EPSILON);
            /// ```
            fn acos(self) -> $primitive_name {
                self.acos()
            }
            /// Computes the arctangent of a number. Return value is in radians in the
            /// range [-pi/2, pi/2];
            ///
            /// # Unspecified precision
            ///
            /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
            /// can even differ within the same execution from one invocation to the next.
            /// This function currently corresponds to the `atanf` from libc on Unix
            /// and Windows. Note that this might change in the future.
            ///
            /// # Examples
            ///
            /// ```
            /// let f = 1.0f32;
            ///
            /// // atan(tan(1))
            /// let abs_difference = (f.tan().atan() - 1.0).abs();
            ///
            /// assert!(abs_difference <= f32::EPSILON);
            /// ```
            fn atan(self) -> $primitive_name {
                self.atan()
            }
            /// Computes the four quadrant arctangent of `self` (`y`) and `other` (`x`) in radians.
            ///
            /// * `x = 0`, `y = 0`: `0`
            /// * `x >= 0`: `arctan(y/x)` -> `[-pi/2, pi/2]`
            /// * `y >= 0`: `arctan(y/x) + pi` -> `(pi/2, pi]`
            /// * `y < 0`: `arctan(y/x) - pi` -> `(-pi, -pi/2)`
            ///
            /// # Unspecified precision
            ///
            /// The precision of this function is non-deterministic. This means it varies by platform, Rust version, and
            /// can even differ within the same execution from one invocation to the next.
            /// This function currently corresponds to the `atan2f` from libc on Unix
            /// and Windows. Note that this might change in the future.
            ///
            /// # Examples
            ///
            /// ```
            /// // Positive angles measured counter-clockwise
            /// // from positive x axis
            /// // -pi/4 radians (45 deg clockwise)
            /// let x1 = 3.0f32;
            /// let y1 = -3.0f32;
            ///
            /// // 3pi/4 radians (135 deg counter-clockwise)
            /// let x2 = -3.0f32;
            /// let y2 = 3.0f32;
            ///
            /// let abs_difference_1 = (y1.atan2(x1) - (-std::f32::consts::FRAC_PI_4)).abs();
            /// let abs_difference_2 = (y2.atan2(x2) - (3.0 * std::f32::consts::FRAC_PI_4)).abs();
            ///
            /// assert!(abs_difference_1 <= f32::EPSILON);
            /// assert!(abs_difference_2 <= f32::EPSILON);
            /// ```
            fn atan2(self, other: Self) -> $primitive_name {
                self.atan2(other)
            }
        }

        impl FloatConst for $primitive_name {
            const THREE: Self = 3.0;
            const SIX: Self = 6.0;
            const TWENTY_FOUR: Self = 24.;
            const SIXTY: Self = 60.;
            const FOUR: Self = 4.;
            const EIGHT: Self = 8.;
            const TEN: Self = 10.;
            const SIXTEEN: Self = 16.;
            const TWENTY: Self = 20.;

            const ANGLE_ZERO_RADIAN: Self = 0.;
            const ANGLE_FULL_RADIAN: Self = std::$primitive_name::consts::TAU;
            const ANGLE_HALF_RADIAN: Self = std::$primitive_name::consts::PI;
            const ANGLE_FLAT_RADIAN: Self = std::$primitive_name::consts::PI;
            const ANGLE_RIGHT_RADIAN: Self = std::$primitive_name::consts::FRAC_PI_2;
            const ANGLE_ZERO_DEGREE: Self = 0.;
            const ANGLE_ZERO_TURN: Self = 0.;
            const ANGLE_FULL_DEGREE: Self = 360.;
            const ANGLE_HALF_DEGREE: Self = 180.;
            const ANGLE_RIGHT_DEGREE: Self = 90.;
            const ANGLE_FULL_TURN: Self = Self::ONE;
            const ANGLE_HALF_TURN: Self = 0.5;
            const ANGLE_RIGHT_TURN: Self = 0.25;

            const COLOR_30_DIV_360: Self = 30. / 360.;
            const COLOR_60_DIV_360: Self = 60. / 360.;
            const COLOR_90_DIV_360: Self = 90. / 360.;
            const COLOR_120_DIV_360: Self = 120. / 360.;
            const COLOR_150_DIV_360: Self = 150. / 360.;
            const COLOR_180_DIV_360: Self = 180. / 360.;
            const COLOR_210_DIV_360: Self = 210. / 360.;
            const COLOR_240_DIV_360: Self = 240. / 360.;
            const COLOR_270_DIV_360: Self = 270. / 360.;
            const COLOR_300_DIV_360: Self = 300. / 360.;
            const COLOR_330_DIV_360: Self = 330. / 360.;

            const EASING_BACK_C1: Self = 1.70158;
            const EASING_BACK_C2: Self = Self::EASING_BACK_C1 * 1.525;
            const EASING_BACK_C3: Self = Self::EASING_BACK_C1 + 1.;
            const EASING_BOUNCE_N1: Self = 7.5625;
            const EASING_BOUNCE_D1: Self = 2.75;
            const EASING_BOUNCE_LIMIT_3: Self = 2.5;
            const EASING_BOUNCE_OFFSET_1: Self = 1.5;
            const EASING_BOUNCE_OFFSET_2: Self = 2.25;
            const EASING_BOUNCE_OFFSET_3: Self = 2.625;
            const EASING_BOUNCE_ADD_1: Self = 0.75;
            const EASING_BOUNCE_ADD_2: Self = 0.9375;
            const EASING_BOUNCE_ADD_3: Self = 0.984375;
            const EASING_ELASTIC_C4: Self = std::$primitive_name::consts::TAU / 3.;
            const EASING_ELASTIC_C5: Self = std::$primitive_name::consts::TAU / 4.5;
            const EASING_ELASTIC_IN_OFFSET: Self = 10.75;
            const EASING_ELASTIC_OUT_OFFSET: Self = 0.75;
            const EASING_ELASTIC_IN_OUT_OFFSET: Self = 11.125;
        }

        impl Floating for $primitive_name {
            #[inline(always)]
            fn floor(self) -> Self {
                Self::floor(self)
            }
            #[inline(always)]
            fn ceil(self) -> Self {
                Self::ceil(self)
            }
            #[inline(always)]
            fn round(self) -> Self {
                Self::round(self)
            }
            #[inline(always)]
            fn trunc(self) -> Self {
                Self::trunc(self)
            }

            const PI: Self = std::$primitive_name::consts::PI;
            const TWO_PI: Self = Self::PI * 2.;
            const HALF_PI: Self = Self::PI * 0.5;

            fn sqrt(self) -> Self {
                self.sqrt()
            }

            fn fract(self) -> Self {
                self.fract()
            }
            fn signum(self) -> Self {
                self.signum()
            }
            fn copysign(self, sign: Self) -> Self {
                self.copysign(sign)
            }

            //fn pow(self, n: Self) -> Self { self.powf(n) }

            fn exp(self) -> Self {
                self.exp()
            }
            fn exp2(self) -> Self {
                self.exp2()
            }

            fn ln(self) -> Self {
                self.ln()
            }
            fn log(self, base: Self) -> Self {
                self.log(base)
            }

            fn log2(self) -> Self {
                self.log2()
            }
            fn log10(self) -> Self {
                self.log10()
            }

            fn total_cmp(&self, other: &Self) -> ::std::cmp::Ordering {
                self.total_cmp(other)
            }
        }

    };
}
map_on_float!(impl_floating_number);
