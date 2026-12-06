//! [`Distance`] and [`ShapeDistance`] between every pair of shapes:
//! [`Vector`] (a point), [`Rectangle`], [`MinMax`], [`Ray`], [`Line`], [`Segment`], [`Circle`], [`Ellipse`],
//! and the [`Tickness`] of each of them.
//!
//! Shapes are solid: the distance is zero when they touch or overlap.
//!
//! - Between [`Vector`], [`Rectangle`] and [`MinMax`]: any [`Number`], measured with [`DistanceEuclideOrManhattan`]
//!   (Euclidean for float, Manhattan for integer).
//! - Every other pair: [`Float`], Euclidean.
//!
//! ```rust
//! use hexga_math::prelude::*;
//!
//! let circle = Circle::new_with_tickness(vec2(0., 0.), 2.);
//! assert_eq!(vec2(5., 0.).distance_to(&circle), 3.);
//! assert_eq!(vec2(5., 0.).direction_to(&circle), vec2(-3., 0.));
//!
//! let segment = Segment::new(vec2(0., 3.), vec2(10., 3.));
//! assert_eq!(rect2(0., 0., 1., 1.).distance_to(&segment), 2.);
//!
//! assert_eq!(rect2i(0, 0, 1, 1).distance_to(&vec2i(4, 5)), 7);
//! ```
use super::*;

pub mod prelude {
    pub use super::traits::*;
}

pub mod traits {
    pub use super::ShapeDistance;
}

pub trait ShapeDistance<T, Rhs: ?Sized, const N: usize>: Distance<Rhs, Output = T>
where
    T: Number,
{
    /// Direction to reach the other rhs. (After moving with the direction, the distance should be almost 0).
    fn direction_to(&self, rhs: &Rhs) -> Vector<T, N>;
    fn direction_to_normalized(&self, rhs: &Rhs) -> Vector<T, N>
    where
        T: ComponentLength,
    {
        ComponentLength::component_normalized(self.direction_to(rhs).to_array()).into()
    }
}


/*

struct Shape<S>
{
    shape: S
    tickness,
    hollow: bool,
}
*/