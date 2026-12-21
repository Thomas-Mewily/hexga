use super::*;

// Most function are suffixed with `` like min, max, clamp, because there are already defiend in [std::cmp::Ord] and I don't want to fully qualify them...

/// Max function in a component way.
pub trait Max {
    /// Max function in a component way.
    fn max(self, other: Self) -> Self;
}

/// Max function in a component way.
pub fn max<S>(a: S, b: S) -> S
where
    S: Max,
{
    a.max(b)
}

map_on_integer!(
    ($type_name: tt) =>
    {
        impl Max for $type_name
        {
            #[inline(always)]
            fn max(self, other: Self) -> Self { Ord::max(self, other) }
        }
    }
);
map_on_float!(
    ($type_name: tt) =>
    {
        impl Max for $type_name
        {
            #[inline(always)]
            fn max(self, other: Self) -> Self { Self::max(self, other) }
        }
    }
);
impl Max for bool {
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        self | other
    }
}

impl<S> Max for S
where
    S: MapZip,
    S::Item: Max,
{
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        self.map_with(other, Max::max)
    }
}

/// Min function in a component way.
pub trait Min {
    /// Min function in a component way.
    fn min(self, other: Self) -> Self;
}
/// Min function in a component way.
pub fn min<S>(a: S, b: S) -> S
where
    S: Min,
{
    a.min(b)
}

map_on_integer!(
    ($type_name: tt) =>
    {
        impl Min for $type_name
        {
            #[inline(always)]
            fn min(self, other: Self) -> Self { Ord::min(self, other) }
        }
    }
);
map_on_float!(
    ($type_name: tt) =>
    {
        impl Min for $type_name
        {
            #[inline(always)]
            fn min(self, other: Self) -> Self { Self::min(self, other) }
        }
    }
);
impl Min for bool {
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        self & other
    }
}

impl<S> Min for S
where
    S: MapZip,
    S::Item: Min,
{
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        self.map_with(other, Min::min)
    }
}

/// Clamp function in a component way between Zero..=One
pub trait ClampUnit: Clamp + Zero + One {
    /// Clamp self between `Zero..=One` in a component way
    fn clamp_unit(self) -> Self;
}
impl<C> ClampUnit for C
where
    C: Clamp + Zero + One,
{
    fn clamp_unit(self) -> Self {
        self.clamp(zero(), one())
    }
}
/// Clamp self between `Zero..=One` in a component way
pub fn clamp_unit<S>(value: S) -> S
where
    S: ClampUnit,
{
    value.clamp_unit()
}

// TODO: ClampInterval ? fn clamp<R>(self, range: R); 3.clamp(0..=10); 3.clamp(Union([0..2, 6..10]);
/// Clamp in a component way
pub trait Clamp {
    /// Clamp self between `min..=max` in a component way
    fn clamp(self, min: Self, max: Self) -> Self;
}
/// Clamp self between `min..=max` in a component way
pub fn clamp<S>(value: S, min: S, max: S) -> S
where
    S: Clamp,
{
    value.clamp(min, max)
}

impl<T> Clamp for T
where
    T: Min + Max,
{
    fn clamp(self, min_val: Self, max_val: Self) -> Self {
        self.max(min_val).min(max_val)
    }
}

/// Clamp the value inside the `from` range, and linearly map it from `from` range to `to` range.
pub fn remap<T>(value: T, from: std::ops::Range<T>, to: std::ops::Range<T>) -> T
where
    T: Arithmetic + Clamp,
{
    value.remap(from, to)
}

/// Remap a value inside a Range to another Range
pub trait Remap: Sized {
    /// Clamp the value inside the `from` range, and linearly map it from `from` range to `to` range.
    fn remap(self, from: std::ops::Range<Self>, to: std::ops::Range<Self>) -> Self
    where
        Self: Clamp;

    /// Linearly map the value from `from` range to `to` range.
    fn remap_unchecked(self, from: std::ops::Range<Self>, to: std::ops::Range<Self>) -> Self;
}
impl<T> Remap for T
where
    T: Arithmetic,
{
    fn remap(self, from: std::ops::Range<Self>, to: std::ops::Range<Self>) -> Self
    where
        Self: Clamp,
    {
        self.clamp(from.start, from.end).remap_unchecked(from, to)
    }

    fn remap_unchecked(self, from: Range<Self>, to: Range<Self>) -> Self {
        to.start + (to.end - to.start) * ((self - from.start) / (from.end - from.start))
    }
}

/*
/// Mix function in a component way. Same as [`Lerp`]
pub trait Mix<C /*= float*/>: Sized
where
    C: Float,
{
    /// Mix function in a component way. Same as [`Lerp::lerp`].
    ///
    /// The coef is clamped between `0.0..1.`
    ///
    /// 0. => self,
    /// 1. => dest.
    fn mix(self, dest: Self, coef: C) -> Self { self.mix_unchecked(dest, coef.clamp_partial(zero(), one())) }

    /// Mix function in a component way. Same as [`Lerp::lerp_unclamped`].
    ///
    /// The coef is **not** clamped between `0.0..1.`
    ///
    /// 0. => self,
    /// 1. => dest.
    fn mix_unchecked(self, dest: Self, coef: C) -> Self;
}
*/

/// Evaluates something at the coef `t`, like an easing.
pub trait EvalWithCoef<C>: Sized {
    type Output;

    /// `coef` is clamped to `0..=1`.
    fn eval(self, coef: C) -> Self::Output
    where
        C: ClampUnit,
    {
        self.eval_unclamped(coef.clamp_unit())
    }

    /// `coef` is not clamped.
    fn eval_unclamped(self, coef: C) -> Self::Output;
}

/// Lerp function in a component way.
pub trait Lerp<C, D = Self>: Sized {
    type Output;

    /// Lerp function in a component way.
    ///
    /// The coef is clamped between `0.0..1.`
    ///
    /// `0. => self`, `1. => dest`.
    fn lerp(self, dest: D, coef: C) -> Self::Output
    where
        C: ClampUnit,
    {
        self.lerp_unclamped(dest, coef.clamp_unit())
    }

    /// Lerp function in a component way.
    ///
    /// The coef is **not** clamped between `0.0..1.`
    ///
    /// `0. => self`, `1. => dest`.
    fn lerp_unclamped(self, dest: D, coef: C) -> Self::Output;
}

//impl<T,C> Lerp<C> for T where T: Mix<C>, C: Float {}

/*
/// Mix function in a component way. Same as [`Lerp::lerp`].
///
/// The coef is clamped between `0.0..1.`
///
/// 0. => self,
/// 1. => dest.
pub fn mix<S, F>(src: S, dest: S, coef: F) -> S
where
    S: Mix<F>,
    F: Float,
{
    src.mix(dest, coef)
}
*/

/// Lerp function in a component way.
///
/// The coef is clamped between `0.0..1.`
///
/// `0. => self`, `1. => dest`.
pub fn lerp<S, F>(src: S, dest: S, coef: F) -> S::Output
where
    S: Lerp<F>,
    F: Float,
{
    src.lerp(dest, coef)
}

/// Lerp function in a component way.
///
/// The coef is **not** clamped between `0.0..1.`
///
/// `0. => self`, `1. => dest`.
pub fn lerp_unclamped<S, F>(src: S, dest: S, coef: F) -> S::Output
where
    S: Lerp<F>,
    F: Float,
{
    src.lerp_unclamped(dest, coef)
}

map_on_number_and_bool!(
    ($type_name: tt) =>
    {
        impl<F> Lerp<F> for $type_name where F: Float
        {
            type Output = Self;
            fn lerp_unclamped(self, dest: Self, coef: F) -> Self
            {
                let src  = F::cast_from(self);
                let dest = F::cast_from(dest);
                let r = src * (F::ONE - coef) + dest * coef;
                r.cast_into()
            }
        }
    }
);
impl<S, F> Lerp<F> for S
where
    S: MapZip,
    S::Item: Lerp<F, Output = S::Item>,
    F: Copy,
{
    type Output = S;
    fn lerp_unclamped(self, dest: Self, coef: F) -> Self {
        self.map_with(dest, |a, b| a.lerp_unclamped(b, coef))
    }
}

/// Not a NaN or an infinity, in a component way: every component is finite. Always true for an integer.
///
/// Generic friendly: unlike comparing with [`NaNValue::NAN`] (a NaN is equal to nothing), also works for a NaN.
/// Works on anything [`Map`] whose items are [`IsFinite`]: an array, a `Vec`, a `Vector`, a `Rect` (its position
/// and its size), a `Matrix`, a `Grid`...
pub trait IsFinite: Sized {
    /// Every component is finite (not a NaN or an infinity).
    fn is_finite(self) -> bool;
    /// At least one component is a NaN or an infinity.
    #[inline(always)]
    fn is_not_finite(self) -> bool {
        !self.is_finite()
    }
}
/// Every component is finite (not a NaN or an infinity). Always true for an integer.
pub fn is_finite<S>(value: S) -> bool
where
    S: IsFinite,
{
    value.is_finite()
}
map_on_integer!(
    ($primitive_name: ty) =>
    {
        impl IsFinite for $primitive_name
        {
            #[inline(always)]
            fn is_finite(self) -> bool { true }
        }
    }
);
map_on_float!(
    ($primitive_name: ty) =>
    {
        impl IsFinite for $primitive_name
        {
            #[inline(always)]
            fn is_finite(self) -> bool { <$primitive_name>::is_finite(self) }
        }
    }
);
impl<T: IsFinite> IsFinite for Wrapping<T> {
    #[inline(always)]
    fn is_finite(self) -> bool {
        self.0.is_finite()
    }
}
impl<T: IsFinite> IsFinite for Saturating<T> {
    #[inline(always)]
    fn is_finite(self) -> bool {
        self.0.is_finite()
    }
}
impl<S> IsFinite for S
where
    S: Map,
    S::Item: IsFinite + Clone,
{
    /// Every item is finite.
    fn is_finite(self) -> bool {
        let mut finite = true;
        let _ = self.map(|item| {
            // `Map` gives the items by value and wants them back: checks a clone (a copy for a number or a vector).
            finite = finite && item.clone().is_finite();
            item
        });
        finite
    }
}

/// Abs function in a component way
pub trait Abs {
    type Output;
    /// Absolute value in a component way.
    ///
    /// ## Overflow behavior
    /// The absolute value of `iX::MIN` cannot be represented as an `iX`, and attempting to calculate it will cause an overflow.
    /// This means that code in debug mode will trigger a panic on this case and optimized code will return `iX::MIN` without a panic.
    fn abs(self) -> Self::Output;
}
map_on_integer_unsigned!(
    ($primitive_name: ty) =>
    {
        impl Abs for $primitive_name
        {
            type Output = Self;
            #[inline(always)]
            fn abs(self) -> Self { self }
        }
        /*
        impl Abs for Saturating<$primitive_name>
        {
            type Output = Self;
            #[inline(always)]
            fn abs(self) -> Self { self }
        }
        impl Abs for Wrapping<$primitive_name>
        {
            type Output = Self;
            #[inline(always)]
            fn abs(self) -> Self { self }
        }*/
    }
);
map_on_integer_signed!(
    ($primitive_name: ty) =>
    {
        impl Abs for $primitive_name
        {
            type Output = Self;
            #[inline(always)]
            fn abs(self) -> Self { self.abs() }
        }
        /*
        impl Abs for Saturating<$primitive_name>
        {
            type Output = Self;
            #[inline(always)]
            fn abs(self) -> Self { Self::abs(self) }
        }
        impl Abs for Wrapping<$primitive_name>
        {
            type Output = Self;
            // TODO: replace it by Wrapping<$primitive_name>::abs once stabilized
            #[inline(always)]
            fn abs(self) -> Self { if self.is_max() { Self(<$primitive_name>::MIN) } else { Self(<$primitive_name>::abs(self.0)) } }
        }
        */
    }
);
map_on_float!(
    ($primitive_name: ty) =>
    {
        impl Abs for $primitive_name
        {
            type Output = Self;
            #[inline(always)]
            fn abs(self) -> Self { self.abs() }
        }
    }
);
impl<T> Abs for Saturating<T>
where
    T: Abs,
{
    type Output = Saturating<T::Output>;
    #[inline(always)]
    fn abs(self) -> Self::Output {
        Saturating(self.0.abs())
    }
}
impl<T> Abs for Wrapping<T>
where
    T: Abs,
{
    type Output = Wrapping<T::Output>;
    #[inline(always)]
    fn abs(self) -> Self::Output {
        Wrapping(self.0.abs())
    }
}
impl Abs for bool {
    type Output = Self;
    #[inline(always)]
    fn abs(self) -> Self {
        self
    }
}
impl<S> Abs for S
where
    S: MapInto,
    S::Item: Abs,
{
    type Output = S::WithType<<S::Item as Abs>::Output>;
    fn abs(self) -> Self::Output {
        self.map_into(Abs::abs)
    }
}

/// Absolute value in a component way.
///
/// ## Overflow behavior
/// The absolute value of `iX::MIN` cannot be represented as an `iX`, and attempting to calculate it will cause an overflow.
/// This means that code in debug mode will trigger a panic on this case and optimized code will return `iX::MIN` without a panic.
pub fn abs<S>(value: S) -> S::Output
where
    S: Abs,
{
    value.abs()
}

#[macro_export]
macro_rules! impl_number_basic_trait {
    () => {
        // NOTE: Most of these function clash with at least 2 traits (ex: max() is defined in the [`std::cmp::Ord`] (non component wise) and also in [`crate::Max`] (component wise)
        // Redefining them here and redirecting them to the correct trait avoid the need to fully qualify the method with the trait in order to call it

        /// Max function in a component way
        pub fn max(self, other: Self) -> Self
        where
            Self: $crate::Max,
        {
            $crate::Max::max(self, other)
        }

        /// Min function in a component way
        pub fn min(self, other: Self) -> Self
        where
            Self: $crate::Min,
        {
            $crate::Min::min(self, other)
        }

        /// Absolute value in a component way.
        ///
        /// ## Overflow behavior
        /// The absolute value of `iX::MIN` cannot be represented as an `iX`, and attempting to calculate it will cause an overflow.
        /// This means that code in debug mode will trigger a panic on this case and optimized code will return `iX::MIN` without a panic.
        pub fn abs(self) -> <Self as $crate::Abs>::Output
        where
            Self: $crate::Abs,
        {
            $crate::Abs::abs(self)
        }

        /// Mix function in a component way.
        ///
        /// The coef is clamped between `0.0..1.`
        ///
        /// 0. => self,
        /// 1. => dest.
        pub fn lerp<C>(self, other: Self, coef: C) -> <Self as Lerp<C>>::Output
        where
            Self: $crate::Lerp<C>,
            C: $crate::Float,
        {
            $crate::Lerp::lerp(self, other, coef)
        }

        /// Mix function in a component way.
        ///
        /// The coef is **not** clamped between `0.0..1.`
        ///
        /// 0. => self,
        /// 1. => dest.
        pub fn lerp_unclamped<C>(self, other: Self, coef: C) -> <Self as Lerp<C>>::Output
        where
            Self: $crate::Lerp<C>,
            C: $crate::Float,
        {
            $crate::Lerp::lerp_unclamped(self, other, coef)
        }

        /// Clamp function in a component way
        ///
        /// Clamps self between min_val and max_val (inclusive)
        pub fn clamp(self, min_val: Self, max_val: Self) -> Self
        where
            Self: $crate::Clamp,
        {
            $crate::Clamp::clamp(self, min_val, max_val)
        }
    };
}

/// `self ^ exp`
pub trait Pow<Exp = Self> {
    type Output;
    // Raises a number to a power.
    fn pow(self, exp: Exp) -> Self::Output;
}

map_on_integer!(($primitive_name: ty) =>
{
    impl Pow for $primitive_name
    {
        type Output = Self;
        fn pow(self, exp: Self) -> Self::Output { self.pow(exp as _) }
    }
});

map_on_float!(($primitive_name: ty) =>
{
    impl Pow for $primitive_name
    {
        type Output = Self;
        fn pow(self, exp: Self) -> Self::Output { self.powf(exp) }
    }
});

/// `self *= 1 - rate`.
pub trait Decay<Rate = Self> {
    type Output;
    /// Applies `rate` once: `self *= 1 - rate`.
    fn decay(self, rate: Rate) -> Self::Output;
}

impl<T, Rate> Decay<Rate> for T
where
    T: One + Sub<Rate> + Mul<<T as Sub<Rate>>::Output>,
{
    type Output = <T as Mul<<T as Sub<Rate>>::Output>>::Output;

    #[inline]
    fn decay(self, rate: Rate) -> Self::Output {
        self * (T::ONE - rate)
    }
}

impl<T> Pow for Wrapping<T>
where
    T: Pow,
{
    type Output = Wrapping<T::Output>;
    fn pow(self, rhs: Self) -> Self::Output {
        Wrapping(self.0.pow(rhs.0))
    }
}
impl<T> Pow for Saturating<T>
where
    T: Pow,
{
    type Output = Saturating<T::Output>;
    fn pow(self, rhs: Self) -> Self::Output {
        Saturating(self.0.pow(rhs.0))
    }
}

pub trait RemEuclid<Rhs = Self> {
    type Output;

    /// Calculates the least nonnegative remainder of `self` when divided by `rhs`.
    ///
    /// This is done as if by the Euclidean division algorithm – given `r = self.rem_euclid(rhs)`, the result satisfies
    /// `self = rhs * self.div_euclid(rhs) + r` and `0 <= r < abs(rhs)`.
    ///
    ///
    /// # Panics
    ///
    /// This function can panic on integer if `rhs` is zero, or if any overflow occur.
    fn rem_euclid(self, rhs: Rhs) -> Self::Output;

    // Todo: enable it when TryMap will be available
    // Checked Euclidean modulo. Computes `self.rem_euclid(rhs)`, returning `None` if `rhs == 0`.
    //fn checked_rem_euclid(self, rhs: Rhs) -> Option<Self::Output>;
}

map_on_integer!(($primitive_name: ty) =>
{
    impl RemEuclid for $primitive_name
    {
        type Output = Self;
        fn rem_euclid(self, rhs: Self) -> Self::Output { self.rem_euclid(rhs) }
        //fn checked_rem_euclid(self, rhs: Self) -> Option<Self::Output> { self.checked_rem_euclid(rhs) }
    }
});

map_on_float!(($primitive_name: ty) =>
{
    impl RemEuclid for $primitive_name
    {
        type Output = Self;
        fn rem_euclid(self, rhs: Self) -> Self::Output { self.rem_euclid(rhs) }
        //fn checked_rem_euclid(self, rhs: Self) -> Option<Self::Output> { if rhs == 0.0 || rhs.is_nan() { None } else { Some(self.rem_euclid(rhs)) } }
    }
});

impl<T> RemEuclid for Wrapping<T>
where
    T: RemEuclid,
{
    type Output = Wrapping<T::Output>;
    fn rem_euclid(self, rhs: Self) -> Self::Output {
        Wrapping(self.0.rem_euclid(rhs.0))
    }
    //fn checked_rem_euclid(self, rhs: Self) -> Option<Self::Output> { self.0.checked_rem_euclid(rhs.0).map(|v| Wrapping(v)) }
}
impl<T> RemEuclid for Saturating<T>
where
    T: RemEuclid,
{
    type Output = Saturating<T::Output>;
    fn rem_euclid(self, rhs: Self) -> Self::Output {
        Saturating(self.0.rem_euclid(rhs.0))
    }
    //fn checked_rem_euclid(self, rhs: Self) -> Option<Self::Output> { self.0.checked_rem_euclid(rhs.0).map(|v| Saturating(v)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_test() {
        assert_eq!(max(1, 2), 2);
        assert_eq!(max(2, 1), 2);
        assert_eq!(max([1, 10], [4, 5]), [4, 10]);
        assert_eq!(max([10, 1], [5, 4]), [10, 4]);
    }

    #[test]
    fn min_test() {
        assert_eq!(min(1, 2), 1);
        assert_eq!(min(2, 1), 1);
        assert_eq!(min([1, 10], [4, 5]), [1, 5]);
        assert_eq!(min([10, 1], [5, 4]), [5, 1]);
    }

    #[test]
    fn mix_test() {
        assert_eq!(lerp(0., 1., 0.), 0.);
        assert_eq!(lerp(0., 1., 0.5), 0.5);
        assert_eq!(lerp(0., 1., 1.), 1.);

        assert_eq!(lerp(0., 100., 0.), 0.);
        assert_eq!(lerp(0., 100., 1.), 100.);

        assert_eq!(lerp(1., 0., 0.), 1.);
        assert_eq!(lerp(1., 0., 0.5), 0.5);
        assert_eq!(lerp(1., 0., 1.), 0.);

        assert_eq!(lerp([1., 2.], [4., 8.], 0.5), [2.5, 5.]);
    }

    #[test]
    fn abs_test() {
        assert_eq!(abs(-2), 2);
        assert_eq!(abs(u8::MAX), u8::MAX);
        assert_eq!(abs(i8::MAX), i8::MAX);
        assert_eq!(abs(i8::MIN + 1), i8::MAX);
        assert_eq!(abs(i8::MIN + 1), i8::MAX);
    }

    #[test]
    fn is_finite_test() {
        assert!(is_finite(1.5));
        assert!(!is_finite(f32::NAN));
        assert!(!is_finite(f64::NEG_INFINITY));
        assert!(is_finite(i8::MIN));
        assert!(is_finite([1., 2.]));
        assert!(!is_finite([1., f32::INFINITY]));
        assert!(is_finite([[1, 2], [3, 4]]));
        assert!(!is_finite(vec![0.5, f64::NAN]));
        assert!(is_finite(Vec::<f32>::new()));
        assert!(!is_finite(vec![vec![1.], vec![f64::NAN]]));
    }

    #[test]
    fn clamp_test() {
        assert_eq!(clamp(5, 0, 10), 5);
        assert_eq!(clamp(-5, 0, 10), 0);
        assert_eq!(clamp(15, 0, 10), 10);
        assert_eq!(clamp(0, 0, 10), 0);
        assert_eq!(clamp(10, 0, 10), 10);

        assert_eq!(clamp(2.5, 1.0, 3.0), 2.5);
        assert_eq!(clamp(0.5, 1.0, 3.0), 1.0);
        assert_eq!(clamp(3.5, 1.0, 3.0), 3.0);

        assert_eq!(clamp([1, 5, 10], [2, 3, 8], [4, 7, 12]), [2, 5, 10]);
        assert_eq!(clamp([0, 2, 15], [1, 1, 10], [3, 5, 20]), [1, 2, 15]);

        assert_eq!(clamp(true, false, true), true);
        assert_eq!(clamp(true, false, false), false);
        assert_eq!(clamp(false, true, true), true);
        assert_eq!(clamp(false, false, false), false);
    }
}
