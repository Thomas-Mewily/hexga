//! The basic shapes: a quad, an ellipse, a circle, a line.
//!
//! Shapes use normalized device coordinates, with `(-1, -1)` at the bottom left
//! and `(1, 1)` at the top right of the viewport.

use super::*;

/// A filled rectangle, in the current color: a [`Rect2`].
///
/// With a texture stretched on it, in another color: `rect.with_texture(&texture).with(Color::RED)`, see [`Textured`]
/// and [`DrawWith`].
pub type DrawQuad = Rect2;

/// One call to the renderer: the quad joins the last draw call while its textures (and the other parameters) don't change.
impl<F> DrawShape for Rectangle2<F>
where
    F: Float,
    Gfloat: CastFrom<F>,
{
    fn draw_textured_in<D: Drawer>(&self, textures: &DrawTextures<D::Texture>, renderer: &mut D) {
        /// The two triangles of the corners, counterclockwise.
        const INDICES: [VertexIndex; 6] = [0, 1, 2, 0, 2, 3];
        let (min, size): (GVec2, GVec2) = (self.pos.cast_into(), self.size.cast_into());
        let max = min + size;
        let color = renderer.mixed_color().cast_into();
        // The uv (0, 0) is the top left corner.
        let vertex = |x: Gfloat, y: Gfloat, u: Gfloat, v: Gfloat| Vertex {
            pos: GVec3::new(x, y, 0.),
            color,
            uv: std::array::from_fn(|i| textures[i].uv_of(UV::new(u, v))),
        };
        let vertices = [vertex(min.x, min.y, 0., 1.), vertex(max.x, min.y, 1., 1.), vertex(max.x, max.y, 1., 0.), vertex(min.x, max.y, 0., 0.)];
        renderer.geometry_indexed_with_textures(textures.each_ref().map(DrawTexture::texture), &vertices, &INDICES);
    }
}

/// The radius of a [`DrawEllipse`]: one for each axis (a vector), or the same for both (a circle).
pub trait EllipseRadius<F>: Copy {
    /// The radius along each axis.
    fn radius_xy(self) -> Vector2<F>;
}
impl<F: Float> EllipseRadius<F> for F {
    fn radius_xy(self) -> Vector2<F> {
        Vector2::splat(self)
    }
}
impl<F: Float> EllipseRadius<F> for Vector2<F> {
    fn radius_xy(self) -> Vector2<F> {
        self
    }
}

/// A filled ellipse, made of triangles (see [`SegmentPrecision`]: chosen from its size on the screen by default), in the current color. A texture is stretched on its bounding box, see [`Textured`].
///
/// `R` is the radius (see [`EllipseRadius`]): a vector for an ellipse, the same for both axes for a [`DrawCircle`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawEllipse<F: Float = float, R = Vector2<F>> {
    /// The center and the radius.
    pub ellipse: Tickness<Vector2<F>, R>,
    /// The number of triangles (at least 3). By default, chosen from its size on the screen.
    pub segments: SegmentPrecision,
}

/// A filled circle, made of triangles (see [`SegmentPrecision`]): a [`DrawEllipse`] with the same radius on both axes.
///
/// In normalized device coordinates, a circle is stretched like the viewport: use a [`DrawEllipse`] to correct it.
pub type DrawCircle<F = float> = DrawEllipse<F, F>;

impl<F: Float, R> DrawEllipse<F, R> {
    /// The segments of an ellipse without a drawer to choose them.
    pub const DEFAULT_SEGMENTS: usize = 32;

    pub fn new(center: Vector2<F>, radius: R) -> Self {
        Self::from_ellipse(Tickness::new(center, radius))
    }
    /// From an [`Ellipse`] or a [`Circle`].
    pub fn from_ellipse(ellipse: Tickness<Vector2<F>, R>) -> Self {
        Self { ellipse, segments: SegmentPrecision::AUTO }
    }
    /// A number of triangles (`with_segments(6)`), or [`SegmentPrecision::AUTO`].
    pub fn with_segments(self, segments: impl Into<SegmentPrecision>) -> Self {
        Self { segments: segments.into(), ..self }
    }
}
/// A circle as an ellipse.
impl<F: Float> From<DrawCircle<F>> for DrawEllipse<F> {
    fn from(circle: DrawCircle<F>) -> Self {
        DrawEllipse::new(circle.ellipse.value, circle.ellipse.radius.radius_xy()).with_segments(circle.segments)
    }
}

impl<D: Drawer, F, R> Drawable<D> for DrawEllipse<F, R>
where
    F: Float,
    R: EllipseRadius<F>,
    Gfloat: CastFrom<F>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        self.draw_textured_in(&[DrawTexture::NONE; MAX_TEXTURES], drawer);
    }
}
impl<F, R> DrawShape for DrawEllipse<F, R>
where
    F: Float,
    R: EllipseRadius<F>,
    Gfloat: CastFrom<F>,
{
    fn draw_textured_in<D: Drawer>(&self, textures: &DrawTextures<D::Texture>, renderer: &mut D) {
        let color = renderer.mixed_color().cast_into();
        let (center, radius): (GVec2, GVec2) = (self.ellipse.value.cast_into(), self.ellipse.radius.radius_xy().cast_into());
        let segments = self.segments.for_arc(renderer, Gfloat::max(radius.x.abs(), radius.y.abs()) as float, float::TAU, 3);
        let vertex = |pos: GVec2| {
            // From the top left corner of the bounding box.
            let local = |offset: Gfloat, radius: Gfloat| if radius == 0. { 0.5 } else { offset / radius / 2. + 0.5 };
            let local = UV::new(local(pos.x - center.x, radius.x), 1. - local(pos.y - center.y, radius.y));
            let mut vertex = Vertex::new().with_position(pos.with_z(0.)).with_color(color);
            vertex.uv = std::array::from_fn(|i| textures[i].uv_of(local));
            vertex
        };

        // A triangle fan around the center, counterclockwise.
        let edge = (0..segments).map(|i| {
            let angle = Gfloat::TAU * (i as Gfloat / segments as Gfloat);
            vertex(center + gvec2(angle.cos() * radius.x, angle.sin() * radius.y))
        });
        let indices = (0..segments).flat_map(|i| [0, (i + 1) as VertexIndex, ((i + 1) % segments + 1) as VertexIndex]);
        renderer.extend_indexed_with_textures(textures.each_ref().map(DrawTexture::texture), std::iter::once(vertex(center)).chain(edge), indices);
    }
}

/// A [`DrawEllipse`] with the default number of segments.
impl<F> DrawShape for Ellipse<F, 2>
where
    F: Float,
    Gfloat: CastFrom<F>,
{
    fn draw_textured_in<D: Drawer>(&self, textures: &DrawTextures<D::Texture>, renderer: &mut D) {
        DrawEllipse::from_ellipse(*self).draw_textured_in(textures, renderer)
    }
}
/// A [`DrawCircle`] with the default number of segments.
impl<F> DrawShape for Circle<F, 2>
where
    F: Float,
    Gfloat: CastFrom<F>,
{
    fn draw_textured_in<D: Drawer>(&self, textures: &DrawTextures<D::Texture>, renderer: &mut D) {
        DrawCircle::from_ellipse(*self).draw_textured_in(textures, renderer)
    }
}

/// A line between two points, with the current color and thickness: a [`Segment`]. Only drawn in 2D: a line has no width in 3D.
///
/// With another color and thickness: `DrawLine::new(from, to).with_thickness(0.1).with_color(Color::RED)`, see [`DrawWith`].
///
/// For a texture or a shader, its vertices have two uv:
/// - `uv0`: from `0` to `1` along the line (from `from` to `to`), and across it (`0` on its left side), in the part
///   of the first texture (see [`Textured`]).
/// - `uv1`: the distance along the line from `from`, and from its middle (positive on its left side), in units of the world:
///   a pattern that keeps its size whatever the length of the line (see the `shader_line` example).
pub type DrawLine<F = float, const N: usize = 2> = Segment<F, N>;

impl<F> DrawShape for Segment<F, 2>
where
    F: Float,
    Gfloat: CastFrom<F>,
{
    fn draw_textured_in<D: Drawer>(&self, textures: &DrawTextures<D::Texture>, renderer: &mut D) {
        let (from, to): (GVec2, GVec2) = (self.from.cast_into(), self.to.cast_into());
        let direction = to - from;
        let length = direction.length();
        if length == 0. {
            return;
        }
        // Half of the thickness, on the left of the direction.
        let half = renderer.thickness() as Gfloat / 2.;
        let normal = gvec2(-direction.y, direction.x) * (half / length);
        // `along` from 0 to 1, `side` 1 on the left and -1 on the right.
        let (color, texture) = (renderer.mixed_color().cast_into(), &textures[0]);
        let vertex = |pos: GVec2, along: Gfloat, side: Gfloat| {
            let mut vertex = Vertex::new().with_position(pos.with_z(0.)).with_color(color);
            vertex.uv[0] = texture.uv_of(UV::new(along, 0.5 - side / 2.));
            vertex.uv[1] = UV::new(along * length, side * half);
            vertex
        };
        // Counterclockwise: along the right side, then back along the left side.
        let vertices = [vertex(from - normal, 0., -1.), vertex(to - normal, 1., -1.), vertex(to + normal, 1., 1.), vertex(from + normal, 0., 1.)];
        renderer.geometry_indexed_with_textures(textures.each_ref().map(DrawTexture::texture), &vertices, &[0, 1, 2, 0, 2, 3]);
    }
}

/// Draws a [`DrawQuad`] with any [`Drawer`]: `Draw.quad().rect(rect)`.
pub trait DrawQuadExt: Drawer + Sized {
    /// A filled rectangle, from `(0, 0)` to `(1, 1)` by default.
    #[inline]
    fn quad(&mut self) -> Drawing<'_, Self, DrawQuad> {
        self.shape(DrawQuad::SIZED_ONE)
    }
}
impl<D: Drawer> DrawQuadExt for D {}
impl<D: Drawer, T: DrawState<D>> Drawing<'_, D, DrawQuad, T> {
    /// `size` big, around `center`.
    #[inline]
    pub fn centered(self, center: Vec2, size: Vec2) -> Self {
        self.rect(Rect2::new_centered(center, size))
    }
}
drawing_properties! {
    impl[] DrawQuad<> {
        rect(Rect2), map_rect, get_rect: Rect2 = |shape| *shape;
        /// Its min corner.
        pos(Vec2), map_pos, get_pos: Vec2 = |shape| shape.pos;
        /// Its size, from [`Self::pos`].
        size(Vec2), map_size, get_size: Vec2 = |shape| shape.size;
    }
}

/// Draws a [`DrawEllipse`] with any [`Drawer`]: `Draw.ellipse().center(center).radius(radius)`.
pub trait DrawEllipseExt: Drawer + Sized {
    /// A filled ellipse, of radius `1` on the origin by default.
    #[inline]
    fn ellipse(&mut self) -> Drawing<'_, Self, DrawEllipse> {
        self.shape(DrawEllipse::new(Vec2::ZERO, Vec2::ONE))
    }
}
impl<D: Drawer> DrawEllipseExt for D {}

/// Draws a [`DrawCircle`] with any [`Drawer`]: `Draw.circle().center(center).radius(radius)`.
pub trait DrawCircleExt: Drawer + Sized {
    /// A filled circle, of radius `1` on the origin by default.
    #[inline]
    fn circle(&mut self) -> Drawing<'_, Self, DrawCircle> {
        self.shape(DrawCircle::new(Vec2::ZERO, 1.))
    }
}
impl<D: Drawer> DrawCircleExt for D {}

// The circles and the ellipses.
drawing_properties! {
    impl[R: EllipseRadius<float>] DrawEllipse<float, R> {
        center(Vec2), map_center, get_center: Vec2 = |shape| shape.ellipse.value;
        /// A number for a circle, one for each axis for an ellipse.
        radius(R), map_radius, get_radius: R = |shape| shape.ellipse.radius;
        /// The number of triangles, or [`SegmentPrecision::AUTO`].
        segments(impl Into<SegmentPrecision>), map_segments, get_segments: SegmentPrecision = |shape| shape.segments;
    }
}

/// Draws a [`DrawLine`] with any [`Drawer`]: `Draw.line().from(a).to(b)`.
pub trait DrawLineExt: Drawer + Sized {
    /// A line between two points, from `(0, 0)` to `(1, 1)` by default, with the current color and thickness.
    #[inline]
    fn line(&mut self) -> Drawing<'_, Self, DrawLine> {
        self.shape(DrawLine::SIZED_ONE)
    }
}
impl<D: Drawer> DrawLineExt for D {}
drawing_properties! {
    impl[] DrawLine<> {
        from(Vec2), map_from, get_from: Vec2 = |shape| shape.from;
        to(Vec2), map_to, get_to: Vec2 = |shape| shape.to;
    }
}
