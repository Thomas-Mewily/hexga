use super::*;

pub type Line<T, const N: usize> = LineOf<Vector<T, N>>;
pub type Ray<T, const N: usize> = RayOf<Vector<T, N>>;
pub type Segment<T, const N: usize> = SegmentOf<Vector<T, N>>;

/// A line through two points, extending infinitely in both directions.
#[math_vec]
pub struct LineOf<T> {
    pub from: T,
    pub to: T,
}

/// A ray starting at `from` and extending infinitely through `to`.
#[math_vec]
pub struct RayOf<T> {
    pub from: T,
    pub to: T,
}

/// A finite line segment that includes both endpoints.
#[math_vec]
pub struct SegmentOf<T> {
    pub from: T,
    pub to: T,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum EdgeBound {
    Included,
    /// The line extends infinitely beyond this point.
    Unbounded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct LineEdge<T, const N: usize> {
    pub pos: Vector<T, N>,
    pub bounded: EdgeBound,
}

impl<T, const N: usize> LineEdge<T, N> {
    pub const fn new(pos: Vector<T, N>, bounded: EdgeBound) -> Self {
        Self { pos, bounded }
    }
}

impl<T, const N: usize> Deref for LineEdge<T, N> {
    type Target = Vector<T, N>;

    fn deref(&self) -> &Self::Target {
        &self.pos
    }
}

impl<T, const N: usize> DerefMut for LineEdge<T, N> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.pos
    }
}

/// A line whose endpoints can each be finite or unbounded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct LineBound<T, const N: usize> {
    pub from: LineEdge<T, N>,
    pub to: LineEdge<T, N>,
}

impl<T, const N: usize> LineBound<T, N> {
    pub const fn new(from: LineEdge<T, N>, to: LineEdge<T, N>) -> Self {
        Self { from, to }
    }
}

/// Shared geometry for lines, rays, and segments.
pub trait LineLike<T, const N: usize> {
    fn from_pos(&self) -> &Vector<T, N>;
    fn to_pos(&self) -> &Vector<T, N>;
    fn edge_bounds(&self) -> (EdgeBound, EdgeBound);

    /// The displacement from the first defining point to the second.
    fn direction(&self) -> Vector<T, N>
    where
        T: Copy + Sub<Output = T>,
    {
        *self.to_pos() - *self.from_pos()
    }

    /// Preserves the defining points and the finite or infinite extent of each edge.
    ///
    /// ```
    /// use hexga_math::{line::EdgeBound, prelude::*};
    ///
    /// let start = vec2(1., 2.);
    /// let through = vec2(4., 6.);
    /// assert_eq!(Line::new(start, through).edge_bounds(), (EdgeBound::Unbounded, EdgeBound::Unbounded));
    /// assert_eq!(Segment::new(start, through).edge_bounds(), (EdgeBound::Included, EdgeBound::Included));
    ///
    /// let ray = Ray::new(start, through).to_line_bound();
    /// assert_eq!(ray.edge_bounds(), (EdgeBound::Included, EdgeBound::Unbounded));
    /// assert_eq!(*ray.from, start);
    /// assert_eq!(ray.direction(), vec2(3., 4.));
    /// ```
    fn to_line_bound(&self) -> LineBound<T, N>
    where
        T: Copy,
    {
        let (from, to) = self.edge_bounds();
        LineBound::new(LineEdge::new(*self.from_pos(), from), LineEdge::new(*self.to_pos(), to))
    }
}

macro_rules! impl_line_like {
    ($shape:ident, $from:ident, $to:ident) => {
        impl<T> $shape<T> {
            pub const fn new(from: T, to: T) -> Self {
                Self { from, to }
            }
        }

        impl<T, const N: usize> LineLike<T, N> for $shape<Vector<T, N>> {
            fn from_pos(&self) -> &Vector<T, N> {
                &self.from
            }

            fn to_pos(&self) -> &Vector<T, N> {
                &self.to
            }

            fn edge_bounds(&self) -> (EdgeBound, EdgeBound) {
                (EdgeBound::$from, EdgeBound::$to)
            }
        }
    };
}

impl_line_like!(LineOf, Unbounded, Unbounded);
impl_line_like!(RayOf, Included, Unbounded);
impl_line_like!(SegmentOf, Included, Included);

impl<T, const N: usize> LineLike<T, N> for LineBound<T, N> {
    fn from_pos(&self) -> &Vector<T, N> {
        &self.from.pos
    }

    fn to_pos(&self) -> &Vector<T, N> {
        &self.to.pos
    }

    fn edge_bounds(&self) -> (EdgeBound, EdgeBound) {
        (self.from.bounded, self.to.bounded)
    }
}

pub mod prelude {
    pub use super::{Line, Ray, Segment};
}

pub mod traits {
    pub use super::LineLike;
}
