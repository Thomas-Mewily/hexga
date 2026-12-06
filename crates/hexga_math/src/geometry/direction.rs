//! The direction of a [`Vector`] (itself) or of a line, a ray, a segment ([`LineBounds`]: from `from` to `to`),
//! with the same methods: [`GetDirection`] and [`SetDirection`].
//!
//! ```rust
//! use hexga_math::prelude::*;
//!
//! let mut segment = Segment::new(vec2(1., 1.), vec2(4., 5.));
//! assert_eq!(segment.direction(), vec2(3., 4.));
//! segment.normalize();
//! assert_eq!(segment, Segment::new(vec2(1., 1.), vec2(1.6, 1.8)));
//!
//! // Bounces on a floor: the normal goes up.
//! assert_eq!(vec2(1., -1.).reflected(vec2(0., 1.)), vec2(1., 1.));
//! ```
use super::*;

pub mod prelude {
    pub use super::traits::*;
}

pub mod traits {
    pub use super::{GetDirection, SetDirection};
}

/// Something going somewhere: a [`Vector`] (itself), or a line (from `from` to `to`).
pub trait GetDirection<T, const N: usize>
where
    T: Number,
{
    /// The direction: the vector itself, or `to - from` for a line.
    fn direction(&self) -> Vector<T, N>;

    /// The [`Self::direction`] scaled to a length of one, or zero when every component is zero.
    ///
    /// - Float: divided by its Euclidean [length](Vector::length).
    /// - Integer: the component with the biggest absolute value set to its sign (`1` or `-1`), the others to zero.
    ///
    /// ```rust
    /// use hexga_math::prelude::*;
    /// assert_eq!(vec2(3., -4.).direction_normalized(), vec2(0.6, -0.8));
    /// assert_eq!(vec2i(3, -4).direction_normalized(), vec2i(0, -1));
    /// assert_eq!(vec2i(0, 0).direction_normalized(), vec2i(0, 0));
    /// ```
    fn direction_normalized(&self) -> Vector<T, N>
    where
        T: NumberSigned,
    {
        Vector::from_array(T::component_normalized(self.direction().array))
    }
}

/// Something whose direction can change: a [`Vector`] (itself), or a line (`to` moves, `from` stays).
pub trait SetDirection<T, const N: usize>: GetDirection<T, N>
where
    T: Number,
{
    /// Changes the direction: the vector itself, or `to` becomes `from + direction` for a line.
    fn set_direction(&mut self, direction: Vector<T, N>);

    /// Scales the direction to a length of one, or to zero when it is zero, see [`GetDirection::direction_normalized`].
    ///
    /// ```rust
    /// use hexga_math::prelude::*;
    /// let mut v = vec2(3., -4.);
    /// v.normalize();
    /// assert_eq!(v, vec2(0.6, -0.8));
    ///
    /// let mut v = vec2i(3, -4);
    /// v.normalize();
    /// assert_eq!(v, vec2i(0, -1));
    /// ```
    fn normalize(&mut self)
    where
        T: NumberSigned,
    {
        self.set_direction(self.direction_normalized());
    }

    /// The same with a direction of a length of one, see [`Self::normalize`].
    fn normalized(&self) -> Self
    where
        T: NumberSigned,
        Self: Copy,
    {
        let mut s = *self;
        s.normalize();
        s
    }

    /// Reflects the direction on a surface of this `normal`, like light on a mirror or a ball bouncing on a wall:
    /// `direction - 2 * dot(normal, direction) * normal`.
    ///
    /// The part of the direction along the normal is reversed, the part along the surface kept. `normal` must have a
    /// length of one (see [`Self::normalize`]), else the result is scaled wrong. A line keeps its `from`.
    ///
    /// ```rust
    /// use hexga_math::prelude::*;
    ///
    /// let mut v = vec2(2., -3.);
    /// v.reflect(vec2(0., 1.));
    /// assert_eq!(v, vec2(2., 3.));
    ///
    /// let ray = Ray::new(vec2(0., 5.), vec2(1., 4.));
    /// assert_eq!(ray.reflected(vec2(0., 1.)), Ray::new(vec2(0., 5.), vec2(1., 6.)));
    /// ```
    fn reflect(&mut self, normal: Vector<T, N>)
    where
        T: NumberSigned,
    {
        let direction = self.direction();
        let two = T::ONE + T::ONE;
        self.set_direction(direction - normal * (two * normal.dot(direction)));
    }

    /// The same with its direction reflected on a surface of this `normal`, see [`Self::reflect`].
    fn reflected(&self, normal: Vector<T, N>) -> Self
    where
        T: NumberSigned,
        Self: Copy,
    {
        let mut s = *self;
        s.reflect(normal);
        s
    }
}

impl<T, const N: usize> GetDirection<T, N> for Vector<T, N>
where
    T: Number,
{
    fn direction(&self) -> Vector<T, N> {
        *self
    }
}

impl<T, const N: usize> SetDirection<T, N> for Vector<T, N>
where
    T: Number,
{
    fn set_direction(&mut self, direction: Vector<T, N>) {
        *self = direction;
    }
}

impl<L, T, const N: usize> GetDirection<T, N> for L
where
    L: LineBounds<T, N>,
    T: Number,
{
    fn direction(&self) -> Vector<T, N> {
        self.to_pos() - self.from_pos()
    }
}

impl<L, T, const N: usize> SetDirection<T, N> for L
where
    L: SetLineBounds<T, N>,
    T: Number,
{
    fn set_direction(&mut self, direction: Vector<T, N>) {
        let from = self.from_pos();
        self.set_to_pos(from + direction);
    }
}
