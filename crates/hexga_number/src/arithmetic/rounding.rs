//! Rounding to a whole number: [`Floor`], [`Ceil`], [`Round`], [`Trunc`], [`RoundTowardZero`], and [`Rounding`] to pick one with a [`RoundingMode`].
//!
//! Every primitive number has them (an integer is already whole: it stays the same), and so has anything [`Map`] whose
//! items have them: an array, a `Vec`, a `Vector`, a `Rect`, a `Matrix`, a `Grid`... rounded component by component.
use super::*;

/// The biggest whole number less than or equal to `self`, component by component.
pub trait Floor: Sized {
    fn floor(self) -> Self;
}
/// The smallest whole number greater than or equal to `self`, component by component.
pub trait Ceil: Sized {
    fn ceil(self) -> Self;
}
/// The nearest whole number, component by component. Half way is rounded away from zero.
pub trait Round: Sized {
    fn round(self) -> Self;
}
/// Removes the fractional part, component by component.
pub trait Trunc: Sized {
    fn trunc(self) -> Self;
}
/// Rounds toward zero, component by component: [`Floor`] when positive, [`Ceil`] when negative.
pub trait RoundTowardZero: Sized {
    fn round_toward_zero(self) -> Self;
}

/// How to round to a whole number.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum RoundingMode {
    /// [`Floor`]: toward minus infinity.
    Floor,
    /// [`Ceil`]: toward plus infinity.
    Ceil,
    /// [`Round`]: to the nearest, half way away from zero.
    #[default]
    Round,
    /// [`Trunc`]: removes the fractional part.
    Trunc,
    /// [`RoundTowardZero`]: [`Floor`] when positive, [`Ceil`] when negative.
    RoundTowardZero,
}

/// Every rounding, and one picked with a [`RoundingMode`].
pub trait Rounding: Floor + Ceil + Round + Trunc + RoundTowardZero {
    /// Rounds `self` with `mode`, component by component.
    #[inline(always)]
    fn round_with(self, mode: RoundingMode) -> Self {
        match mode {
            RoundingMode::Floor => self.floor(),
            RoundingMode::Ceil => self.ceil(),
            RoundingMode::Round => self.round(),
            RoundingMode::Trunc => self.trunc(),
            RoundingMode::RoundTowardZero => self.round_toward_zero(),
        }
    }
}
impl<T> Rounding for T where T: Floor + Ceil + Round + Trunc + RoundTowardZero {}

map_on_integer!(
    ($primitive_name: ty) =>
    {
        impl Floor for $primitive_name { #[inline(always)] fn floor(self) -> Self { self } }
        impl Ceil for $primitive_name { #[inline(always)] fn ceil(self) -> Self { self } }
        impl Round for $primitive_name { #[inline(always)] fn round(self) -> Self { self } }
        impl Trunc for $primitive_name { #[inline(always)] fn trunc(self) -> Self { self } }
        impl RoundTowardZero for $primitive_name { #[inline(always)] fn round_toward_zero(self) -> Self { self } }
    }
);
map_on_float!(
    ($primitive_name: ty) =>
    {
        impl Floor for $primitive_name { #[inline(always)] fn floor(self) -> Self { <$primitive_name>::floor(self) } }
        impl Ceil for $primitive_name { #[inline(always)] fn ceil(self) -> Self { <$primitive_name>::ceil(self) } }
        impl Round for $primitive_name { #[inline(always)] fn round(self) -> Self { <$primitive_name>::round(self) } }
        impl Trunc for $primitive_name { #[inline(always)] fn trunc(self) -> Self { <$primitive_name>::trunc(self) } }
        impl RoundTowardZero for $primitive_name {
            #[inline(always)]
            fn round_toward_zero(self) -> Self { if self >= 0. { <$primitive_name>::floor(self) } else { <$primitive_name>::ceil(self) } }
        }
    }
);

macro_rules! impl_rounding_for_map {
    ($($trait:ident :: $fn:ident),*) => {
        $(
            impl<T: $trait> $trait for Wrapping<T> {
                #[inline(always)]
                fn $fn(self) -> Self { Wrapping(self.0.$fn()) }
            }
            impl<T: $trait> $trait for Saturating<T> {
                #[inline(always)]
                fn $fn(self) -> Self { Saturating(self.0.$fn()) }
            }
            impl<S> $trait for S
            where
                S: Map,
                S::Item: $trait,
            {
                /// Every item.
                #[inline(always)]
                fn $fn(self) -> Self { self.map($trait::$fn) }
            }
        )*
    };
}
impl_rounding_for_map!(Floor::floor, Ceil::ceil, Round::round, Trunc::trunc, RoundTowardZero::round_toward_zero);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_numbers_and_containers() {
        assert_eq!(2.5f32.round_with(RoundingMode::Floor), 2.);
        assert_eq!((-2.5f64).round_with(RoundingMode::Trunc), -2.);
        assert_eq!(7i32.round_with(RoundingMode::Ceil), 7);
        assert_eq!([2.7f32, -2.7].round_with(RoundingMode::RoundTowardZero), [2., -2.]);
        assert_eq!([1.2f32, -1.7].round(), [1., -2.]);
        assert_eq!([1.2f32, -1.7].ceil(), [2., -1.]);
    }
}
