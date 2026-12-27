//! The shapes of `hexga_math`, drawn with the current color and thickness of the renderer: see [`GetDrawColor`] and [`GetLineThickness`].
//!
//! ```ignore
//! Draw.set_color(Color::RED).set_thickness(0.1);
//! Draw.line().from(vec2(0., 0.)).to(vec2(1., 1.));
//! Draw.outline(rect2(0., 0., 4., 2.)).color(Color::BLUE);
//! ```

use super::*;

/// The geometry shared by the shapes, in a color already mixed ([`GetDrawColor::mixed_color`]).
pub(crate) trait PolygonGeometry: Drawer + Sized {
    /// A polygon, convex or not, whatever its winding. [`DrawPolygon`] is the same for any shape, with textures.
    fn fill_polygon<T>(&mut self, points: &[Vector2<T>], color: Color)
    where
        T: Number,
        Gfloat: CastFrom<T>,
    {
        if points.len() < 3 {
            return;
        }
        let points: Vec<GVec2> = points.iter().map(|pos| (*pos).cast_into()).collect();
        let color = color.cast_into();
        let vertices = points.iter().map(|pos| Vertex::new().with_position(pos.with_z(0.)).with_color(color));
        self.extend_indexed_with_textures([None; MAX_TEXTURES], vertices, polygon_indices(&points));
    }

    /// A line along `points`, `thickness` wide, with sharp corners: closed (the last point goes back to the first one) or not.
    ///
    /// `align` places it across the points: `0` centered on them, `1` outside a closed line (whatever its winding) and on the
    /// side of the normal of an open one (its left side: above a line going right), `-1` on the other side, between them a mix.
    fn stroke_path<T>(&mut self, points: &[Vector2<T>], closed: bool, thickness: float, align: float, color: Color)
    where
        T: Number,
        Gfloat: CastFrom<T>,
    {
        // A repeated point has no direction.
        let mut corners: Vec<GVec2> = Vec::with_capacity(points.len());
        for &point in points {
            let point = point.cast_into();
            if corners.last() != Some(&point) {
                corners.push(point);
            }
        }
        if closed {
            while corners.len() > 1 && corners.first() == corners.last() {
                corners.pop();
            }
        }
        let nb = corners.len();
        if nb < 2 {
            return;
        }
        let closed = closed && nb >= 3;
        // Counterclockwise: the right side of each edge is the outside.
        if closed && (0..nb).map(|i| corners[i].cross(corners[(i + 1) % nb])).sum::<Gfloat>() < 0. {
            corners.reverse();
        }
        // The side of `align = 1`: outside a closed line, on the left of an open one.
        let side = |from: GVec2, to: GVec2| {
            let direction = to - from;
            let right = gvec2(direction.y, -direction.x) / direction.length();
            if closed { right } else { -right }
        };
        let (outer, inner) = (((1. + align) / 2. * thickness) as Gfloat, ((1. - align) / 2. * thickness) as Gfloat);

        let color = color.cast_into();
        let vertices = (0..nb).flat_map(|i| {
            let before = (closed || i > 0).then(|| side(corners[(i + nb - 1) % nb], corners[i]));
            let after = (closed || i + 1 < nb).then(|| side(corners[i], corners[(i + 1) % nb]));
            // The corner of the two offset edges. Limited: it goes to the infinite when the edges fold back.
            let corner = match (before, after) {
                (Some(before), Some(after)) => (before + after) / Gfloat::max(1. + before.dot(after), 0.25),
                (Some(side), None) | (None, Some(side)) => side,
                (None, None) => GVec2::ZERO,
            };
            [corners[i] + corner * outer, corners[i] - corner * inner].map(|pos| Vertex::new().with_position(pos.with_z(0.)).with_color(color))
        });
        let edges = if closed { nb } else { nb - 1 };
        let indices = (0..edges).flat_map(|i| {
            let (side, other) = ((i * 2) as VertexIndex, (i * 2 + 1) as VertexIndex);
            let (next_side, next_other) = (((i + 1) % nb * 2) as VertexIndex, ((i + 1) % nb * 2 + 1) as VertexIndex);
            // Counterclockwise: the other side isn't visible.
            match closed {
                true => [side, next_side, next_other, side, next_other, other],
                false => [side, next_other, next_side, side, other, next_other],
            }
        });
        self.extend_indexed_with_textures([None; MAX_TEXTURES], vertices, indices);
    }
}
impl<D: Drawer> PolygonGeometry for D {}

/// What is visible of a line without end.
pub(crate) trait VisibleLineExt: Drawer {
    /// The part of `from + t * direction` that can be visible, from `min` to `max` in `t`.
    ///
    /// Compared with the viewport in clip space, with a margin of its size and of the thickness: it also works in perspective.
    fn visible_part(&self, from: Vec2, direction: Vec2, thickness: float, min: float, max: float) -> Option<(float, float)> {
        let matrix = self.matrix();
        let transform = |x: float, y: float, w: float| matrix * vec4(x, y, 0., w);
        let start = transform(from.x, from.y, 1.);
        let slope = transform(direction.x, direction.y, 0.);
        let [side_x, side_y] = [transform(thickness, 0., 0.), transform(0., thickness, 0.)];
        let margin = [2. + side_x.x.abs() + side_y.x.abs(), 2. + side_x.y.abs() + side_y.y.abs()];

        let (mut min, mut max) = (min, max);
        // Each side of the viewport (and of the camera) is where `value + t * change` is positive.
        let sides = [
            (start.w * margin[0] + start.x, slope.w * margin[0] + slope.x),
            (start.w * margin[0] - start.x, slope.w * margin[0] - slope.x),
            (start.w * margin[1] + start.y, slope.w * margin[1] + slope.y),
            (start.w * margin[1] - start.y, slope.w * margin[1] - slope.y),
            (start.w - 1e-4, slope.w),
        ];
        for (value, change) in sides {
            if change > 0. {
                min = float::max(min, -value / change);
            } else if change < 0. {
                max = float::min(max, -value / change);
            } else if value < 0. {
                return None;
            }
        }
        (min < max && min.is_finite() && max.is_finite()).then_some((min, max))
    }

    /// The visible part of an infinite line, or the whole segment.
    fn visible_segment<T>(&self, line: impl LineBounds<T, 2>, thickness: float) -> Option<Segment2>
    where
        T: Number,
        float: CastFrom<T>,
    {
        let (from, to): (Vec2, Vec2) = (line.from_pos().cast_into(), line.to_pos().cast_into());
        let min = if line.start_bound().is_included() { 0. } else { float::NEG_INFINITY };
        let max = if line.end_bound().is_included() { 1. } else { float::INFINITY };
        if min.is_finite() && max.is_finite() {
            return Some(Segment2::new(from, to));
        }
        let direction = to - from;
        if direction == Vec2::ZERO {
            return None;
        }
        let (min, max) = self.visible_part(from, direction, thickness, min, max)?;
        Some(Segment2::new(from + direction * min, from + direction * max))
    }
}
impl<D: Drawer> VisibleLineExt for D {}

macro_rules! impl_line {
    ($($(#[$doc:meta])* $line:ident),*) => {
        $(
            $(#[$doc])*
            impl<D: Drawer, T> Drawable<D> for $line<T, 2>
            where
                T: Number,
                float: CastFrom<T>,
            {
                type Output = ();
                fn draw_in(&self, drawer: &mut D) {
                    let thickness = drawer.thickness();
                    if let Some(segment) = drawer.visible_segment(*self, thickness) {
                        segment.draw_textured_in(&[DrawTexture::NONE; MAX_TEXTURES], drawer);
                    }
                }
            }
            /// Drawn with the current color, and its own thickness: twice its radius.
            impl<D: Drawer, T> Drawable<D> for Tickness<$line<T, 2>, T>
            where
                T: Number,
                float: CastFrom<T>,
            {
                type Output = ();
                fn draw_in(&self, drawer: &mut D) {
                    DrawWith::new(LineThickness(float::cast_from(self.radius) * 2.), self.value).draw_in(drawer);
                }
            }
        )*
    };
}
impl_line!(
    /// Drawn with the current color and thickness, up to the sides of the viewport.
    Line,
    /// Drawn with the current color and thickness, up to the sides of the viewport.
    Ray,
    /// Drawn with the current color and thickness.
    Segment,
    /// Drawn with the current color and thickness. The parts without end go up to the sides of the viewport.
    LineRange
);

/// A disk when it is included, a ring when it is unbounded. Its size follows the current thickness, with the current color.
impl<D: Drawer, T> Drawable<D> for LineBound<T, 2>
where
    T: Number,
    float: CastFrom<T>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        let circle = Circle::new(self.pos().cast_into(), drawer.thickness() * 2.);
        match self.is_included() {
            true => circle.draw_in(drawer),
            false => DrawOutline::new(circle).draw_in(drawer),
        }
    }
}

/// Filled with the current color.
///
/// To draw only its edges: [`DrawOutline`].
impl<D: Drawer, T> Drawable<D> for Rect<T, 2>
where
    T: Number,
    Gfloat: CastFrom<T>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        GRect2::new(self.pos.cast_into(), self.size.cast_into()).draw_textured_in(&[DrawTexture::NONE; MAX_TEXTURES], drawer);
    }
}
/// Filled with the current color.
///
/// To draw only its edge: [`DrawOutline`].
impl<D: Drawer, T> Drawable<D> for Circle<T, 2>
where
    T: Number,
    Gfloat: CastFrom<T>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        DrawCircle::new(GVec2::cast_from(self.value), Gfloat::cast_from(self.radius)).draw_in(drawer);
    }
}
/// Filled with the current color.
///
/// To draw only its edge: [`DrawOutline`].
impl<D: Drawer, T> Drawable<D> for Ellipse<T, 2>
where
    T: Number,
    Gfloat: CastFrom<T>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        DrawEllipse::new(GVec2::cast_from(self.value), GVec2::cast_from(self.radius)).draw_in(drawer);
    }
}
/// An [`Edge`] is a line with the current thickness, a [`Triangle`] or any polygon is filled, with the current color.
///
/// To draw only the edges of a polygon: [`DrawOutline`].
impl<D: Drawer, T, const N: usize> Drawable<D> for Geometry<Vector<T, 2>, N>
where
    T: Number,
    float: CastFrom<T>,
    Gfloat: CastFrom<T>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        match self.points[..] {
            [from, to] => Segment::new(from, to).draw_in(drawer),
            _ => drawer.fill_polygon(&self.points, drawer.mixed_color()),
        }
    }
}

/// A [`Triangle`] with a color and an uv for each of its points, multiplied by the current color: to draw what is built from other triangles
/// ([`DrawAlong::triangles_in`]...). Only its front is visible: its points are counterclockwise.
impl<D: Drawer> Drawable<D> for Triangle<Vertex> {
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        let color: GColor = drawer.mixed_color().cast_into();
        let vertices = self.points.map(|vertex| vertex.with_color(vertex.color * color));
        drawer.geometry_indexed_with_textures([None; MAX_TEXTURES], &vertices, &[0, 1, 2]);
    }
}

/// A [`Triangle`] or any convex polygon in 3D (a face of a box...), filled with the current color, and seen from both sides. An
/// [`Edge`] isn't drawn: a line has no width in 3D.
impl<D: Drawer, T, const N: usize> Drawable<D> for Geometry<Vector<T, 3>, N>
where
    T: Number,
    Gfloat: CastFrom<T>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        if N < 3 {
            return;
        }
        let color = drawer.mixed_color().cast_into();
        let vertices = self.points.map(|pos| Vertex::new().with_position(pos.cast_into()).with_color(color));
        // A triangle fan around the first point, on each side.
        let indices = (2..N as VertexIndex).flat_map(|i| [0, i - 1, i, i, i - 1, 0]);
        drawer.extend_indexed_with_textures([None; MAX_TEXTURES], vertices, indices);
    }
}

/// A line of an outline: its points, linked in order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OutlinePath {
    pub points: Vec<GVec2>,
    /// The last point is linked to the first one.
    pub closed: bool,
}
impl OutlinePath {
    /// The last point linked to the first one.
    pub fn closed(points: Vec<GVec2>) -> Self {
        Self { points, closed: true }
    }
    pub fn open(points: Vec<GVec2>) -> Self {
        Self { points, closed: false }
    }
}

/// What has an outline, see [`DrawOutline`]: closed (a rectangle, a circle, a polygon...) or not (a segment, a line, a ray, a
/// trajectory: see [`Curve`]).
pub trait Outline {
    /// The number of its thickness: the one of the shape for a float, `f64` for an integer.
    type Precision: Float;
    /// The lines of the outline, in the unit of the current matrix of `drawer`. `segments`: for a curve (its size on the screen
    /// with [`SegmentPrecision::AUTO`]).
    fn outline_in<D: Drawer>(&self, drawer: &D, segments: SegmentPrecision) -> Vec<OutlinePath>;
}
impl<T> Outline for Rect<T, 2>
where
    T: DistanceScalar,
    Gfloat: CastFrom<T>,
{
    type Precision = T::Float;
    fn outline_in<D: Drawer>(&self, _: &D, _: SegmentPrecision) -> Vec<OutlinePath> {
        let (pos, size): (GVec2, GVec2) = (self.pos.cast_into(), self.size.cast_into());
        vec![OutlinePath::closed(vec![pos, pos + gvec2(size.x, 0.), pos + size, pos + gvec2(0., size.y)])]
    }
}
impl<T> Outline for Circle<T, 2>
where
    T: DistanceScalar,
    Gfloat: CastFrom<T>,
{
    type Precision = T::Float;
    fn outline_in<D: Drawer>(&self, drawer: &D, segments: SegmentPrecision) -> Vec<OutlinePath> {
        Ellipse::new(self.value, Vector::splat(self.radius)).outline_in(drawer, segments)
    }
}
impl<T> Outline for Ellipse<T, 2>
where
    T: DistanceScalar,
    Gfloat: CastFrom<T>,
{
    type Precision = T::Float;
    fn outline_in<D: Drawer>(&self, drawer: &D, segments: SegmentPrecision) -> Vec<OutlinePath> {
        let (center, radius): (GVec2, GVec2) = (self.value.cast_into(), self.radius.cast_into());
        let segments = segments.for_arc(drawer, Gfloat::max(radius.x.abs(), radius.y.abs()) as float, float::TAU, 3);
        let points = (0..segments)
            .map(|i| {
                let angle = Gfloat::TAU * (i as Gfloat / segments as Gfloat);
                center + gvec2(angle.cos() * radius.x, angle.sin() * radius.y)
            })
            .collect();
        vec![OutlinePath::closed(points)]
    }
}
impl<T, const N: usize> Outline for Geometry<Vector<T, 2>, N>
where
    T: DistanceScalar,
    Gfloat: CastFrom<T>,
{
    type Precision = T::Float;
    fn outline_in<D: Drawer>(&self, _: &D, _: SegmentPrecision) -> Vec<OutlinePath> {
        vec![OutlinePath::closed(self.points.iter().map(|pos| (*pos).cast_into()).collect())]
    }
}
/// Open: its normal is on its left (above a segment going right).
impl<T> Outline for Segment<T, 2>
where
    T: DistanceScalar,
    Gfloat: CastFrom<T>,
{
    type Precision = T::Float;
    fn outline_in<D: Drawer>(&self, _: &D, _: SegmentPrecision) -> Vec<OutlinePath> {
        vec![OutlinePath::open(vec![self.0.cast_into(), self.1.cast_into()])]
    }
}
/// The outline of the shape it refers to.
impl<S: Outline + ?Sized> Outline for &S {
    type Precision = S::Precision;
    fn outline_in<D: Drawer>(&self, drawer: &D, segments: SegmentPrecision) -> Vec<OutlinePath> {
        S::outline_in(self, drawer, segments)
    }
}
macro_rules! impl_outline_points {
    ($([$($generic:tt)*] $points:ty),*) => {
        $(
            /// The points of a polygon: closed.
            impl<T, $($generic)*> Outline for $points
            where
                T: DistanceScalar,
                Gfloat: CastFrom<T>,
            {
                type Precision = T::Float;
                fn outline_in<D: Drawer>(&self, _: &D, _: SegmentPrecision) -> Vec<OutlinePath> {
                    vec![OutlinePath::closed(self.iter().map(|pos| (*pos).cast_into()).collect())]
                }
            }
        )*
    };
}
impl_outline_points!([] [Vector2<T>], [const N: usize] [Vector2<T>; N], [] Vec<Vector2<T>>);
/// Like a [`Curve`]: closed if it is.
impl<C: TrajectoryPoints<float, 2>> Outline for Trajectory<float, 2, C> {
    type Precision = float;
    fn outline_in<D: Drawer>(&self, drawer: &D, segments: SegmentPrecision) -> Vec<OutlinePath> {
        Curve::new(self).outline_in(drawer, segments)
    }
}
macro_rules! impl_outline_infinite_line {
    ($($line:ident),*) => {
        $(
            /// Open, up to the sides of the viewport: its normal is on its left (above a line going right).
            impl<T> Outline for $line<T, 2>
            where
                T: DistanceScalar,
                float: CastFrom<T>,
            {
                type Precision = T::Float;
                fn outline_in<D: Drawer>(&self, drawer: &D, _: SegmentPrecision) -> Vec<OutlinePath> {
                    match drawer.visible_segment(*self, drawer.thickness()) {
                        Some(segment) => vec![OutlinePath::open(vec![segment.0.cast_into(), segment.1.cast_into()])],
                        None => Vec::new(),
                    }
                }
            }
        )*
    };
}
impl_outline_infinite_line!(Line, Ray);
/// The edges of anything with an [`Outline`]: a rectangle, a circle, an ellipse, a [`Triangle`], any polygon, a segment, a line,
/// a ray, a trajectory ([`Curve`])... The shape itself isn't changed: this is a line along its edges.
///
/// [`Self::align`] places the line: centered on the edges by default (half of it outside, like a [`Tickness`]), outside, inside.
///
/// ```ignore
/// // Outside of the circle, 0.05 wide.
/// Draw.outline(Circle2::new(vec2(0., 0.), 1.)).thickness(0.05).align(1.);
/// // A thick segment: its radius is half of the line.
/// Draw.shape(DrawOutline::from_tickness(Tickness::new(Segment2::new(a, b), 0.02)));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawOutline<S: Outline> {
    pub shape: S,
    /// `None` for the current color.
    pub color: Option<Color>,
    /// `None` for the current thickness.
    pub thickness: Option<S::Precision>,
    /// Where the line is across the edges: `0` centered on them, `1` outside (on the side of the normal of an open shape: the
    /// left of a segment), `-1` inside (the other side), between them a mix.
    pub align: float,
    /// The segments of the curves of the shape.
    pub segments: SegmentPrecision,
}
impl<S: Outline> DrawOutline<S> {
    pub const fn new(shape: S) -> Self {
        Self { shape, color: None, thickness: None, align: 0., segments: SegmentPrecision::AUTO }
    }
    /// The edges of the value of `tickness`, with a line of twice its radius, centered: like the `tickness` is drawn.
    pub fn from_tickness(tickness: Tickness<S, S::Precision>) -> Self {
        let radius = tickness.radius;
        Self::new(tickness.value).with_thickness(radius + radius)
    }
    pub fn with_color(self, color: impl Into<Option<Color>>) -> Self {
        Self { color: color.into(), ..self }
    }
    pub fn with_thickness(self, thickness: impl Into<Option<S::Precision>>) -> Self {
        Self { thickness: thickness.into(), ..self }
    }
    /// `0` centered on the edges, `1` outside, `-1` inside: see [`Self::align`].
    pub fn with_align(self, align: float) -> Self {
        Self { align, ..self }
    }
    pub fn with_segments(self, segments: impl Into<SegmentPrecision>) -> Self {
        Self { segments: segments.into(), ..self }
    }
}
impl<D: Drawer, S: Outline> Drawable<D> for DrawOutline<S>
where
    float: CastFrom<S::Precision>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        let color = drawer.color_mix().apply(self.color.unwrap_or_else(|| drawer.color()));
        let thickness = self.thickness.map_or_else(|| drawer.thickness(), float::cast_from);
        for path in self.shape.outline_in(drawer, self.segments) {
            drawer.stroke_path::<Gfloat>(&path.points, path.closed, thickness, self.align, color);
        }
    }
}

/// A filled triangle, in the current color: a [`Triangle`], in 2D or in 3D. Its points can be in any order.
///
/// In another color: `DrawTriangle::new(a, b, c).with_color(Color::RED)`, see [`DrawWith`].
pub type DrawTriangle<F = float, const N: usize = 2> = Triangle<Vector<F, N>>;

/// Draws a [`DrawTriangle`] with any [`Drawer`]: `Draw.triangle().points([a, b, c])`.
pub trait DrawTriangleExt: Drawer + Sized {
    /// A filled triangle, on `(0, 0)`, `(1, 0)` and `(0, 1)` by default.
    #[inline]
    fn triangle(&mut self) -> Drawing<'_, Self, DrawTriangle> {
        self.shape(DrawTriangle::new(Vec2::ZERO, vec2(1., 0.), vec2(0., 1.)))
    }
}
impl<D: Drawer> DrawTriangleExt for D {}
drawing_properties! {
    impl[] DrawTriangle<> {
        /// In any order.
        points([Vec2; 3]), map_points, get_points: [Vec2; 3] = |shape| shape.points;
    }
}

/// Draws a [`DrawOutline`] with any [`Drawer`]: `Draw.outline(rect).thickness(0.1)`.
pub trait DrawOutlineExt: Drawer + Sized {
    /// The edges of `shape`: a rectangle, a [`Circle`], some points, a trajectory... With the current color and thickness.
    #[inline]
    fn outline<S: Outline>(&mut self, shape: S) -> Drawing<'_, Self, DrawOutline<S>>
    where
        float: CastFrom<S::Precision>,
    {
        self.shape(DrawOutline::new(shape))
    }
}
impl<D: Drawer> DrawOutlineExt for D {}
drawing_properties! {
    impl[S: Outline] DrawOutline<S> {
        /// `0` centered on the edges, `1` outside, `-1` inside: see [`DrawOutline::align`].
        align(float), map_align, get_align: float = |shape| shape.align;
        /// How its curves are cut in segments: a number, or [`SegmentPrecision::AUTO`].
        segments(impl Into<SegmentPrecision>), map_segments, get_segments: SegmentPrecision = |shape| shape.segments;
    }
}

/// A line along some points, with sharp corners, with the current color and thickness: open, or closed ([`Self::with_closed`]).
///
/// A [`DrawOutline`] is the same for a shape.
///
/// ```ignore
/// Draw.path([vec2(0., 0.), vec2(1., 0.), vec2(1., 1.)]).thickness(0.02);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawPath<P> {
    pub points: P,
    /// The last point is linked to the first one.
    pub closed: bool,
    /// Where the line is across the points: `0` centered on them, `1` outside a closed line (whatever its winding) and on the side of
    /// the normal of an open one (its left side: above a line going right), `-1` on the other side, between them a mix.
    pub align: float,
}
impl<P> DrawPath<P> {
    /// Open, centered on the points.
    pub const fn new(points: P) -> Self {
        Self { points, closed: false, align: 0. }
    }
    pub fn with_closed(self, closed: bool) -> Self {
        Self { closed, ..self }
    }
    /// `0` centered on the points, `1` outside, `-1` inside: see [`Self::align`].
    pub fn with_align(self, align: float) -> Self {
        Self { align, ..self }
    }
}
impl<D: Drawer, P: AsRef<[Vec2]>> Drawable<D> for DrawPath<P> {
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        let (thickness, color) = (drawer.thickness(), drawer.mixed_color());
        drawer.stroke_path(self.points.as_ref(), self.closed, thickness, self.align, color);
    }
}
/// Draws a [`DrawPath`] with any [`Drawer`]: `Draw.path(&points).thickness(0.1)`.
pub trait DrawPathExt: Drawer + Sized {
    /// A line along `points` (an array, a slice, a `Vec`...), with the current color and thickness.
    #[inline]
    fn path<P: AsRef<[Vec2]>>(&mut self, points: P) -> Drawing<'_, Self, DrawPath<P>> {
        self.shape(DrawPath::new(points))
    }
}
impl<D: Drawer> DrawPathExt for D {}
drawing_properties! {
    impl[P: AsRef<[Vec2]>] DrawPath<P> {
        /// The last point is linked to the first one.
        closed(bool), map_closed, get_closed: bool = |shape| shape.closed;
        /// `0` centered on the points, `1` outside, `-1` inside: see [`DrawPath::align`].
        align(float), map_align, get_align: float = |shape| shape.align;
    }
}
