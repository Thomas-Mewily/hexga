use super::*;

pub mod prelude {
    pub use super::{
        Line, Ray, Segment,
        Line1, Line2, Line3, Line4,
        Ray1, Ray2, Ray3, Ray4,
        Segment1, Segment2, Segment3, Segment4,

        LineRange,
        LineRange1, LineRange2, LineRange3, LineRange4,
        LineBound
    };
}

pub mod traits {
    pub use super::{ILine, LineBounds, SetLineBounds};
}


pub type Line<T, const N: usize> = LineOf<Vector<T, N>>;
pub type Ray<T, const N: usize> = RayOf<Vector<T, N>>;
pub type Segment<T, const N: usize> = SegmentOf<Vector<T, N>>;

pub type LineRange<T, const N: usize> = LineRangeOf<Line<T, N>, Ray<T, N>, Segment<T,N>>;


pub type Line1Of<T> = Line<T,1>;
pub type Line1 = Line1Of<float>;
pub type Line1i = Line1Of<float>;

pub type Line2Of<T> = Line<T,2>;
pub type Line2 = Line2Of<float>;
pub type Line2i = Line2Of<float>;

pub type Line3Of<T> = Line<T,3>;
pub type Line3 = Line3Of<float>;
pub type Line3i = Line3Of<float>;

pub type Line4Of<T> = Line<T,4>;
pub type Line4 = Line4Of<float>;
pub type Line4i = Line4Of<float>;


pub type Ray1Of<T> = Ray<T,1>;
pub type Ray1 = Ray1Of<float>;
pub type Ray1i = Ray1Of<float>;

pub type Ray2Of<T> = Ray<T,2>;
pub type Ray2 = Ray2Of<float>;
pub type Ray2i = Ray2Of<float>;

pub type Ray3Of<T> = Ray<T,3>;
pub type Ray3 = Ray3Of<float>;
pub type Ray3i = Ray3Of<float>;

pub type Ray4Of<T> = Ray<T,4>;
pub type Ray4 = Ray4Of<float>;
pub type Ray4i = Ray4Of<float>;


pub type Segment1Of<T> = Segment<T,1>;
pub type Segment1 = Segment1Of<float>;
pub type Segment1i = Segment1Of<float>;

pub type Segment2Of<T> = Segment<T,2>;
pub type Segment2 = Segment2Of<float>;
pub type Segment2i = Segment2Of<float>;

pub type Segment3Of<T> = Segment<T,3>;
pub type Segment3 = Segment3Of<float>;
pub type Segment3i = Segment3Of<float>;

pub type Segment4Of<T> = Segment<T,4>;
pub type Segment4 = Segment4Of<float>;
pub type Segment4i = Segment4Of<float>;


pub type LineRange1Of<T> = LineRange<T,1>;
pub type LineRange1 = LineRange1Of<float>;
pub type LineRange1i = LineRange1Of<float>;

pub type LineRange2Of<T> = LineRange<T,2>;
pub type LineRange2 = LineRange2Of<float>;
pub type LineRange2i = LineRange2Of<float>;

pub type LineRange3Of<T> = LineRange<T,3>;
pub type LineRange3 = LineRange3Of<float>;
pub type LineRange3i = LineRange3Of<float>;

pub type LineRange4Of<T> = LineRange<T,4>;
pub type LineRange4 = LineRange4Of<float>;
pub type LineRange4i = LineRange4Of<float>;




/// A line through two points, extending infinitely in both directions.
#[math_vec]
#[repr(C)]
pub struct LineOf<T>(pub T, pub T);

/// A ray starting at `from` and extending infinitely through `to`.
#[math_vec]
#[repr(C)]
pub struct RayOf<T>(pub T, pub T);

/// A finite line segment that includes both endpoints.
#[math_vec]
#[repr(C)]
pub struct SegmentOf<T>(pub T, pub T);

/// The named view of a [`LineOf`], [`RayOf`] or [`SegmentOf`]: `line.from` and `line.to` go through [`Deref`](core::ops::Deref).
///
/// Same layout as the line types.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct FromTo<T> {
    pub from: T,
    pub to: T,
}

macro_rules! impl_from_to_deref {
    ($($shape:ident),*) => {
        $(
            impl<T> core::ops::Deref for $shape<T> {
                type Target = FromTo<T>;
                #[inline(always)]
                fn deref(&self) -> &FromTo<T> {
                    // SAFETY: both are `#[repr(C)]` with two `T` fields.
                    unsafe { &*(self as *const Self as *const FromTo<T>) }
                }
            }
            impl<T> core::ops::DerefMut for $shape<T> {
                #[inline(always)]
                fn deref_mut(&mut self) -> &mut FromTo<T> {
                    // SAFETY: both are `#[repr(C)]` with two `T` fields.
                    unsafe { &mut *(self as *mut Self as *mut FromTo<T>) }
                }
            }
        )*
    };
}
impl_from_to_deref!(LineOf, RayOf, SegmentOf);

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

    pub fn is_line(&self) -> bool { matches!(self, LineRangeOf::Line(_)) }
    pub fn is_ray(&self) -> bool { matches!(self, LineRangeOf::Ray(_)) }
    pub fn is_segment(&self) -> bool { matches!(self, LineRangeOf::Segment(_)) }
}

/// Changes the kind, keeping both points (only the bounds change).
///
/// ```rust
/// use hexga_math::prelude::*;
///
/// let mut range: LineRange2 = Segment::new(vec2(0., 0.), vec2(1., 0.)).into();
/// range.to_ray();
/// assert!(range.is_ray());
/// assert_eq!(range, LineRange::Ray(Ray::new(vec2(0., 0.), vec2(1., 0.))));
/// ```
impl<L, R, S> LineRangeOf<L, R, S>
where
    L: Copy + From<R> + From<S>,
    R: Copy + From<L> + From<S>,
    S: Copy + From<L> + From<R>,
{
    /// Becomes a [`LineOf`] through the same two points.
    pub fn to_line(&mut self) {
        *self = LineRangeOf::Line(match *self {
            LineRangeOf::Line(v) => v,
            LineRangeOf::Ray(v) => v.into(),
            LineRangeOf::Segment(v) => v.into(),
        });
    }

    /// Becomes a [`RayOf`] with the same two points.
    pub fn to_ray(&mut self) {
        *self = LineRangeOf::Ray(match *self {
            LineRangeOf::Line(v) => v.into(),
            LineRangeOf::Ray(v) => v,
            LineRangeOf::Segment(v) => v.into(),
        });
    }

    /// Becomes a [`SegmentOf`] with the same two points.
    pub fn to_segment(&mut self) {
        *self = LineRangeOf::Segment(match *self {
            LineRangeOf::Line(v) => v.into(),
            LineRangeOf::Ray(v) => v.into(),
            LineRangeOf::Segment(v) => v,
        });
    }
}

/// Reads and writes each [`LineBound`]: the kind follows the bounds.
///
/// | start       | end         | kind                                  |
/// |-------------|-------------|---------------------------------------|
/// | `Included`  | `Included`  | [`Segment`]                           |
/// | `Included`  | `Unbounded` | [`Ray`]                               |
/// | `Unbounded` | `Unbounded` | [`Line`]                              |
/// | `Unbounded` | `Included`  | [`Ray`] from the end, `from` and `to` swapped |
///
/// A ray always starts at `from`: an unbounded start with an included end swaps the two points.
///
/// ```rust
/// use hexga_math::prelude::*;
/// use hexga_math::hexga_core::prelude::Toggleable;
///
/// let mut range: LineRange2 = Segment::new(vec2(0., 0.), vec2(1., 0.)).into();
/// range.set_end_bound(range.end_bound().toggled());
/// assert_eq!(range, LineRange::Ray(Ray::new(vec2(0., 0.), vec2(1., 0.))));
///
/// range.set_start_bound(range.start_bound().toggled());
/// assert_eq!(range, LineRange::Line(Line::new(vec2(0., 0.), vec2(1., 0.))));
///
/// // Included at the end only: a ray from the end, the points swapped.
/// range.set_end_bound(LineBound::Included(vec2(2., 0.)));
/// assert_eq!(range, LineRange::Ray(Ray::new(vec2(2., 0.), vec2(0., 0.))));
/// assert_eq!(range.bounds(), [LineBound::Included(vec2(2., 0.)), LineBound::Unbounded(vec2(0., 0.))]);
/// ```
impl<T, const N: usize> LineRange<T, N>
where
    T: Number,
{
    /// The line between these two bounds. See the table of [`LineRange`].
    pub fn from_bounds(start: LineBound<T, N>, end: LineBound<T, N>) -> Self {
        Self::from_bounds_swapped(start, end).0
    }

    /// [`Self::from_bounds`], and whether `from` and `to` were swapped (an unbounded start with an included end).
    pub fn from_bounds_swapped(start: LineBound<T, N>, end: LineBound<T, N>) -> (Self, bool) {
        let (from, to) = (start.pos(), end.pos());
        match (start.is_included(), end.is_included()) {
            (true, true) => (LineRangeOf::Segment(Segment::new(from, to)), false),
            (true, false) => (LineRangeOf::Ray(Ray::new(from, to)), false),
            (false, false) => (LineRangeOf::Line(Line::new(from, to)), false),
            (false, true) => (LineRangeOf::Ray(Ray::new(to, from)), true),
        }
    }

    /// The start bound and the end bound.
    pub fn bounds(&self) -> [LineBound<T, N>; 2] {
        [self.start_bound(), self.end_bound()]
    }

    /// Changes both bounds. Returns whether `from` and `to` were swapped (an unbounded start with an included end).
    pub fn set_bounds(&mut self, start: LineBound<T, N>, end: LineBound<T, N>) -> bool {
        let swapped;
        (*self, swapped) = Self::from_bounds_swapped(start, end);
        swapped
    }

    /// Changes the start bound. Returns whether `from` and `to` were swapped (an unbounded start with an included end).
    pub fn set_start_bound(&mut self, start: LineBound<T, N>) -> bool {
        self.set_bounds(start, self.end_bound())
    }

    /// Changes the end bound. Returns whether `from` and `to` were swapped (an unbounded start with an included end).
    pub fn set_end_bound(&mut self, end: LineBound<T, N>) -> bool {
        self.set_bounds(self.start_bound(), end)
    }
}

/// Reads and writes each [`LineBound`] of a line with a thickness at each end, like [`LineRange`]: when `from` and
/// `to` are swapped, the radii are swapped with them, so each end keeps its thickness.
///
/// ```rust
/// use hexga_math::prelude::*;
/// use hexga_math::hexga_core::prelude::Toggleable;
///
/// let mut line: TickLineRange2 = Tickness::new(Segment::new(vec2(0., 0.), vec2(1., 0.)).into(), [1., 2.]);
/// line.set_start_bound(line.start_bound().toggled());
/// // A ray from the old end, which keeps its radius of `2`.
/// assert_eq!(line.value, LineRange::Ray(Ray::new(vec2(1., 0.), vec2(0., 0.))));
/// assert_eq!(line.radius, [2., 1.]);
/// ```
impl<T, const N: usize> Tickness<LineRange<T, N>, [T; 2]>
where
    T: Number,
{
    /// The start bound and the end bound.
    pub fn bounds(&self) -> [LineBound<T, N>; 2] {
        self.value.bounds()
    }

    /// Changes both bounds. Returns whether `from` and `to` were swapped, with their radius.
    pub fn set_bounds(&mut self, start: LineBound<T, N>, end: LineBound<T, N>) -> bool {
        let swapped = self.value.set_bounds(start, end);
        if swapped {
            self.swap_radius();
        }
        swapped
    }

    /// Changes the start bound. Returns whether `from` and `to` were swapped, with their radius.
    pub fn set_start_bound(&mut self, start: LineBound<T, N>) -> bool {
        self.set_bounds(start, self.value.end_bound())
    }

    /// Changes the end bound. Returns whether `from` and `to` were swapped, with their radius.
    pub fn set_end_bound(&mut self, end: LineBound<T, N>) -> bool {
        self.set_bounds(self.value.start_bound(), end)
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
    pub fn is_included(&self) -> bool { match self  {
        LineBound::Included(_) => true,
        LineBound::Unbounded(_) => false,
    }}

    pub fn is_unbounded(&self) -> bool { match self  {
        LineBound::Included(_) => false,
        LineBound::Unbounded(_) => true,
    }}

    /// `Included` when `included`, else `Unbounded`.
    pub fn new(pos: Vector<T, N>, included: bool) -> Self {
        if included { LineBound::Included(pos) } else { LineBound::Unbounded(pos) }
    }
}

impl<T, const N: usize> GetPosition<T, N> for LineBound<T, N>
where
    T: Copy,
{
    fn pos(&self) -> Vector<T, N> {
        match self {
            LineBound::Included(vector) | LineBound::Unbounded(vector) => *vector,
        }
    }
}

impl<T, const N: usize> SetPosition<T, N> for LineBound<T, N>
where
    T: Copy,
{
    fn set_pos(&mut self, pos: Vector<T, N>) -> bool {
        match self {
            LineBound::Included(vector) | LineBound::Unbounded(vector) => *vector = pos,
        }
        true
    }
}

/// `Included` becomes `Unbounded` and the opposite, at the same position.
impl<T, const N: usize> Toggleable for LineBound<T, N>
where
    T: Copy,
{
    fn toggle(&mut self) {
        *self = Self::new(self.pos(), !self.is_included());
    }
}

/// Construction shared by [`LineOf`], [`RayOf`] and [`SegmentOf`].
pub trait ILine<T>: From<(T, T)> {

    fn new(from_pos: T, to_pos: T) -> Self;
    /// Goes from `pos` to `pos + direction`.
    fn with_direction(pos: T, direction: T) -> Self;
}

/// Shared geometry for lines, rays, and segments.
pub trait LineBounds<T, const N: usize>  : Into<LineRange<T,N>> + From<Line<T,N>> + From<Ray<T,N>> + From<Segment<T,N>>
    where T: Number
{
    fn start_bound(&self) -> LineBound<T,N>;
    fn end_bound(&self) -> LineBound<T,N>;

    fn from_pos(&self) -> Vector<T, N> { self.start_bound().pos() }
    fn to_pos(&self) -> Vector<T, N> { self.end_bound().pos() }
}

pub trait SetLineBounds<T, const N: usize>  : LineBounds<T,N>
    where T: Number
{
    fn set_from_pos(&mut self, from_pos: Vector<T, N>);
    fn set_to_pos(&mut self, to_pos: Vector<T, N>);

    /// Swap the `from` and `to` endpoints, leaving the underlying line unchanged.
    fn swap(&mut self)
    {
        let from = self.from_pos();
        let to = self.to_pos();
        self.set_from_pos(to);
        self.set_to_pos(from);
    }

    fn swaped(&self) -> Self where Self: Copy
    {
        let mut s = *self;
        s.swap();
        s
    }

    /// Reflect the `to` endpoint across the `from` endpoint.
    /// `from` stays fixed; `to` becomes `2*from - to`.
    fn reflect_from(&mut self) {
        let from = self.from_pos();
        let to = self.to_pos();
        self.set_to_pos(from - (to - from));
    }

    /// Reflect the `from` endpoint across the `to` endpoint.
    /// `to` stays fixed; `from` becomes `2*to - from`.
    fn reflect_to(&mut self) {
        let from = self.from_pos();
        let to = self.to_pos();
        self.set_from_pos(to - (from - to));
    }

    /// Reflect the `to` endpoint across the `from` endpoint, returning a new value.
    /// `from` stays fixed; `to` becomes `2*from - to`.
    fn reflected_from(&self) -> Self
    where
        Self: Copy,
    {
        let mut s = *self;
        s.reflect_from();
        s
    }

    /// Reflect the `from` endpoint across the `to` endpoint, returning a new value.
    /// `to` stays fixed; `from` becomes `2*to - from`.
    fn reflected_to(&self) -> Self
    where
        Self: Copy,
    {
        let mut s = *self;
        s.reflect_to();
        s
    }
}

macro_rules! impl_line_bounds {
    ($shape:ident, $variant:ident, $from:ident, $to:ident) => {
        impl<T, const N: usize> SizedOne for $shape<Vector<T, N>>
        where
            T: Number,
        {
            const SIZED_ONE: Self = Self(Vector::ZERO, Vector::ONE);
        }

        impl<T> ILine<T> for $shape<T>
        where
            T: Zero + One + Add<T, Output = T> + Copy,
        {
            fn new(from_pos: T, to_pos: T) -> Self {
                Self(from_pos, to_pos)
            }
            fn with_direction(pos: T, direction: T) -> Self {
                Self(pos, pos + direction)
            }
        }

        impl<T> From<(T, T)> for $shape<T> {
            fn from((from, to): (T, T)) -> Self {
                Self(from, to)
            }
        }
        impl<T> From<$shape<T>> for (T, T) {
            fn from(value: $shape<T>) -> Self {
                (value.0, value.1)
            }
        }

        // `+`/`-` with a vector (moving both points) come from `#[math_vec]`.
        // `*`/`/` with a scalar scale the length, keeping `from` in place.
        impl<T, const N: usize> Mul<T> for $shape<Vector<T, N>>
        where
            T: Number,
        {
            type Output = Self;
            #[inline]
            fn mul(self, rhs: T) -> Self {
                Self(self.0, self.0 + (self.1 - self.0) * rhs)
            }
        }
        impl<T, const N: usize> MulAssign<T> for $shape<Vector<T, N>>
        where
            T: Number,
        {
            #[inline]
            fn mul_assign(&mut self, rhs: T) {
                *self = *self * rhs;
            }
        }
        impl<T, const N: usize> Div<T> for $shape<Vector<T, N>>
        where
            T: Number,
        {
            type Output = Self;
            #[inline]
            fn div(self, rhs: T) -> Self {
                Self(self.0, self.0 + (self.1 - self.0) / rhs)
            }
        }
        impl<T, const N: usize> DivAssign<T> for $shape<Vector<T, N>>
        where
            T: Number,
        {
            #[inline]
            fn div_assign(&mut self, rhs: T) {
                *self = *self / rhs;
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

/// Axis traits of `xyzw.rs`, per component: the axis of both points (`from` then `to`),
/// and the unit constants on both points (so `line.right()` moves the whole line).
macro_rules! impl_line_axis {
    ($shape:ident) => {
        impl_line_axis!($shape, HaveX, iter_x, iter_x_mut, HaveXAndOne, X, HaveXAndMinusOne, MINUS_X);
        impl_line_axis!($shape, HaveY, iter_xy, iter_xy_mut, HaveYAndOne, Y, HaveYAndMinusOne, MINUS_Y);
        impl_line_axis!($shape, HaveZ, iter_xyz, iter_xyz_mut, HaveZAndOne, Z, HaveZAndMinusOne, MINUS_Z);
        impl_line_axis!($shape, HaveW, iter_xyzw, iter_xyzw_mut, HaveWAndOne, W, HaveWAndMinusOne, MINUS_W);
    };
    ($shape:ident, $have:ident, $iter:ident, $iter_mut:ident, $have_one:ident, $one:ident, $have_minus_one:ident, $minus_one:ident) => {
        impl<T, V> $have<T> for $shape<V>
        where
            V: $have<T>,
        {
            fn $iter<'a>(&'a self) -> impl Iterator<Item = &'a T>
            where
                T: 'a,
            {
                self.0.$iter().chain(self.1.$iter())
            }
            fn $iter_mut<'a>(&'a mut self) -> impl Iterator<Item = &'a mut T>
            where
                T: 'a,
            {
                self.0.$iter_mut().chain(self.1.$iter_mut())
            }
        }
        impl<T, V> $have_one<T> for $shape<V>
        where
            V: $have_one<T>,
        {
            const $one: Self = Self(V::$one, V::$one);
        }
        impl<T, V> $have_minus_one<T> for $shape<V>
        where
            V: $have_minus_one<T>,
        {
            const $minus_one: Self = Self(V::$minus_one, V::$minus_one);
        }
    };
}

/// Conversion between line kinds, keeping both points (only the bounds change).
macro_rules! impl_line_convert {
    ($src:ident => $($dst:ident),*) => {
        $(
            impl<T> From<$src<T>> for $dst<T> {
                fn from(value: $src<T>) -> Self {
                    Self(value.0, value.1)
                }
            }
        )*
    };
}
impl_line_convert!(LineOf => RayOf, SegmentOf);
impl_line_convert!(RayOf => LineOf, SegmentOf);
impl_line_convert!(SegmentOf => LineOf, RayOf);

impl_line_axis!(LineOf);
impl_line_axis!(RayOf);
impl_line_axis!(SegmentOf);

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

/// The position of a line or a ray is `from`.
/// Changing it moves both points, keeping the direction.
macro_rules! impl_line_position {
    ($($shape:ident),*) => {
        $(
            impl<T, const N: usize> GetPosition<T, N> for $shape<T, N>
            where
                T: Number,
            {
                fn pos(&self) -> Vector<T, N> {
                    self.from
                }
            }
            impl<T, const N: usize> SetPosition<T, N> for $shape<T, N>
            where
                T: Number,
            {
                fn set_pos(&mut self, pos: Vector<T, N>) -> bool {
                    self.to = pos + (self.to - self.from);
                    self.from = pos;
                    true
                }
            }
        )*
    };
}
impl_line_position!(Line, Ray);

/// The position of a segment is the min corner of its bounding box (see [`GetRectangle`]), not `from`.
/// Changing it moves both points, keeping the direction.
impl<T, const N: usize> GetPosition<T, N> for Segment<T, N>
where
    T: Number,
{
    fn pos(&self) -> Vector<T, N> {
        Min::min(self.from, self.to)
    }
}
impl<T, const N: usize> SetPosition<T, N> for Segment<T, N>
where
    T: Number,
{
    fn set_pos(&mut self, pos: Vector<T, N>) -> bool {
        let delta = pos - self.pos();
        self.from = self.from + delta;
        self.to = self.to + delta;
        true
    }
}
/// The size of the bounding box: with [`GetPosition`], a segment is a [`GetRectangle`].
impl<T, const N: usize> GetSize<T, N> for Segment<T, N>
where
    T: Number,
{
    fn size(&self) -> Vector<T, N> {
        Max::max(self.from, self.to) - Min::min(self.from, self.to)
    }
}

impl<T, const N: usize> GetPosition<T, N> for LineRange<T, N>
where
    T: Number,
{
    fn pos(&self) -> Vector<T, N> {
        match self {
            LineRangeOf::Line(v) => v.pos(),
            LineRangeOf::Ray(v) => v.pos(),
            LineRangeOf::Segment(v) => v.pos(),
        }
    }
}
impl<T, const N: usize> SetPosition<T, N> for LineRange<T, N>
where
    T: Number,
{
    fn set_pos(&mut self, pos: Vector<T, N>) -> bool {
        match self {
            LineRangeOf::Line(v) => v.set_pos(pos),
            LineRangeOf::Ray(v) => v.set_pos(pos),
            LineRangeOf::Segment(v) => v.set_pos(pos),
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

    #[test]
    fn line_axis() {
        let mut segment = Segment::new(vec2i(1, 2), vec2i(3, 4));
        assert_eq!(HaveX::iter_x(&segment).copied().collect::<Vec<_>>(), vec![1, 3]);
        assert_eq!(segment.iter_xy().copied().collect::<Vec<_>>(), vec![1, 2, 3, 4]);
        segment.iter_x_mut().for_each(|x| *x = 0);
        assert_eq!(segment, Segment::new(vec2i(0, 2), vec2i(0, 4)));

        assert_eq!(segment.right(), Segment::new(vec2i(1, 2), vec2i(1, 4)));
        assert_eq!(segment.down(), Segment::new(vec2i(0, 1), vec2i(0, 3)));
        assert_eq!(Ray::<int, 2>::LEFT, Ray::new(vec2i(-1, 0), vec2i(-1, 0)));
    }

    #[test]
    fn line_construct_and_ops() {
        let segment = Segment::with_direction(vec2i(1, 1), vec2i(2, 0));
        assert_eq!(segment, Segment::new(vec2i(1, 1), vec2i(3, 1)));
        assert_eq!(Segment::from((vec2i(1, 1), vec2i(3, 1))), segment);
        assert_eq!(Segment::<int, 2>::SIZED_ONE, Segment::new(vec2i(0, 0), vec2i(1, 1)));

        assert_eq!(Ray::from(segment), Ray::new(vec2i(1, 1), vec2i(3, 1)));
        assert_eq!(Line::from(Ray::from(segment)).direction(), segment.direction());

        assert_eq!(segment + vec2i(1, 2), Segment::new(vec2i(2, 3), vec2i(4, 3)));
        assert_eq!(segment - vec2i(1, 1), Segment::new(vec2i(0, 0), vec2i(2, 0)));
        assert_eq!(segment * 3, Segment::new(vec2i(1, 1), vec2i(7, 1)));
        assert_eq!(segment / 2, Segment::new(vec2i(1, 1), vec2i(2, 1)));

        let mut s = segment;
        s *= 2;
        s /= 4;
        assert_eq!(s, Segment::new(vec2i(1, 1), vec2i(2, 1)));
    }

    #[test]
    fn line_position() {
        let mut line = Line::new(vec2i(3, 1), vec2i(5, 4));
        assert_eq!(line.pos(), vec2i(3, 1));
        line.set_pos(vec2i(0, 0));
        assert_eq!(line, Line::new(vec2i(0, 0), vec2i(2, 3)));
        assert_eq!(Ray::new(vec2i(3, 1), vec2i(5, 4)).moved_by(vec2i(1, 1)), Ray::new(vec2i(4, 2), vec2i(6, 5)));

        // A segment is placed by its bounding box.
        let mut segment = Segment::new(vec2i(5, 1), vec2i(2, 4));
        assert_eq!(segment.pos(), vec2i(2, 1));
        assert_eq!(segment.size(), vec2i(3, 3));
        assert_eq!(segment.rect(), rect2i(2, 1, 3, 3));
        segment.set_pos(vec2i(0, 0));
        assert_eq!(segment, Segment::new(vec2i(3, 0), vec2i(0, 3)));

        let mut range: LineRange<int, 2> = segment.into();
        assert_eq!(range.pos(), vec2i(0, 0));
        range.set_pos(vec2i(1, 1));
        assert_eq!(range, LineRangeOf::Segment(Segment::new(vec2i(4, 1), vec2i(1, 4))));

        let mut tick = Tickness::new(segment, [1, 2]);
        assert_eq!(tick.pos(), segment.pos());
        tick.set_pos(vec2i(1, 1));
        assert_eq!(tick.value, Segment::new(vec2i(4, 1), vec2i(1, 4)));
        assert_eq!(tick.radius, [1, 2]);
    }
}

