use super::*;

/// A circle with the same radius along each axis.
pub type Circle<T, const N: usize> = CircleOf<T, T, N>;

/// An axis-aligned ellipse with a radius for each axis.
pub type Ellipse<T, const N: usize> = CircleOf<T, Vector<T, N>, N>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CircleOf<T, R, const N: usize> {
    pub center: Vector<T, N>,
    pub radius: R,
}

impl<T, R, const N: usize> CircleOf<T, R, N> {
    pub const fn new(center: Vector<T, N>, radius: R) -> Self {
        Self { center, radius }
    }
}

impl<T: Copy, const N: usize> From<Circle<T, N>> for Ellipse<T, N> {
    fn from(circle: Circle<T, N>) -> Self {
        Self::new(circle.center, Vector::splat(circle.radius))
    }
}

pub mod prelude {
    pub use super::{Circle, CircleOf, Ellipse};
    pub use super::traits::*;
}
pub mod traits {}
