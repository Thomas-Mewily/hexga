use super::*;

/// A circle with the same radius along each axis.
pub type Circle<T, const N: usize> = Tickness<Vector<T,N>, T>;

/// An axis-aligned ellipse with a radius for each axis.
pub type Ellipse<T, const N: usize> = Tickness<Vector<T,N>, Vector<T,N>>;

pub mod prelude {
    pub use super::{Circle, Ellipse};
    pub use super::traits::*;
}
pub mod traits {}
