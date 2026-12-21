//! The shapes of `hexga_math`, drawn with the current color and thickness of the renderer: see [`GetDrawColor`] and [`GetLineThickness`].
//!
//! ```ignore
//! Draw.set_color(Color::RED).set_thickness(0.1);
//! Segment2::new(vec2(0., 0.), vec2(1., 1.)).draw();
//! DrawOutline::new(rect2(0., 0., 4., 2.)).with_color(Color::BLUE).draw();
//! ```

use super::*;

/// Draws polygons with any [`Drawer`]: `Draw.fill_polygon(&points, Color::RED)`.
///
/// The points can be of any number: they are converted to the one of the vertices ([`Gfloat`]).
pub trait DrawPolygonExt: Drawer + Sized {
    /// A convex polygon, whatever its winding.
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
        let vertices: Vec<_> = points.iter().map(|pos| Vertex::new().with_position(pos.with_z(0.)).with_color(color)).collect();
        // A triangle fan around the first point, counterclockwise: the other side isn't visible.
        let area: Gfloat = (2..points.len()).map(|i| (points[i - 1] - points[0]).cross(points[i] - points[0])).sum();
        let mut indices = Vec::with_capacity((points.len() - 2) * 3);
        for i in 2..points.len() as VertexIndex {
            indices.extend(if area < 0. { [0, i, i - 1] } else { [0, i - 1, i] });
        }
        self.geometry_indexed_with_textures([None; MAX_TEXTURES], &vertices, &indices);
    }

    /// The outline of a closed polygon, centered on its edges, with sharp corners.
    fn stroke_polygon<T>(&mut self, points: &[Vector2<T>], thickness: float, color: Color)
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
        while corners.len() > 1 && corners.first() == corners.last() {
            corners.pop();
        }
        let nb = corners.len();
        if nb < 3 {
            if let [from, to] = corners[..] {
                DrawWith::new((color, LineThickness(thickness)), DrawLine::new(from, to)).draw_in(self);
            }
            return;
        }
        if (0..nb).map(|i| corners[i].cross(corners[(i + 1) % nb])).sum::<Gfloat>() < 0. {
            corners.reverse();
        }

        let color = color.cast_into();
        let normal = |from: GVec2, to: GVec2| {
            let direction = to - from;
            gvec2(direction.y, -direction.x) / direction.length()
        };
        let mut vertices = Vec::with_capacity(nb * 2);
        for i in 0..nb {
            let before = normal(corners[(i + nb - 1) % nb], corners[i]);
            let after = normal(corners[i], corners[(i + 1) % nb]);
            // The corner of the two offset edges. Limited: it goes to the infinite when the edges fold back.
            let corner = (before + after) / Gfloat::max(1. + before.dot(after), 0.25) * (thickness as Gfloat / 2.);
            for pos in [corners[i] + corner, corners[i] - corner] {
                vertices.push(Vertex::new().with_position(pos.with_z(0.)).with_color(color));
            }
        }
        let mut indices = Vec::with_capacity(nb * 6);
        for i in 0..nb {
            let (outside, inside) = ((i * 2) as VertexIndex, (i * 2 + 1) as VertexIndex);
            let (next_outside, next_inside) = (((i + 1) % nb * 2) as VertexIndex, ((i + 1) % nb * 2 + 1) as VertexIndex);
            indices.extend([outside, next_outside, next_inside, outside, next_inside, inside]);
        }
        self.geometry_indexed_with_textures([None; MAX_TEXTURES], &vertices, &indices);
    }
}
impl<D: Drawer> DrawPolygonExt for D {}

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
/// An [`Edge`] is a line with the current thickness, a [`Triangle`] or any convex polygon is filled, with the current color.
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
        let mut indices = Vec::with_capacity((N - 2) * 6);
        for i in 2..N as VertexIndex {
            indices.extend([0, i - 1, i, i, i - 1, 0]);
        }
        drawer.geometry_indexed_with_textures([None; MAX_TEXTURES], &vertices, &indices);
    }
}

/// A shape with a closed outline, see [`DrawOutline`].
pub trait Outline {
    /// The number of its thickness: the one of the shape for a float, `f64` for an integer.
    type Precision: Float;
    /// The points of the outline, in order. The last one is linked to the first one.
    fn outline(&self) -> Vec<GVec2>;
}
impl<T> Outline for Rect<T, 2>
where
    T: DistanceScalar,
    Gfloat: CastFrom<T>,
{
    type Precision = T::Float;
    fn outline(&self) -> Vec<GVec2> {
        let (pos, size): (GVec2, GVec2) = (self.pos.cast_into(), self.size.cast_into());
        vec![pos, pos + gvec2(size.x, 0.), pos + size, pos + gvec2(0., size.y)]
    }
}
impl<T> Outline for Circle<T, 2>
where
    T: DistanceScalar,
    Gfloat: CastFrom<T>,
{
    type Precision = T::Float;
    fn outline(&self) -> Vec<GVec2> {
        Ellipse::new(self.value, Vector::splat(self.radius)).outline()
    }
}
impl<T> Outline for Ellipse<T, 2>
where
    T: DistanceScalar,
    Gfloat: CastFrom<T>,
{
    type Precision = T::Float;
    fn outline(&self) -> Vec<GVec2> {
        let (center, radius): (GVec2, GVec2) = (self.value.cast_into(), self.radius.cast_into());
        let segments = DrawEllipse::<Gfloat>::DEFAULT_SEGMENTS;
        (0..segments)
            .map(|i| {
                let angle = std::f64::consts::TAU as Gfloat * (i as Gfloat / segments as Gfloat);
                center + gvec2(angle.cos() * radius.x, angle.sin() * radius.y)
            })
            .collect()
    }
}
impl<T, const N: usize> Outline for Geometry<Vector<T, 2>, N>
where
    T: DistanceScalar,
    Gfloat: CastFrom<T>,
{
    type Precision = T::Float;
    fn outline(&self) -> Vec<GVec2> {
        self.points.iter().map(|pos| (*pos).cast_into()).collect()
    }
}
/// The edges of a shape: a rectangle, a circle, an ellipse, a [`Triangle`], any polygon.
///
/// The line is centered on the edges: half of the thickness is outside of the shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawOutline<S: Outline> {
    pub shape: S,
    /// `None` for the current color.
    pub color: Option<Color>,
    /// `None` for the current thickness.
    pub thickness: Option<S::Precision>,
}
impl<S: Outline> DrawOutline<S> {
    pub const fn new(shape: S) -> Self {
        Self { shape, color: None, thickness: None }
    }
    pub fn with_color(self, color: impl Into<Option<Color>>) -> Self {
        Self { color: color.into(), ..self }
    }
    pub fn with_thickness(self, thickness: impl Into<Option<S::Precision>>) -> Self {
        Self { thickness: thickness.into(), ..self }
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
        drawer.stroke_polygon::<Gfloat>(&self.shape.outline(), thickness, color);
    }
}

/// A filled triangle, in the current color: a [`Triangle`], in 2D or in 3D. Its points can be in any order.
///
/// In another color: `DrawTriangle::new(a, b, c).with_color(Color::RED)`, see [`DrawWith`].
pub type DrawTriangle<F = float, const N: usize = 2> = Triangle<Vector<F, N>>;

/// Draws a [`DrawTriangle`] with any [`Drawer`]: `Draw.fill_triangle(DrawTriangle::new(...))`.
pub trait DrawTriangleExt: Drawer + Sized {
    fn fill_triangle<F, const N: usize>(&mut self, triangle: DrawTriangle<F, N>)
    where
        DrawTriangle<F, N>: Drawable<Self>,
    {
        triangle.draw_in(self);
    }
}
impl<R: Drawer> DrawTriangleExt for R {}

/// Draws a [`DrawOutline`] with any [`Drawer`]: `Draw.outline(DrawOutline::new(...))`.
pub trait DrawOutlineExt: Drawer + Sized {
    fn outline<S: Outline>(&mut self, outline: DrawOutline<S>)
    where
        float: CastFrom<S::Precision>,
    {
        outline.draw_in(self);
    }
}
impl<R: Drawer> DrawOutlineExt for R {}
