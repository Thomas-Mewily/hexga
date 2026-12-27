//! Polygon primitives and the square faces of axis-aligned rectangles.
use super::*;

mod points;
pub use points::PolygonPoints;

impl<T> Geometry<T, 2> {
    pub const fn new(a: T, b: T) -> Self {
        Self::from_array([a, b])
    }
}
impl<T> Geometry<T, 3> {
    pub const fn new(a: T, b: T, c: T) -> Self {
        Self::from_array([a, b, c])
    }
}

/// A fixed number of values forming a geometric primitive.
#[repr(C)]
#[derive(Clone, Copy, Eq, PartialEq, Debug, Ord, PartialOrd, Hash)]
pub struct Geometry<T, const N: usize> {
    pub points: [T; N],
}
impl<T, const N: usize> Geometry<T, N> {
    pub const fn from_array(points: [T; N]) -> Self {
        Self { points }
    }
}

impl<T, const N: usize> From<[T; N]> for Geometry<T, N> {
    fn from(value: [T; N]) -> Self {
        Self::from_array(value)
    }
}

impl<T, const N: usize> IntoIterator for Geometry<T, N> {
    type Item = <[T; N] as IntoIterator>::Item;
    type IntoIter = <[T; N] as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter {
        self.points.into_iter()
    }
}
impl<'a, T, const N: usize> IntoIterator for &'a Geometry<T, N> {
    type Item = <&'a [T; N] as IntoIterator>::Item;
    type IntoIter = <&'a [T; N] as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter {
        self.points.iter()
    }
}
impl<'a, T, const N: usize> IntoIterator for &'a mut Geometry<T, N> {
    type Item = <&'a mut [T; N] as IntoIterator>::Item;
    type IntoIter = <&'a mut [T; N] as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter {
        self.points.iter_mut()
    }
}

impl<T, const N: usize> Map for Geometry<T, N> {
    type Item = T;
    #[inline]
    fn map<F>(self, f: F) -> Self
    where
        F: FnMut(T) -> T,
    {
        Self::from_array(self.points.map(f))
    }
}
impl<T, const N: usize> MapInto for Geometry<T, N> {
    type Item = T;
    type WithType<R> = Geometry<R, N>;
    #[inline]
    fn map_into<F, R>(self, f: F) -> Self::WithType<R>
    where
        F: FnMut(T) -> R,
    {
        Geometry::from_array(self.points.map(f))
    }
}
// Too small to be worth many threads: the regular maps.
impl<T, const N: usize> ParMap for Geometry<T, N> {}
impl<T, const N: usize> ParMapInto for Geometry<T, N> {}

/// Two values linked by a line, such as positions, mesh vertices, or indices.
pub type Edge<P> = Geometry<P, 2>;
/// Three values in winding order, such as positions, mesh vertices, or indices.
pub type Triangle<P> = Geometry<P, 3>;
impl<T> Triangle<Vector3<T>>
where
    T: Float,
{
    /// The direction the triangle faces, with a length of one: the side from which its points are counterclockwise. Zero if
    /// the triangle is flat.
    ///
    /// ```rust
    /// use hexga_math::prelude::*;
    /// let triangle = Triangle::new(vec3(0., 0., 0.), vec3(2., 0., 0.), vec3(0., 2., 0.));
    /// assert_eq!(triangle.normal(), vec3(0., 0., 1.));
    ///
    /// let flat = Triangle::new(vec3(0., 0., 0.), vec3(1., 0., 0.), vec3(2., 0., 0.));
    /// assert_eq!(flat.normal(), Vec3::ZERO);
    /// ```
    #[inline]
    pub fn normal(self) -> Vector3<T> {
        let [a, b, c] = self.points;
        (b - a).cross(c - a).normalized()
    }
}
impl<T> Triangle<Vector2<T>>
where
    T: Float,
{
    /// `pos` is in the triangle or on its edges, whatever its winding. Nothing is in a flat one.
    ///
    /// ```rust
    /// use hexga_math::prelude::*;
    /// let triangle = Triangle::new(vec2(0., 0.), vec2(2., 0.), vec2(0., 2.));
    /// assert!(triangle.is_inside(vec2(0.5, 0.5)));
    /// assert!(!triangle.is_inside(vec2(1.5, 1.5)));
    /// ```
    #[inline]
    pub fn is_inside(self, pos: Vector2<T>) -> bool {
        let [a, b, c] = self.points;
        let sides = [(b - a).cross(pos - a), (c - b).cross(pos - b), (a - c).cross(pos - c)];
        (b - a).cross(c - a) != T::ZERO && (sides.iter().all(|side| *side >= T::ZERO) || sides.iter().all(|side| *side <= T::ZERO))
    }
}
/// Four values in winding order.
pub type Face<P> = Geometry<P, 4>;
impl<T> Geometry<T, 4> {
    pub const fn new(a: T, b: T, c: T, d: T) -> Self {
        Self::from_array([a, b, c, d])
    }
}

/// Iterates the triangles needed to cover a polygon.
pub trait Triangles<T> {
    fn triangles(&self) -> impl Iterator<Item = Triangle<T>>;
}
impl<T: Copy> Triangles<T> for Triangle<T> {
    fn triangles(&self) -> impl Iterator<Item = Triangle<T>> {
        std::iter::once(*self)
    }
}
impl<T: Copy> Triangles<T> for Face<T> {
    fn triangles(&self) -> impl Iterator<Item = Triangle<T>> {
        let [a, b, c, d] = self.points;
        [Triangle::new(a, b, c), Triangle::new(a, c, d)].into_iter()
    }
}

/// Iterates every square (two-dimensional) face of an axis-aligned rectangle.
/// A 2D rectangle has one face; a 3D box has six. For higher dimensions,
/// every choice of two varying axes and fixed endpoints on the other axes is a face.
pub trait RectangleFaces<T, const N: usize> {
    fn faces(&self) -> impl Iterator<Item = Face<Vector<T, N>>>;
}
impl<R, T: Number + Copy, const N: usize> RectangleFaces<T, N> for R
where
    R: GetRectangle<T, N>,
{
    fn faces(&self) -> impl Iterator<Item = Face<Vector<T, N>>> {
        let min = self.min_corner();
        let max = self.max_corner();
        let mut faces = Vec::new();
        for a in 0..N {
            for b in (a + 1)..N {
                let other_axes: Vec<_> = (0..N).filter(|&axis| axis != a && axis != b).collect();
                // A face selects one endpoint for each axis outside its plane.
                let mut bases = vec![min];
                for axis in other_axes {
                    let mut high_bases = bases.clone();
                    for base in &mut high_bases {
                        base[axis] = max[axis];
                    }
                    bases.extend(high_bases);
                }
                for base in bases {
                    let corner = |high_a: bool, high_b: bool| {
                        let mut corner = base;
                        if high_a { corner[a] = max[a]; }
                        if high_b { corner[b] = max[b]; }
                        corner
                    };
                    faces.push(Face::new(corner(false, false), corner(true, false), corner(true, true), corner(false, true)));
                }
            }
        }
        faces.into_iter()
    }
}

pub mod prelude {
    pub use super::{Edge, Face, Geometry, PolygonPoints, RectangleFaces, Triangle, Triangles};
}
pub mod traits {
    pub use super::{PolygonPoints, RectangleFaces, Triangles};
}
