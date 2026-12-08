use super::*;

/// Define the `0` representation : The absorbing element of the multiplication such that `x * X::ZERO = X::ZERO`
pub trait Zero: Sized {
    /// The absorbing element of the multiplication such that `x * X::ZERO = X::ZERO`
    const ZERO: Self;
    #[inline(always)]
    fn zero() -> Self {
        Self::ZERO
    }

    #[inline(always)]
    fn set_zero(&mut self) -> &mut Self {
        *self = Self::ZERO;
        self
    }

    #[inline(always)]
    fn is_zero(&self) -> bool
    where
        Self: PartialEq<Self>,
    {
        self == &Self::ZERO
    }
    #[inline(always)]
    fn is_not_zero(&self) -> bool
    where
        Self: PartialEq<Self>,
    {
        !self.is_zero()
    }
}
pub const fn zero<T: Zero>() -> T {
    T::ZERO
}
map_on_number!(($primitive_name: ty) => { impl Zero for $primitive_name { const ZERO : Self = 0 as Self; } });

impl<T> Zero for Wrapping<T>
where
    T: Zero,
{
    const ZERO: Self = Wrapping(T::ZERO);
}
impl<T> Zero for Saturating<T>
where
    T: Zero,
{
    const ZERO: Self = Saturating(T::ZERO);
}

impl<T, const N: usize> Zero for [T; N]
where
    T: Zero,
{
    const ZERO: Self = [T::ZERO; N];
}
/// An empty vector: like an array of zeros, but of length 0 (the length of a constant can't be chosen).
impl<T> Zero for Vec<T>
where
    T: Zero,
{
    const ZERO: Self = Vec::new();
}
impl Zero for bool {
    const ZERO: Self = false;
}

pub trait ZeroIter {
    fn all_zero(&self) -> bool;
    fn all_non_zero(&self) -> bool;

    fn any_zero(&self) -> bool;
    fn any_non_zero(&self) -> bool;
}
impl<T, Z> ZeroIter for T
where
    for<'a> &'a T: IntoIterator<Item = &'a Z>,
    Z: Zero + PartialEq,
{
    fn all_zero(&self) -> bool {
        self.into_iter().all(|v| v.is_zero())
    }
    fn all_non_zero(&self) -> bool {
        self.into_iter().all(|v| v.is_not_zero())
    }

    fn any_zero(&self) -> bool {
        self.into_iter().any(|v| v.is_zero())
    }
    fn any_non_zero(&self) -> bool {
        self.into_iter().any(|v| v.is_not_zero())
    }
}

pub trait UnwrapZero {
    type Output: Zero;
    fn unwrap_or_zero(self) -> Self::Output;
}
impl<T> UnwrapZero for Option<T>
where
    T: Zero,
{
    type Output = T;
    fn unwrap_or_zero(self) -> Self::Output {
        self.unwrap_or(T::ZERO)
    }
}
impl<T, E> UnwrapZero for Result<T, E>
where
    T: Zero,
{
    type Output = T;
    fn unwrap_or_zero(self) -> Self::Output {
        self.unwrap_or(T::ZERO)
    }
}

/// The identity value for an operation, such as composing rotations or transforms.
///
/// The value normally has the implementing type. A layout can specify the
/// identity of its associated storage type instead. Types that implement
/// [`One`] automatically use their multiplicative unit as their identity.
///
/// ```
/// use hexga_number::prelude::*;
///
/// const IDENTITY: u32 = <u32 as IdentityValue>::IDENTITY;
/// assert_eq!(IDENTITY, u32::ONE);
/// ```
pub trait IdentityValue<Value = Self> {
    const IDENTITY: Value;
}

impl<T: One> IdentityValue for T {
    const IDENTITY: Self = Self::ONE;
}

/// Define the `1` representation : The neutral element of the multiplication such that `x * X::ONE = x`
pub trait One: Sized {
    /// The neutral element of the multiplication such that `x * X::ONE = x`
    const ONE: Self;
    #[inline(always)]
    fn one() -> Self
    where
        Self: Sized,
    {
        Self::ONE
    }

    #[inline(always)]
    fn set_one(&mut self) -> &mut Self {
        *self = Self::ONE;
        self
    }

    #[inline(always)]
    fn is_one(&self) -> bool
    where
        Self: PartialEq<Self>,
    {
        self == &Self::ONE
    }
    #[inline(always)]
    fn is_not_one(&self) -> bool
    where
        Self: PartialEq<Self>,
    {
        !self.is_one()
    }
}
pub const fn one<T: One>() -> T {
    T::ONE
}

map_on_number!(($primitive_name: ty) => { impl One for $primitive_name { const ONE : Self = 1 as Self; } });

impl<T> One for Wrapping<T>
where
    T: One,
{
    const ONE: Self = Wrapping(T::ONE);
}
impl<T> One for Saturating<T>
where
    T: One,
{
    const ONE: Self = Saturating(T::ONE);
}

impl<T, const N: usize> One for [T; N]
where
    T: One,
{
    const ONE: Self = [T::ONE; N];
}
impl One for bool {
    const ONE: Self = true;
}

/// Define the `2` representation for the number
pub trait Two: Sized {
    const TWO: Self;

    #[inline(always)]
    fn two() -> Self {
        Self::TWO
    }

    #[inline(always)]
    fn is_two(&self) -> bool
    where
        Self: PartialEq<Self>,
    {
        self == &Self::two()
    }
    #[inline(always)]
    fn is_non_two(&self) -> bool
    where
        Self: PartialEq<Self>,
    {
        !self.is_two()
    }
}
map_on_number!(($primitive_name: ty) => { impl Two for $primitive_name { const TWO: Self = 2 as Self; } });

impl<T: Two> Two for Wrapping<T> {
    const TWO: Self = Wrapping(T::TWO);
}
impl<T: Two> Two for Saturating<T> {
    const TWO: Self = Saturating(T::TWO);
}
impl<T: Two, const N: usize> Two for [T; N] {
    const TWO: Self = [T::TWO; N];
}

pub trait OneIter {
    fn all_one(&self) -> bool;
    fn any_one(&self) -> bool;
}
impl<T, Z> OneIter for T
where
    for<'a> &'a T: IntoIterator<Item = &'a Z>,
    Z: One + PartialEq,
{
    fn all_one(&self) -> bool {
        self.into_iter().all(|v| v.is_one())
    }
    fn any_one(&self) -> bool {
        self.into_iter().any(|v| v.is_one())
    }
}

/// Define the `-1` representation
pub trait MinusOne: Sized {
    const MINUS_ONE: Self;

    #[inline(always)]
    fn minus_one() -> Self
    where
        Self: Sized,
    {
        Self::MINUS_ONE
    }
    #[inline(always)]
    fn set_minus_one(&mut self) -> &mut Self {
        *self = Self::MINUS_ONE;
        self
    }

    #[inline(always)]
    fn is_minus_one(&self) -> bool
    where
        Self: PartialEq<Self>,
    {
        self == &Self::MINUS_ONE
    }
    #[inline(always)]
    fn is_not_minus_one(&self) -> bool
    where
        Self: PartialEq<Self>,
    {
        !self.is_minus_one()
    }
}
pub const fn minus_one<T: MinusOne>() -> T {
    T::MINUS_ONE
}

map_on_integer_signed!(($primitive_name: ty) => { impl MinusOne for $primitive_name { const MINUS_ONE : Self = -1 as Self; } });
map_on_float!(($primitive_name: ty) => { impl MinusOne for $primitive_name { const MINUS_ONE : Self = -1 as Self; } });
impl<T> MinusOne for Wrapping<T>
where
    T: MinusOne,
{
    const MINUS_ONE: Self = Wrapping(T::MINUS_ONE);
}
impl<T> MinusOne for Saturating<T>
where
    T: MinusOne,
{
    const MINUS_ONE: Self = Saturating(T::MINUS_ONE);
}

impl<T, const N: usize> MinusOne for [T; N]
where
    T: MinusOne,
{
    const MINUS_ONE: Self = [T::MINUS_ONE; N];
}

pub trait MinusOneIter {
    fn all_minusone(&self) -> bool;
    fn any_minusone(&self) -> bool;
}
impl<T, Z> MinusOneIter for T
where
    for<'a> &'a T: IntoIterator<Item = &'a Z>,
    Z: MinusOne + PartialEq,
{
    fn all_minusone(&self) -> bool {
        self.into_iter().all(|v| v.is_minus_one())
    }
    fn any_minusone(&self) -> bool {
        self.into_iter().any(|v| v.is_minus_one())
    }
}

/// Define the `0.5` representation
pub trait Half: Sized {
    const HALF: Self;

    #[inline(always)]
    fn half() -> Self
    where
        Self: Sized,
    {
        Self::HALF
    }
    #[inline(always)]
    fn set_half(&mut self) -> &mut Self {
        *self = Self::HALF;
        self
    }

    #[inline(always)]
    fn is_half(self) -> bool
    where
        Self: PartialEq<Self>,
    {
        self == Self::HALF
    }
    #[inline(always)]
    fn is_not_half(self) -> bool
    where
        Self: PartialEq<Self>,
    {
        !self.is_half()
    }
}
pub const fn half<T: Half>() -> T {
    T::HALF
}

map_on_float!(($primitive_name: ty) => { impl Half for $primitive_name { const HALF : Self = 0.5; } });
impl<T> Half for Wrapping<T>
where
    T: Half,
{
    const HALF: Self = Wrapping(T::HALF);
}
impl<T> Half for Saturating<T>
where
    T: Half,
{
    const HALF: Self = Saturating(T::HALF);
}

impl<T, const N: usize> Half for [T; N]
where
    T: Half,
{
    const HALF: Self = [T::HALF; N];
}

/// The negative half value, available for floating-point scalars.
pub trait MinusHalf: Sized {
    const MINUS_HALF: Self;
}
map_on_float!(($primitive_name: ty) => { impl MinusHalf for $primitive_name { const MINUS_HALF: Self = -0.5; } });
impl<T: MinusHalf> MinusHalf for Wrapping<T> {
    const MINUS_HALF: Self = Wrapping(T::MINUS_HALF);
}
impl<T: MinusHalf> MinusHalf for Saturating<T> {
    const MINUS_HALF: Self = Saturating(T::MINUS_HALF);
}
impl<T: MinusHalf, const N: usize> MinusHalf for [T; N] {
    const MINUS_HALF: Self = [T::MINUS_HALF; N];
}

/// Define the `0.5` representation for float, and `1` for integer (the smallest positive step toward a half).
///
/// ```
/// use hexga_number::prelude::*;
///
/// assert_eq!(f32::HALF_OR_ONE, 0.5);
/// assert_eq!(i32::HALF_OR_ONE, 1);
/// assert_eq!(u8::HALF_OR_ONE, 1);
/// assert_eq!(<[f64; 2]>::HALF_OR_ONE, [0.5, 0.5]);
/// ```
pub trait HalfOrOne: Sized {
    const HALF_OR_ONE: Self;
}
pub const fn half_or_one<T: HalfOrOne>() -> T {
    T::HALF_OR_ONE
}

map_on_float!(($primitive_name: ty) => { impl HalfOrOne for $primitive_name { const HALF_OR_ONE : Self = 0.5; } });
map_on_integer!(($primitive_name: ty) => { impl HalfOrOne for $primitive_name { const HALF_OR_ONE : Self = 1; } });
impl<T> HalfOrOne for Wrapping<T>
where
    T: HalfOrOne,
{
    const HALF_OR_ONE: Self = Wrapping(T::HALF_OR_ONE);
}
impl<T> HalfOrOne for Saturating<T>
where
    T: HalfOrOne,
{
    const HALF_OR_ONE: Self = Saturating(T::HALF_OR_ONE);
}

impl<T, const N: usize> HalfOrOne for [T; N]
where
    T: HalfOrOne,
{
    const HALF_OR_ONE: Self = [T::HALF_OR_ONE; N];
}

/// Define the Not a Number (NaN) representation
pub trait NaNValue: Sized {
    const NAN: Self;
    #[inline(always)]
    fn is_nan(&self) -> bool
    where
        Self: PartialEq,
    {
        self == &Self::NAN
    }
    #[inline(always)]
    fn is_not_nan(&self) -> bool
    where
        Self: PartialEq,
    {
        !self.is_nan()
    }
}
map_on_float!(($primitive_name: ty) =>  { impl NaNValue for $primitive_name { const NAN : Self = Self::NAN; }};);

impl<T, const N: usize> NaNValue for [T; N]
where
    T: NaNValue,
{
    const NAN: Self = [T::NAN; N];
}

pub trait MinValue: Sized {
    const MIN: Self;
    #[inline(always)]
    fn is_min(&self) -> bool
    where
        Self: PartialEq,
    {
        self == &Self::MIN
    }
    #[inline(always)]
    fn is_not_min(&self) -> bool
    where
        Self: PartialEq,
    {
        !self.is_min()
    }
}

map_on_number!(($primitive_name: ty) => { impl MinValue for $primitive_name { const MIN : Self = Self::MIN; }});
impl MinValue for bool {
    const MIN: Self = false;
}
impl MinValue for char {
    const MIN: Self = Self::MIN;
}
impl<T> MinValue for Wrapping<T>
where
    T: MinValue,
{
    const MIN: Self = Wrapping(T::MIN);
}
impl<T> MinValue for Saturating<T>
where
    T: MinValue,
{
    const MIN: Self = Saturating(T::MIN);
}

impl<T, const N: usize> MinValue for [T; N]
where
    T: MinValue,
{
    const MIN: Self = [T::MIN; N];
}

pub trait MaxValue: Sized {
    const MAX: Self;
    #[inline(always)]
    fn is_max(&self) -> bool
    where
        Self: PartialEq,
    {
        self == &Self::MAX
    }
    #[inline(always)]
    fn is_not_max(&self) -> bool
    where
        Self: PartialEq,
    {
        !self.is_max()
    }
}
map_on_number!(($primitive_name: ty) => { impl MaxValue for $primitive_name { const MAX : Self = Self::MAX; } });
impl MaxValue for bool {
    const MAX: Self = true;
}
impl MaxValue for char {
    const MAX: Self = Self::MAX;
}
impl<T> MaxValue for Wrapping<T>
where
    T: MaxValue,
{
    const MAX: Self = Wrapping(T::MAX);
}
impl<T> MaxValue for Saturating<T>
where
    T: MaxValue,
{
    const MAX: Self = Saturating(T::MAX);
}

impl<T, const N: usize> MaxValue for [T; N]
where
    T: MaxValue,
{
    const MAX: Self = [T::MAX; N];
}

pub trait Infinity: Sized {
    const INFINITY: Self;
    #[inline(always)]
    fn is_infinity(&self) -> bool
    where
        Self: PartialEq,
    {
        self == &Self::INFINITY
    }
    #[inline(always)]
    fn is_not_infinity(&self) -> bool
    where
        Self: PartialEq,
    {
        !self.is_infinity()
    }
}
map_on_float!(($primitive_name: ty) => { impl Infinity for $primitive_name { const INFINITY : Self = Self::INFINITY; } });
impl<T> Infinity for Wrapping<T>
where
    T: Infinity,
{
    const INFINITY: Self = Wrapping(T::INFINITY);
}
impl<T> Infinity for Saturating<T>
where
    T: Infinity,
{
    const INFINITY: Self = Saturating(T::INFINITY);
}

impl<T, const N: usize> Infinity for [T; N]
where
    T: Infinity,
{
    const INFINITY: Self = [T::INFINITY; N];
}

pub trait MinusInfinity: Sized {
    const MINUS_INFINITY: Self;
    #[inline(always)]
    fn is_minus_infinity(&self) -> bool
    where
        Self: PartialEq,
    {
        self == &Self::MINUS_INFINITY
    }
    #[inline(always)]
    fn is_not_minus_infinity(&self) -> bool
    where
        Self: PartialEq,
    {
        !self.is_minus_infinity()
    }
}
map_on_float!(($primitive_name: ty) => { impl MinusInfinity for $primitive_name { const MINUS_INFINITY : Self = Self::NEG_INFINITY; } });
impl<T> MinusInfinity for Wrapping<T>
where
    T: MinusInfinity,
{
    const MINUS_INFINITY: Self = Wrapping(T::MINUS_INFINITY);
}
impl<T> MinusInfinity for Saturating<T>
where
    T: MinusInfinity,
{
    const MINUS_INFINITY: Self = Saturating(T::MINUS_INFINITY);
}

impl<T, const N: usize> MinusInfinity for [T; N]
where
    T: MinusInfinity,
{
    const MINUS_INFINITY: Self = [T::MINUS_INFINITY; N];
}

#[macro_export]
macro_rules! map_on_constant_unit {
    ($($macro_arms:tt)*) => {
        $crate::map_on!
        (
            (
                (Zero, ZERO),
                (NaNValue, NAN),
                (MinValue, MIN),
                (MaxValue, MAX),
                (Infinity, INFINITY),
                (MinusInfinity, MINUS_INFINITY)
            ),
            $($macro_arms)*
        );
    };
}

#[macro_export]
macro_rules! map_on_constant {
    ($($macro_arms:tt)*) => {
        $crate::map_on!
        (
            (
                (Zero, ZERO),
                (One, ONE),
                (Two, TWO),
                (MinusOne, MINUS_ONE),
                (Half, HALF),
                (MinusHalf, MINUS_HALF),
                (HalfOrOne, HALF_OR_ONE),
                (NaNValue, NAN),
                (MinValue, MIN),
                (MaxValue, MAX),
                (Infinity, INFINITY),
                (MinusInfinity, MINUS_INFINITY)
            ),
            $($macro_arms)*
        );
    };
}

#[macro_export]
macro_rules! map_on_constant_policy {
    ($($macro_arms:tt)*) => {
        $crate::map_on!
        (
            (
                ConstantZero,
                ConstantOne,
                ConstantMinusOne,
                ConstantHalf,
                ConstantHalfOrOne,
                ConstantNaN,
                ConstantMin,
                ConstantMax,
                ConstantInfinity,
                ConstantMinusInfinity
            ),
            $($macro_arms)*
        );
    };
}
