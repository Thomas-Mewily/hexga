use super::*;

pub type Line<T, const N: usize> = LineOf<Vector<T, N>>;
pub type Ray<T, const N: usize> = RayOf<Vector<T, N>>;
pub type Segment<T, const N: usize> = SegmentOf<Vector<T, N>>;
pub type LineRange<T, const N: usize> = LineRangeOf<Line<T, N>, Ray<T, N>, Segment<T,N>>;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum LineRangeOf<L,R,S> {
    Line(L),
    Ray(R),
    Segment(S),
}

impl<L,R,S> LineRangeOf<L,R,S>
{
    pub fn as_ref<'a>(&'a self) -> LineRangeOf<&'a L, &'a R, &'a S> 
    {
        match self
        {
            LineRangeOf::Line(v) => LineRangeOf::Line(v),
            LineRangeOf::Ray(v) => LineRangeOf::Ray(v),
            LineRangeOf::Segment(v) => LineRangeOf::Segment(v),
        }
    }

    pub fn as_mut<'a>(&'a mut self) -> LineRangeOf<&'a mut L, &'a mut R, &'a mut S> 
    {
        match self
        {
            LineRangeOf::Line(v) => LineRangeOf::Line(v),
            LineRangeOf::Ray(v) => LineRangeOf::Ray(v),
            LineRangeOf::Segment(v) => LineRangeOf::Segment(v),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum LineBound<T, const N: usize>
{
    Included(Vector<T, N>),
    Unbounded(Vector<T, N>),
}
impl<T, const N: usize>  LineBound<T, N>
{
    pub fn pos(self) -> Vector<T, N>
    {
        match self
        {
            LineBound::Included(vector) => vector,
            LineBound::Unbounded(vector) => vector,
        }
    }

    pub fn is_included(&self) -> bool { match self  {
        LineBound::Included(_) => true,
        LineBound::Unbounded(_) => false,
    }}

    pub fn is_unbounded(&self) -> bool { match self  {
        LineBound::Included(_) => false,
        LineBound::Unbounded(_) => true,
    }}
}

/// Shared geometry for lines, rays, and segments.
pub trait LineBounds<T, const N: usize>  : Into<LineRange<T,N>>
    where T: Number
{
    fn start_bound(&self) -> LineBound<T,N>;
    fn end_bound(&self) -> LineBound<T,N>;

    fn from_pos(&self) -> Vector<T, N> { self.start_bound().pos() }
    fn to_pos(&self) -> Vector<T, N> { self.end_bound().pos() }

    fn direction(&self) -> Vector<T, N>
    {
        self.to_pos() - self.from_pos()
    }

    fn direction_normalized(&self) -> Vector<T, N>
        where T: Float
    {
        self.direction().normalized()
    }
}

pub trait SetLineBounds<T, const N: usize>  : LineBounds<T,N>
    where T: Number
{
    fn set_from_pos(&mut self, from_pos: Vector<T, N>);
    fn set_to_pos(&mut self, to_pos: Vector<T, N>);
}

macro_rules! impl_line_bounds {
    ($shape:ident, $variant:ident, $from:ident, $to:ident) => {
        impl<T> $shape<T> {
            pub const fn new(from: T, to: T) -> Self {
                Self { from, to }
            }
        }

        impl<T, const N: usize> From<$shape<Vector<T, N>>> for LineRange<T, N> {
            fn from(value: $shape<Vector<T, N>>) -> Self {
                LineRangeOf::$variant(value)
            }
        }

        impl<T, const N: usize> LineBounds<T, N> for $shape<Vector<T, N>>
        where
            T: Number,
        {
            fn start_bound(&self) -> LineBound<T, N> {
                LineBound::$from(self.from)
            }
            fn end_bound(&self) -> LineBound<T, N> {
                LineBound::$to(self.to)
            }

            fn from_pos(&self) -> Vector<T, N> {
                self.from
            }
            fn to_pos(&self) -> Vector<T, N> {
                self.to
            }
        }

        impl<T, const N: usize> SetLineBounds<T, N> for $shape<Vector<T, N>>
        where
            T: Number,
        {
            fn set_from_pos(&mut self, from_pos: Vector<T, N>) {
                self.from = from_pos;
            }
            fn set_to_pos(&mut self, to_pos: Vector<T, N>) {
                self.to = to_pos;
            }
        }
    };
}

impl_line_bounds!(LineOf, Line, Unbounded, Unbounded);
impl_line_bounds!(RayOf, Ray, Included, Unbounded);
impl_line_bounds!(SegmentOf, Segment, Included, Included);

impl<T, const N: usize> LineBounds<T, N> for LineRange<T, N>
where
    T: Number,
{
    fn start_bound(&self) -> LineBound<T, N> {
        match self {
            LineRangeOf::Line(v) => v.start_bound(),
            LineRangeOf::Ray(v) => v.start_bound(),
            LineRangeOf::Segment(v) => v.start_bound(),
        }
    }
    fn end_bound(&self) -> LineBound<T, N> {
        match self {
            LineRangeOf::Line(v) => v.end_bound(),
            LineRangeOf::Ray(v) => v.end_bound(),
            LineRangeOf::Segment(v) => v.end_bound(),
        }
    }
}

impl<T, const N: usize> SetLineBounds<T, N> for LineRange<T, N>
where
    T: Number,
{
    fn set_from_pos(&mut self, from_pos: Vector<T, N>) {
        match self {
            LineRangeOf::Line(v) => v.set_from_pos(from_pos),
            LineRangeOf::Ray(v) => v.set_from_pos(from_pos),
            LineRangeOf::Segment(v) => v.set_from_pos(from_pos),
        }
    }
    fn set_to_pos(&mut self, to_pos: Vector<T, N>) {
        match self {
            LineRangeOf::Line(v) => v.set_to_pos(to_pos),
            LineRangeOf::Ray(v) => v.set_to_pos(to_pos),
            LineRangeOf::Segment(v) => v.set_to_pos(to_pos),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_bounds() {
        let ray = Ray::new(vec2i(1, 2), vec2i(4, 6));
        assert_eq!(ray.start_bound(), LineBound::Included(vec2i(1, 2)));
        assert_eq!(ray.end_bound(), LineBound::Unbounded(vec2i(4, 6)));
        assert_eq!(ray.direction(), vec2i(3, 4));
        assert!(ray.start_bound().is_included());
        assert!(ray.end_bound().is_unbounded());

        let range: LineRange<int, 2> = ray.into();
        assert_eq!(range, LineRangeOf::Ray(ray));
        assert_eq!(range.start_bound(), ray.start_bound());
        assert_eq!(range.end_bound(), ray.end_bound());
        assert_eq!(range.direction(), ray.direction());

        let mut range = range;
        range.set_from_pos(vec2i(0, 0));
        range.set_to_pos(vec2i(5, 5));
        assert_eq!(range, LineRangeOf::Ray(Ray::new(vec2i(0, 0), vec2i(5, 5))));

        let segment = Segment::new(vec2i(0, 0), vec2i(2, 0));
        assert!(segment.end_bound().is_included());
        let line = Line::new(vec2i(0, 0), vec2i(2, 0));
        assert!(line.start_bound().is_unbounded());
    }
}

pub mod prelude {
    pub use super::{Line, LineBound, LineRange, LineRangeOf, Ray, Segment};
}

pub mod traits {
    pub use super::{LineBounds, SetLineBounds};
}
