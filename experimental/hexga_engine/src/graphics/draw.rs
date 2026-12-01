//! [`Drawable`]: something that draws itself, and basic shapes ([`Quad`], [`Ellipse`], [`Circle`], [`Line`]).
//!
//! The shapes are in normalized device coordinates (the camera is not applied yet):
//! `(-1, -1)` is the bottom left of the viewport, `(1, 1)` its top right.
use super::*;

/// Something that draws itself with an immediate renderer.
///
/// ```ignore
/// Circle::new(vec2(0., 0.), 0.5, Color::RED).with_segments(48).draw();
/// ```
pub trait Drawable {
    /// Draws with [`Draw`].
    fn draw(&mut self) {
        self.draw_in(&mut Draw)
    }

    /// Draws with any renderer: [`Draw`], an [`ImmediateRenderBuilder`]...
    fn draw_in<R>(&mut self, renderer: &mut R)
    where
        R: ImmediateRendering;
}

/// Updates (see [`Updatable`]) then draws (see [`Drawable`]).
pub trait UpdateAndDraw<P = Duration>: Updatable<P> + Drawable {
    fn update_and_draw(&mut self, dt: P) {
        Updatable::<P>::update(self, dt);
        self.draw();
    }
}
impl<S, P> UpdateAndDraw<P> for S where S: Updatable<P> + Drawable + ?Sized {}

/// Draws every value, in order.
impl<T> Drawable for [T]
where
    T: Drawable,
{
    fn draw_in<R>(&mut self, renderer: &mut R)
    where
        R: ImmediateRendering,
    {
        for value in self.iter_mut() {
            value.draw_in(renderer);
        }
    }
}

impl<T> Drawable for Option<T>
where
    T: Drawable,
{
    fn draw_in<R>(&mut self, renderer: &mut R)
    where
        R: ImmediateRendering,
    {
        if let Some(value) = self {
            value.draw_in(renderer);
        }
    }
}

/// Draws the current frame.
impl<T, S> Drawable for AnimatedOf<T, S>
where
    T: Drawable,
{
    fn draw_in<R>(&mut self, renderer: &mut R)
    where
        R: ImmediateRendering,
    {
        if let Some(frame) = self.value_mut() {
            frame.draw_in(renderer);
        }
    }
}

/// A filled rectangle, with an optional texture stretched on it.
///
/// Named `Quad` because `Rectangle` is already the math type.
#[derive(Clone, Debug, PartialEq)]
pub struct Quad {
    pub rect: Rect2,
    /// Multiplied by the texture.
    pub color: Color,
    pub texture: Option<Texture>,
}

impl Quad {
    pub fn new(rect: Rect2, color: Color) -> Self {
        Self { rect, color, texture: None }
    }
    /// The whole texture is stretched on the rectangle.
    pub fn with_texture(self, texture: impl Into<Option<Texture>>) -> Self {
        Self {
            texture: texture.into(),
            ..self
        }
    }
    pub fn with_color(self, color: Color) -> Self {
        Self { color, ..self }
    }
}

impl Drawable for Quad {
    fn draw_in<R>(&mut self, renderer: &mut R)
    where
        R: ImmediateRendering,
    {
        let min = self.rect.pos;
        let max = self.rect.pos + self.rect.size;
        let vertex = |x: float, y: float, u: float, v: float| Vertex::new().with_position(vec3(x, y, 0.)).with_uv(vec2(u, v)).with_color(self.color);
        // The uv (0, 0) is the top left pixel of the texture.
        let vertices = [vertex(min.x, min.y, 0., 1.), vertex(max.x, min.y, 1., 1.), vertex(max.x, max.y, 1., 0.), vertex(min.x, max.y, 0., 0.)];
        renderer.with_texture(self.texture.clone(), |r| r.geometry(&vertices, &[0, 1, 2, 0, 2, 3]));
    }
}

/// A filled ellipse, made of `segments` triangles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ellipse {
    pub center: Vec2,
    /// Half of the width and of the height.
    pub radius: Vec2,
    pub color: Color,
    /// The number of triangles. At least 3.
    pub segments: usize,
}

impl Ellipse {
    pub const DEFAULT_SEGMENTS: usize = 32;

    pub fn new(center: Vec2, radius: Vec2, color: Color) -> Self {
        Self {
            center,
            radius,
            color,
            segments: Self::DEFAULT_SEGMENTS,
        }
    }
    pub fn with_segments(self, segments: usize) -> Self {
        Self { segments, ..self }
    }
    pub fn with_color(self, color: Color) -> Self {
        Self { color, ..self }
    }
}

impl Drawable for Ellipse {
    fn draw_in<R>(&mut self, renderer: &mut R)
    where
        R: ImmediateRendering,
    {
        let segments = Ord::max(self.segments, 3);
        let vertex = |pos: Vec2| Vertex::new().with_position(vec3(pos.x, pos.y, 0.)).with_color(self.color);

        // A triangle fan around the center, counterclockwise.
        let mut vertices = Vec::with_capacity(segments + 1);
        vertices.push(vertex(self.center));
        for i in 0..segments {
            let angle = std::f32::consts::TAU * (i as float / segments as float);
            vertices.push(vertex(self.center + vec2(angle.cos() * self.radius.x, angle.sin() * self.radius.y)));
        }

        let mut indices = Vec::with_capacity(segments * 3);
        for i in 0..segments {
            indices.extend([0, (i + 1) as VertexIndex, ((i + 1) % segments + 1) as VertexIndex]);
        }
        renderer.with_texture(None, |r| r.geometry(&vertices, &indices));
    }
}

/// A filled circle, made of `segments` triangles.
///
/// In normalized device coordinates, a circle is stretched like the viewport: use an [`Ellipse`] to correct it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circle {
    pub center: Vec2,
    pub radius: float,
    pub color: Color,
    /// The number of triangles. At least 3.
    pub segments: usize,
}

impl Circle {
    pub fn new(center: Vec2, radius: float, color: Color) -> Self {
        Self {
            center,
            radius,
            color,
            segments: Ellipse::DEFAULT_SEGMENTS,
        }
    }
    pub fn with_segments(self, segments: usize) -> Self {
        Self { segments, ..self }
    }
    pub fn with_color(self, color: Color) -> Self {
        Self { color, ..self }
    }
}

impl From<Circle> for Ellipse {
    fn from(circle: Circle) -> Self {
        Ellipse::new(circle.center, vec2(circle.radius, circle.radius), circle.color).with_segments(circle.segments)
    }
}

impl Drawable for Circle {
    fn draw_in<R>(&mut self, renderer: &mut R)
    where
        R: ImmediateRendering,
    {
        Ellipse::from(*self).draw_in(renderer)
    }
}

/// A segment between two points, with a thickness.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub from: Vec2,
    pub to: Vec2,
    pub thickness: float,
    pub color: Color,
}

impl Line {
    pub const DEFAULT_THICKNESS: float = 0.01;

    pub fn new(from: Vec2, to: Vec2, color: Color) -> Self {
        Self {
            from,
            to,
            thickness: Self::DEFAULT_THICKNESS,
            color,
        }
    }
    pub fn with_thickness(self, thickness: float) -> Self {
        Self { thickness, ..self }
    }
    pub fn with_color(self, color: Color) -> Self {
        Self { color, ..self }
    }
}

impl Drawable for Line {
    fn draw_in<R>(&mut self, renderer: &mut R)
    where
        R: ImmediateRendering,
    {
        let direction = self.to - self.from;
        let length = (direction.x * direction.x + direction.y * direction.y).sqrt();
        if length == 0. {
            return;
        }
        // Half of the thickness, on the left of the direction.
        let normal = vec2(-direction.y, direction.x) * (self.thickness / 2. / length);
        let vertex = |pos: Vec2| Vertex::new().with_position(vec3(pos.x, pos.y, 0.)).with_color(self.color);
        // Counterclockwise: along the right side, then back along the left side.
        let vertices = [vertex(self.from - normal), vertex(self.to - normal), vertex(self.to + normal), vertex(self.from + normal)];
        renderer.with_texture(None, |r| r.geometry(&vertices, &[0, 1, 2, 0, 2, 3]));
    }
}

/*
pub trait SetBackgroundColor
{
    fn set_background_color(&mut self, color: Color) -> &mut Self;
}
*/
