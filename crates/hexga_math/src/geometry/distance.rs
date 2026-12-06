//! Distance between shapes, computed with a [`DistancePolicy`].
//!
//! ```rust
//! use hexga_math::prelude::*;
//!
//! // Euclidean distance for float
//! assert_eq!(rect2(0., 0., 1., 1.).distance_to(&rect2(4., 5., 1., 1.)), 5.);
//! // Manhattan distance for integer
//! assert_eq!(rect2i(0, 0, 1, 1).distance_to(&rect2i(4, 5, 1, 1)), 7);
//! ```
use super::*;


pub mod prelude {
    pub use super::traits::*;
}

pub mod traits {
    pub use super::{DistancePolicy, Distance, WithDistance, ClosestPoint};
}

pub trait Distance<Rhs: ?Sized = Self> {
    type Output;
    /// The distance between `self` and `rhs`, zero when they touch or overlap.
    fn distance_to(&self, rhs: &Rhs) -> Self::Output;
}

pub trait ClosestPoint<T, const N: usize> : Distance<Vector<T, N>, Output=Vector<T, N>> {
    fn closest_point(&self, point: Vector<T, N>) -> Vector<T, N> { self.distance_to(&point) }
}
impl<Itself, T, const N: usize> ClosestPoint<T, N> for Itself where Itself: Distance<Vector<T, N>, Output=Vector<T, N>>
{}


/// How a distance is measured.
pub trait DistancePolicy<T> {
    /// The length of a vector.
    fn length<const N: usize>(delta: Vector<T, N>) -> T;

    /// The distance between two points.
    fn distance<const N: usize>(a: Vector<T, N>, b: Vector<T, N>) -> T
    where
        T: Number,
    {
        Self::length(a.map_with(b, |a, b| if a < b { b - a } else { a - b }))
    }

    fn segment<const N: usize>(segment: Segment<T,N>) -> T where T: Number { Self::distance(segment.from, segment.to) }
    
    //fn line<const N: usize>(line: Line<T,N>) -> T where T: Number { Self::distance(line.from, line.to) }
    //fn ray<const N: usize>(ray: Ray<T,N>) -> T where T: Number { Self::distance(ray.from, ray.to) }

    /// The gap between two rectangles, zero when they touch or overlap.
    fn rectangle_distance<A, B, const N: usize>(a: &A, b: &B) -> T
    where
        A: GetRectangle<T, N> + ?Sized,
        B: GetRectangle<T, N> + ?Sized,
        T: Number,
    {
        let (a_min, a_max) = (a.min_corner(), a.max_corner());
        let (b_min, b_max) = (b.min_corner(), b.max_corner());
        let gap: Vector<T, N> = Vector::from_array(core::array::from_fn(|i| {
            if a_max[i] < b_min[i] {
                b_min[i] - a_max[i]
            } else if b_max[i] < a_min[i] {
                a_min[i] - b_max[i]
            } else {
                T::ZERO
            }
        }));
        Self::length(gap)
    }
}

/// [Euclidean distance](https://en.wikipedia.org/wiki/Euclidean_distance): `sqrt(x² + y² + ...)`
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct DistanceEuclide;

impl<T> DistancePolicy<T> for DistanceEuclide
where
    T: Float,
{
    fn length<const N: usize>(delta: Vector<T, N>) -> T {
        delta.length()
    }
}

/// [Manhattan distance](https://en.wikipedia.org/wiki/Taxicab_geometry): `|x| + |y| + ...`
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct DistanceManhattan;

impl<T> DistancePolicy<T> for DistanceManhattan
where
    T: Number,
{
    fn length<const N: usize>(delta: Vector<T, N>) -> T {
        delta.length_manhattan()
    }
}

/// [Chebyshev distance](https://en.wikipedia.org/wiki/Chebyshev_distance): `max(|x|, |y|, ...)`
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct DistanceTchebychev;

impl<T> DistancePolicy<T> for DistanceTchebychev
where
    T: Number,
{
    fn length<const N: usize>(delta: Vector<T, N>) -> T {
        delta.into_iter().fold(T::ZERO, |acc, x| Max::max(acc, x.abs()))
    }
}

/// The natural distance of the number type, the one used when no policy is given:
///
/// - Float: [`DistanceEuclide`], `sqrt(x² + y² + ...)`.
/// - Integer: [`DistanceManhattan`], `|x| + |y| + ...`.
///
/// Integer never use an Euclidean distance rounded with an integer square root (`isqrt(x² + y²)`): it loses
/// precision, and squaring overflows long before the distance itself does. Manhattan is exact, and is the number
/// of steps on a grid when moving one axis at a time.
///
/// It measures a vector with its [`Vector::length`], so with the [`ComponentLength`] of the number type.
/// This is the policy of [`Vector`], [`Rectangle`] and [`MinMax`] distances, and of spatial nearest searches.
///
/// ```rust
/// use hexga_math::prelude::*;
/// use hexga_math::distance::*;
///
/// assert_eq!(DistanceDefault::distance(vec2(0., 0.), vec2(3., 4.)), 5.);
/// assert_eq!(DistanceDefault::distance(vec2i(0, 0), vec2i(3, 4)), 7);
/// ```
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct DistanceDefault;

impl<T> DistancePolicy<T> for DistanceDefault
where
    T: Number,
{
    fn length<const N: usize>(delta: Vector<T, N>) -> T {
        delta.length()
    }
}

/// A shape that can measure its distance with the policy `P`.
pub trait WithDistance<T, P>: Sized + CfgSerialize + for<'de> CfgDeserialize<'de>
where
    P: DistancePolicy<T>,
{
    type WithDistance: CfgSerialize
        + for<'de> CfgDeserialize<'de>
        + From<Self>
        + Into<Self>
        + AsRef<Self>
        + AsMut<Self>;
}

/// A shape `S` that measures its distance with the policy `P`.
///
/// ```rust
/// use hexga_math::prelude::*;
/// use hexga_math::distance::*;
///
/// let a = ShapeWithDistance::<_, DistanceTchebychev>::new(rect2i(0, 0, 1, 1));
/// let b = ShapeWithDistance::new(rect2i(4, 5, 1, 1));
/// assert_eq!(a.distance_to(&b), 4);
/// ```
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(transparent))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ShapeWithDistance<S, P> {
    pub value: S,
    #[cfg_attr(feature = "serde", serde(skip))]
    phantom: PhantomData<P>,
}

impl<S, P> ShapeWithDistance<S, P> {
    pub const fn new(value: S) -> Self {
        Self { value, phantom: PhantomData }
    }
    pub fn into_value(self) -> S {
        self.value
    }
}

impl<S, P> From<S> for ShapeWithDistance<S, P> {
    fn from(value: S) -> Self {
        Self::new(value)
    }
}
impl<S, P> AsRef<S> for ShapeWithDistance<S, P> {
    fn as_ref(&self) -> &S {
        &self.value
    }
}
impl<S, P> AsMut<S> for ShapeWithDistance<S, P> {
    fn as_mut(&mut self) -> &mut S {
        &mut self.value
    }
}

impl<S, P, T, const N: usize> GetPosition<T, N> for ShapeWithDistance<S, P>
where
    S: GetPosition<T, N>,
    T: Copy,
{
    fn pos(&self) -> Vector<T, N> {
        self.value.pos()
    }
}
impl<S, P, T, const N: usize> GetSize<T, N> for ShapeWithDistance<S, P>
where
    S: GetSize<T, N>,
    T: Number,
{
    fn size(&self) -> Vector<T, N> {
        self.value.size()
    }
}

impl<S, T, P> WithDistance<T, P> for S
where
    S: CfgSerialize + for<'de> CfgDeserialize<'de>,
    P: DistancePolicy<T>,
    ShapeWithDistance<S, P>: CfgSerialize + for<'de> CfgDeserialize<'de> + Into<S>,
{
    type WithDistance = ShapeWithDistance<S, P>;
}

macro_rules! impl_rectangle_distance {
    ($shape: ident) => {
        impl<T, P, const N: usize> From<ShapeWithDistance<$shape<T, N>, P>> for $shape<T, N> {
            fn from(value: ShapeWithDistance<$shape<T, N>, P>) -> Self {
                value.value
            }
        }

        impl<T, P, const N: usize> Distance for ShapeWithDistance<$shape<T, N>, P>
        where
            T: Number,
            P: DistancePolicy<T>,
        {
            type Output = T;
            fn distance_to(&self, rhs: &Self) -> T {
                P::rectangle_distance(&self.value, &rhs.value)
            }
        }
    };
}
impl_rectangle_distance!(Rectangle);
impl_rectangle_distance!(MinMax);

impl<T, P, const N: usize> From<ShapeWithDistance<Vector<T, N>, P>> for Vector<T, N> {
    fn from(value: ShapeWithDistance<Vector<T, N>, P>) -> Self {
        value.value
    }
}

impl<T, P, const N: usize> Distance for ShapeWithDistance<Vector<T, N>, P>
where
    T: Number,
    P: DistancePolicy<T>,
{
    type Output = T;
    fn distance_to(&self, rhs: &Self) -> T {
        P::distance(self.value, rhs.value)
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rectangle_default_policy() {
        let (a, b) = (rect2(0., 0., 1., 1.), rect2(4., 5., 1., 1.));
        assert_eq!(a.distance_to(&b), 5.);
        assert_eq!(rect2i(0, 0, 1, 1).distance_to(&rect2i(4, 5, 1, 1)), 7);
        assert_eq!(MinMax::from(a).distance_to(&MinMax::from(b)), 5.);
        assert_eq!(a.distance_to(&rect2(0.5, 0.5, 4., 4.)), 0.);
    }

    #[test]
    fn vector_default_policy() {
        assert_eq!(vec2(1., 1.).distance_to(&vec2(4., 5.)), 5.);
        assert_eq!(vec2i(1, 1).distance_to(&vec2i(4, 5)), 7);
        assert_eq!(Vector::from_array([5i32, 1]).distance_to(&Vector::from_array([2, 3])), 5);
        let a = ShapeWithDistance::<_, DistanceTchebychev>::new(vec2i(1, 1));
        assert_eq!(a.distance_to(&ShapeWithDistance::new(vec2i(4, 5))), 4);
    }

    #[test]
    fn unsigned_point_distance() {
        assert_eq!(DistanceManhattan::distance(Vector::from_array([5u32, 1]), Vector::from_array([2, 3])), 5);
        assert_eq!(DistanceTchebychev::distance(Vector::from_array([5u32, 1]), Vector::from_array([2, 3])), 3);
    }

    #[test]
    fn shape_with_distance() {
        let a = ShapeWithDistance::<_, DistanceTchebychev>::new(rect2(0., 0., 1., 1.));
        let b = ShapeWithDistance::new(rect2(4., 5., 1., 1.));
        assert_eq!(a.distance_to(&b), 4.);
        assert_eq!(a.rect(), rect2(0., 0., 1., 1.));
    }
}
