//! The shapes of `hexga_math`, drawn with the current color and thickness of the renderer: see [`GetDrawColor`] and [`GetLineThickness`].
//!
//! ```ignore
//! Draw.set_color(Color::RED).set_thickness(0.1);
//! Segment2::new(vec2(0., 0.), vec2(1., 1.)).draw();
//! DrawOutline::new(rect2(0., 0., 4., 2.)).with_color(Color::BLUE).draw();
//! ```

use super::*;

fn to_vec2<T>(pos: Vector<T, 2>) -> Vec2
where
    T: Number,
    float: CastFrom<T>,
{
    vec2(float::cast_from(pos.x), float::cast_from(pos.y))
}

fn cross(a: Vec2, b: Vec2) -> float {
    a.x * b.y - a.y * b.x
}

/// A convex polygon, whatever its winding.
pub(crate) fn fill_polygon<R: Drawer>(points: &[Vec2], color: Color, drawer: &mut R) {
    if points.len() < 3 {
        return;
    }
    let vertices: Vec<_> = points.iter().map(|pos| Vertex::new().with_position(vec3(pos.x, pos.y, 0.)).with_color(color)).collect();
    // A triangle fan around the first point, counterclockwise: the other side isn't visible.
    let area: float = (2..points.len()).map(|i| cross(points[i - 1] - points[0], points[i] - points[0])).sum();
    let mut indices = Vec::with_capacity((points.len() - 2) * 3);
    for i in 2..points.len() as VertexIndex {
        indices.extend(if area < 0. { [0, i, i - 1] } else { [0, i - 1, i] });
    }
    drawer.geometry_indexed_with_textures([None; MAX_TEXTURES], &vertices, &indices);
}

/// The outline of a closed polygon, centered on its edges, with sharp corners.
fn stroke_polygon<R: Drawer>(points: &[Vec2], thickness: float, color: Color, drawer: &mut R) {
    // A repeated point has no direction.
    let mut corners: Vec<Vec2> = Vec::with_capacity(points.len());
    for &point in points {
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
            DrawLine::new(from, to).with_thickness(thickness).with(color).draw_in(drawer);
        }
        return;
    }
    if (0..nb).map(|i| cross(corners[i], corners[(i + 1) % nb])).sum::<float>() < 0. {
        corners.reverse();
    }

    let normal = |from: Vec2, to: Vec2| {
        let direction = to - from;
        vec2(direction.y, -direction.x) / direction.x.hypot(direction.y)
    };
    let mut vertices = Vec::with_capacity(nb * 2);
    for i in 0..nb {
        let before = normal(corners[(i + nb - 1) % nb], corners[i]);
        let after = normal(corners[i], corners[(i + 1) % nb]);
        // The corner of the two offset edges. Limited: it goes to the infinite when the edges fold back.
        let corner = (before + after) / float::max(1. + before.x * after.x + before.y * after.y, 0.25) * (thickness / 2.);
        for pos in [corners[i] + corner, corners[i] - corner] {
            vertices.push(Vertex::new().with_position(vec3(pos.x, pos.y, 0.)).with_color(color));
        }
    }
    let mut indices = Vec::with_capacity(nb * 6);
    for i in 0..nb {
        let (outside, inside) = ((i * 2) as VertexIndex, (i * 2 + 1) as VertexIndex);
        let (next_outside, next_inside) = (((i + 1) % nb * 2) as VertexIndex, ((i + 1) % nb * 2 + 1) as VertexIndex);
        indices.extend([outside, next_outside, next_inside, outside, next_inside, inside]);
    }
    drawer.geometry_indexed_with_textures([None; MAX_TEXTURES], &vertices, &indices);
}

/// The part of `from + t * direction` that can be visible, from `min` to `max` in `t`.
///
/// Compared with the viewport in clip space, with a margin of its size and of the thickness: it also works in perspective.
pub(crate) fn visible_part(matrix: &Mat4, from: Vec2, direction: Vec2, thickness: float, min: float, max: float) -> Option<(float, float)> {
    let transform = |x: float, y: float, w: float| *matrix * vec4(x, y, 0., w);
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
fn drawn_segment<R: Drawer>(line: LineRange2, thickness: float, drawer: &R) -> Option<Segment2> {
    let (from, to) = (line.from_pos(), line.to_pos());
    let min = if line.start_bound().is_included() { 0. } else { float::NEG_INFINITY };
    let max = if line.end_bound().is_included() { 1. } else { float::INFINITY };
    if min.is_finite() && max.is_finite() {
        return Some(Segment2::new(from, to));
    }
    let direction = to - from;
    if direction == Vec2::ZERO {
        return None;
    }
    let (min, max) = visible_part(&drawer.matrix(), from, direction, thickness, min, max)?;
    Some(Segment2::new(from + direction * min, from + direction * max))
}

fn to_line_range2<T>(line: impl LineBounds<T, 2>) -> LineRange2
where
    T: Number,
    float: CastFrom<T>,
{
    let bound = |bound: LineBound<T, 2>| LineBound::new(to_vec2(bound.pos()), bound.is_included());
    LineRange2::from_bounds(bound(line.start_bound()), bound(line.end_bound()))
}

macro_rules! impl_line {
    ($($(#[$doc:meta])* $line:ident),*) => {
        $(
            $(#[$doc])*
            impl<T> Drawable for $line<T, 2>
            where
                T: Number,
                float: CastFrom<T>,
            {
                fn draw_in<D: Drawer>(&self, drawer: &mut D) {
                    let thickness = drawer.thickness();
                    if let Some(segment) = drawn_segment(to_line_range2(*self), thickness, drawer) {
                        DrawLine::from_segment(segment).with_thickness(thickness).draw_in(drawer);
                    }
                }
            }
            /// Drawn with the current color, and its own thickness: twice its radius.
            impl<T> Drawable for Tickness<$line<T, 2>, T>
            where
                T: Number,
                float: CastFrom<T>,
            {
                fn draw_in<D: Drawer>(&self, drawer: &mut D) {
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
impl<T> Drawable for LineBound<T, 2>
where
    T: Number,
    float: CastFrom<T>,
{
    fn draw_in<D: Drawer>(&self, drawer: &mut D) {
        let circle = Circle::new(to_vec2(self.pos()), drawer.thickness() * 2.);
        match self.is_included() {
            true => circle.draw_in(drawer),
            false => DrawOutline::new(circle).draw_in(drawer),
        }
    }
}

/// Filled with the current color.
///
/// To draw only its edges: [`DrawOutline`].
impl<T> Drawable for Rect<T, 2>
where
    T: Number,
    float: CastFrom<T>,
{
    fn draw_in<D: Drawer>(&self, drawer: &mut D) {
        Rect2::new(to_vec2(self.pos), to_vec2(self.size)).draw_textured_in(&DrawTextures::default(), drawer);
    }
}
/// Filled with the current color.
///
/// To draw only its edge: [`DrawOutline`].
impl<T> Drawable for Circle<T, 2>
where
    T: Number,
    float: CastFrom<T>,
{
    fn draw_in<D: Drawer>(&self, drawer: &mut D) {
        DrawCircle::new(to_vec2(self.value), float::cast_from(self.radius)).draw_in(drawer);
    }
}
/// Filled with the current color.
///
/// To draw only its edge: [`DrawOutline`].
impl<T> Drawable for Ellipse<T, 2>
where
    T: Number,
    float: CastFrom<T>,
{
    fn draw_in<D: Drawer>(&self, drawer: &mut D) {
        DrawEllipse::new(to_vec2(self.value), to_vec2(self.radius)).draw_in(drawer);
    }
}
/// An [`Edge`] is a line with the current thickness, a [`Triangle`] or any convex polygon is filled, with the current color.
///
/// To draw only the edges of a polygon: [`DrawOutline`].
impl<T, const N: usize> Drawable for Geometry<Vector<T, 2>, N>
where
    T: Number,
    float: CastFrom<T>,
{
    fn draw_in<D: Drawer>(&self, drawer: &mut D) {
        let points = self.points.map(to_vec2);
        match points[..] {
            [from, to] => Segment2::new(from, to).draw_in(drawer),
            _ => fill_polygon(&points, drawer.mixed_color(), drawer),
        }
    }
}

/// A [`Triangle`] or any convex polygon in 3D (a face of a box...), filled with the current color, and seen from both sides. An
/// [`Edge`] isn't drawn: a line has no width in 3D.
impl<T, const N: usize> Drawable for Geometry<Vector<T, 3>, N>
where
    T: Number,
    float: CastFrom<T>,
{
    fn draw_in<D: Drawer>(&self, drawer: &mut D) {
        if N < 3 {
            return;
        }
        let color = drawer.mixed_color();
        let vertices = self.points.map(|pos| Vertex::new().with_position(vec3(float::cast_from(pos.x), float::cast_from(pos.y), float::cast_from(pos.z))).with_color(color));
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
    /// The points of the outline, in order. The last one is linked to the first one.
    fn outline(&self) -> Vec<Vec2>;
}
impl<T> Outline for Rect<T, 2>
where
    T: Number,
    float: CastFrom<T>,
{
    fn outline(&self) -> Vec<Vec2> {
        let (pos, size) = (to_vec2(self.pos), to_vec2(self.size));
        vec![pos, pos + vec2(size.x, 0.), pos + size, pos + vec2(0., size.y)]
    }
}
impl<T> Outline for Circle<T, 2>
where
    T: Number,
    float: CastFrom<T>,
{
    fn outline(&self) -> Vec<Vec2> {
        ellipse_outline(to_vec2(self.value), Vec2::splat(float::cast_from(self.radius)))
    }
}
impl<T> Outline for Ellipse<T, 2>
where
    T: Number,
    float: CastFrom<T>,
{
    fn outline(&self) -> Vec<Vec2> {
        ellipse_outline(to_vec2(self.value), to_vec2(self.radius))
    }
}
impl<T, const N: usize> Outline for Geometry<Vector<T, 2>, N>
where
    T: Number,
    float: CastFrom<T>,
{
    fn outline(&self) -> Vec<Vec2> {
        self.points.iter().map(|pos| to_vec2(*pos)).collect()
    }
}
fn ellipse_outline(center: Vec2, radius: Vec2) -> Vec<Vec2> {
    let segments = DrawEllipse::<float>::DEFAULT_SEGMENTS;
    (0..segments)
        .map(|i| {
            let angle = std::f64::consts::TAU as float * (i as float / segments as float);
            center + vec2(angle.cos() * radius.x, angle.sin() * radius.y)
        })
        .collect()
}

/// The edges of a shape: a rectangle, a circle, an ellipse, a [`Triangle`], any polygon.
///
/// The line is centered on the edges: half of the thickness is outside of the shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawOutline<S> {
    pub shape: S,
    /// `None` for the current color.
    pub color: Option<Color>,
    /// `None` for the current thickness.
    pub thickness: Option<float>,
}
impl<S> DrawOutline<S> {
    pub const fn new(shape: S) -> Self {
        Self { shape, color: None, thickness: None }
    }
    pub fn with_color(self, color: impl Into<Option<Color>>) -> Self {
        Self { color: color.into(), ..self }
    }
    pub fn with_thickness(self, thickness: impl Into<Option<float>>) -> Self {
        Self { thickness: thickness.into(), ..self }
    }
}
impl<S: Outline> Drawable for DrawOutline<S> {
    fn draw_in<D: Drawer>(&self, drawer: &mut D) {
        let color = drawer.color_mix().apply(self.color.unwrap_or_else(|| drawer.color()));
        let thickness = self.thickness.unwrap_or_else(|| drawer.thickness());
        stroke_polygon(&self.shape.outline(), thickness, color, drawer);
    }
}

/// A filled triangle. Its points can be in any order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawTriangle {
    pub triangle: Triangle<Vec2>,
    pub color: Color,
}
impl DrawTriangle {
    pub fn new(a: Vec2, b: Vec2, c: Vec2, color: Color) -> Self {
        Self::from_triangle(Triangle::<Vec2>::new(a, b, c), color)
    }
    pub fn from_triangle(triangle: Triangle<Vec2>, color: Color) -> Self {
        Self { triangle, color }
    }
    pub fn with_color(self, color: Color) -> Self {
        Self { color, ..self }
    }
}
impl Drawable for DrawTriangle {
    fn draw_in<D: Drawer>(&self, drawer: &mut D) {
        fill_polygon(&self.triangle.points, drawer.color_mix().apply(self.color), drawer);
    }
}

/// Draws a [`DrawTriangle`] with any [`Drawer`]: `Draw.triangle(DrawTriangle::new(...))`.
pub trait DrawTriangleExt: Drawer + Sized {
    fn triangle(&mut self, triangle: DrawTriangle) {
        triangle.draw_in(self);
    }
}
impl<R: Drawer> DrawTriangleExt for R {}

/// Draws a [`DrawOutline`] with any [`Drawer`]: `Draw.outline(DrawOutline::new(...))`.
pub trait DrawOutlineExt: Drawer + Sized {
    fn outline<S: Outline>(&mut self, outline: DrawOutline<S>) {
        outline.draw_in(self);
    }
}
impl<R: Drawer> DrawOutlineExt for R {}
