use super::*;

/// The cross product of two vectors.
///
/// - 1D: a scalar, always zero (two 1D vectors are always parallel).
/// - 2D: a scalar, the `z` of the 3D cross product with `z = 0` (perp dot product: `x1 * y2 - y1 * x2`).
///   With `y` going up, it is positive when `rhs` is counterclockwise from `self`, negative when clockwise, and zero when they are parallel.
///   Its absolute value is the area of the parallelogram made by `self` and `rhs`.
/// - 3D: the vector perpendicular to both, following the right-hand rule.
/// - 4D: the 3D cross product of `xyz`, with `w = 0` (`w` is ignored, like for homogeneous directions).
///
/// ```
/// use hexga_math::prelude::*;
///
/// assert_eq!(vector1(2).cross(vector1(3)), 0);
///
/// assert_eq!(vec2(1., 0.).cross(vec2(0., 1.)), 1.);
/// assert_eq!(vec2(0., 1.).cross(vec2(1., 0.)), -1.);
/// assert_eq!(vec2i(2, 4).cross(vec2i(1, 2)), 0);
///
/// assert_eq!(vec3i(1, 0, 0).cross(vec3i(0, 1, 0)), vec3i(0, 0, 1));
///
/// assert_eq!(vec4i(1, 0, 0, 5).cross(vec4i(0, 1, 0, 7)), vec4i(0, 0, 1, 0));
/// ```
pub trait CrossProduct<Rhs = Self> {
    type Output;

    /// Computes the cross product of `self` and `rhs`.
    fn cross(self, rhs: Rhs) -> Self::Output;
}

impl<T> CrossProduct for Vector1<T>
where
    T: Numeric,
{
    type Output = T;

    fn cross(self, _rhs: Self) -> T {
        T::ZERO
    }
}

impl<T> CrossProduct for Vector2<T>
where
    T: Numeric,
{
    type Output = T;

    fn cross(self, rhs: Self) -> T {
        self.x * rhs.y - self.y * rhs.x
    }
}

// Based on the glam crate
impl<T> CrossProduct for Vector3<T>
where
    T: Numeric,
{
    type Output = Self;

    fn cross(self, rhs: Self) -> Self {
        Self::new(
            self.y * rhs.z - rhs.y * self.z,
            self.z * rhs.x - rhs.z * self.x,
            self.x * rhs.y - rhs.x * self.y,
        )
    }
}

impl<T> CrossProduct for Vector4<T>
where
    T: Numeric,
{
    type Output = Self;

    fn cross(self, rhs: Self) -> Self {
        let xyz = Vector3::new(self.x, self.y, self.z).cross(Vector3::new(rhs.x, rhs.y, rhs.z));
        Self::new(xyz.x, xyz.y, xyz.z, T::ZERO)
    }
}
