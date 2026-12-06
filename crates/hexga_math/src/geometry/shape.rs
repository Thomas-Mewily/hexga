//! [`Distance`] and [`ShapeDistance`] between every pair of shapes:
//! [`Vector`] (a point), [`Rectangle`], [`MinMax`], [`Ray`], [`Line`], [`Segment`], [`LineRange`], [`Circle`], [`Ellipse`],
//! and the [`Tickness`] of each of them.
//!
//! Shapes are solid: the distance is zero when they touch or overlap.
//!
//! - Between [`Vector`], [`Rectangle`] and [`MinMax`]: any [`Number`], measured with [`DistanceDefault`]
//!   (Euclidean for float, Manhattan for integer).
//! - Every other pair: any [`DistanceScalar`] (every primitive number). Euclidean for float. For integer, the closest
//!   points are found with `f64`, then the gap between them is measured like [`DistanceDefault`] (Manhattan)
//!   and rounded up: exact for points, rectangles and circles, an approximation for curved or tilted shapes.
//!
//! [`ShapeDistance`] (the direction) also needs a signed number.
//!
//! ```rust
//! use hexga_math::prelude::*;
//!
//! let circle = Circle::new(vec2(0., 0.), 2.);
//! assert_eq!(vec2(5., 0.).distance_to(&circle), 3.);
//! assert_eq!(vec2(5., 0.).direction_to(&circle), vec2(-3., 0.));
//!
//! let segment = Segment::new(vec2(0., 3.), vec2(10., 3.));
//! assert_eq!(rect2(0., 0., 1., 1.).distance_to(&segment), 2.);
//!
//! assert_eq!(rect2i(0, 0, 1, 1).distance_to(&vec2i(4, 5)), 7);
//! // Manhattan for integer: the point, minus the radius.
//! assert_eq!(rect2i(0, 0, 1, 1).distance_to(&Circle::new(vec2i(4, 5), 2)), 5);
//! ```
use super::*;

pub mod prelude {
    pub use super::traits::*;
}

pub mod traits {
    pub use super::{DistanceScalar, ShapeDistance, SizedOne};
}

/// A shape at the origin with a size of one: from zero to one for a line, a ray, a segment,
/// a size of one on every axis for a rectangle.
///
/// ```rust
/// use hexga_math::prelude::*;
/// assert_eq!(Segment::<int, 2>::SIZED_ONE, Segment::new(vec2i(0, 0), vec2i(1, 1)));
/// assert_eq!(Rectangle::<int, 2>::SIZED_ONE, rect2i(0, 0, 1, 1));
/// ```
pub trait SizedOne {
    const SIZED_ONE: Self;
}

pub trait ShapeDistance<T, Rhs: ?Sized, const N: usize>: Distance<Rhs, Output = T>
where
    T: Number,
{
    /// Direction to reach the other rhs. (After moving with the direction, the distance should be almost 0).
    fn direction_to(&self, rhs: &Rhs) -> Vector<T, N>;
    fn direction_to_normalized(&self, rhs: &Rhs) -> Vector<T, N>
    where
        T: NumberSigned,
    {
        ComponentLength::component_normalized(self.direction_to(rhs).to_array()).into()
    }
}

/// A number the distance between curved or tilted shapes ([`Circle`], [`Segment`]...) can be computed with: every
/// primitive number.
///
/// The closest points are found with [`DistanceScalar::Float`]: the number itself for a float, `f64` for an integer.
/// For an integer, the gap between them is then measured like [`DistanceDefault`] (Manhattan), and the
/// distance rounded up: only the shapes touching or overlapping are at zero.
pub trait DistanceScalar: Number {
    /// The float the closest points are computed with: `Self` for a float, `f64` for an integer.
    type Float: Float;

    fn to_distance_float(self) -> Self::Float;
    /// The length of the gap between two closest points: Euclidean for a float, Manhattan for an integer.
    fn gap_length<const N: usize>(gap: Vector<Self::Float, N>) -> Self::Float;
    /// A distance computed with the float: rounded up for an integer.
    fn from_distance_float(distance: Self::Float) -> Self;
    /// A component of a direction computed with the float: rounded to the nearest for an integer.
    fn from_direction_float(value: Self::Float) -> Self;
}

map_on_float!(
    ($name:ident) =>
    {
        impl DistanceScalar for $name
        {
            type Float = Self;

            #[inline(always)]
            fn to_distance_float(self) -> Self { self }
            fn gap_length<const N: usize>(gap: Vector<Self, N>) -> Self { gap.length() }
            #[inline(always)]
            fn from_distance_float(distance: Self) -> Self { distance }
            #[inline(always)]
            fn from_direction_float(value: Self) -> Self { value }
        }
    }
);

map_on_integer!(
    ($name:ident) =>
    {
        impl DistanceScalar for $name
        {
            type Float = f64;

            fn to_distance_float(self) -> f64 { self as f64 }
            fn gap_length<const N: usize>(gap: Vector<f64, N>) -> f64 { gap.length_manhattan() }
            fn from_distance_float(distance: f64) -> Self {
                // The closest points are approximated: a distance almost on an integer is that integer.
                let nearest = distance.round();
                (if (distance - nearest).abs() <= 1e-7 * (1. + distance.abs()) { nearest } else { distance.ceil() }) as Self
            }
            fn from_direction_float(value: f64) -> Self { value.round() as Self }
        }
    }
);


/*

struct Shape<S>
{
    shape: S
    tickness,
    hollow: bool,
}
*/
