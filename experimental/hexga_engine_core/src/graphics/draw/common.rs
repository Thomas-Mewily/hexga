//! Common drawable types and implementations.
//!
//! Shapes use normalized device coordinates, with `(-1, -1)` at the bottom left
//! and `(1, 1)` at the top right of the viewport.

use super::*;

/// Draws every value, in order.
impl<T> Drawable for [T]
where
    T: Drawable,
{
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        for value in self.iter() {
            value.draw_in(renderer);
        }
    }
}

/// Draws every value, in order.
impl<T, const N: usize> Drawable for [T; N]
where
    T: Drawable,
{
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        self.as_slice().draw_in(renderer);
    }
}
/// Draws every value, in order.
impl<T> Drawable for Vec<T>
where
    T: Drawable,
{
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        self.as_slice().draw_in(renderer);
    }
}
/// Draws every value, in order.
impl<T> Drawable for std::collections::VecDeque<T>
where
    T: Drawable,
{
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        let (front, back) = self.as_slices();
        front.draw_in(renderer);
        back.draw_in(renderer);
    }
}
/// Draws every value, in order.
impl<T> Drawable for std::collections::LinkedList<T>
where
    T: Drawable,
{
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        for value in self.iter() {
            value.draw_in(renderer);
        }
    }
}
/// Draws every value, in their order (from the smallest).
///
/// There is no impl for the hash sets and maps: their order changes from a run to another, and so would what is drawn on top.
impl<T> Drawable for std::collections::BTreeSet<T>
where
    T: Drawable,
{
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        for value in self.iter() {
            value.draw_in(renderer);
        }
    }
}

/// Implements [`Drawable`] for a pointer to a drawable value (`&[T]`, `&mut [T]`, `Box<dyn ...>`...): draws the value.
macro_rules! impl_drawable_deref {
    ($($(#[$meta:meta])* [$($generics:tt)*] $ty:ty;)*) => {
        $(
            $(#[$meta])*
            impl<$($generics)*> Drawable for $ty
            {
                #[inline(always)]
                fn draw_in<R>(&self, renderer: &mut R)
                where
                    R: Drawer,
                {
                    T::draw_in(self, renderer);
                }
            }
        )*
    };
}
impl_drawable_deref!(
    [T: Drawable + ?Sized] &T;
    [T: Drawable + ?Sized] &mut T;
    [T: Drawable + ?Sized] Box<T>;
    [T: Drawable + ?Sized] std::rc::Rc<T>;
    [T: Drawable + ?Sized] std::sync::Arc<T>;
    [T: Drawable + ToOwned + ?Sized] std::borrow::Cow<'_, T>;
);

macro_rules! impl_drawable_tuple {
    ($($name:ident)*) => {
        /// Draws every value, in order.
        impl<$($name: Drawable),*> Drawable for ($($name,)*) {
            #[allow(non_snake_case)]
            fn draw_in<Renderer>(&self, renderer: &mut Renderer)
            where
                Renderer: Drawer,
            {
                let ($($name,)*) = self;
                $($name.draw_in(renderer);)*
            }
        }
    };
}
impl_drawable_tuple!(A);
impl_drawable_tuple!(A B);
impl_drawable_tuple!(A B C);
impl_drawable_tuple!(A B C D);
impl_drawable_tuple!(A B C D E);
impl_drawable_tuple!(A B C D E F);
impl_drawable_tuple!(A B C D E F G);
impl_drawable_tuple!(A B C D E F G H);

impl<T> Drawable for Option<T>
where
    T: Drawable,
{
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        if let Some(value) = self {
            value.draw_in(renderer);
        }
    }
}

/// Draws the `Ok` value, and nothing for an `Err`.
impl<T, E> Drawable for Result<T, E>
where
    T: Drawable,
    E: std::error::Error
{
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        if let Ok(value) = self {
            value.draw_in(renderer);
        }
    }
}

/// Draws a stored GPU mesh with the current draw parameters.
impl Drawable for GMesh {
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        renderer.draw_mesh(self.clone_handle());
    }
}

/// Draws the image on its own rectangle (one unit for each pixel, its bottom left pixel at the origin), after uploading to
/// its texture what changed since the last draw: only that part, see [`GpuImage`].
///
/// Read with the default sampler: see [`Sampled`] to choose it (ex: [`Sampler::NEAREST`] to see the pixels).
/// To place it elsewhere, draw its [`GetGpuTexture::gpu_texture`] (as a [`Texture`]) with a [`DrawQuad`].
impl<C> Drawable for GpuImage<C>
where
    C: IColor<ToRgba<u8> = RgbaU8>,
    u8: CastRangeFrom<C::Component>,
{
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        let rect = Rect2::new(self.pos().to_float(), self.size().to_float());
        DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(self.gpu_texture())).draw_in(renderer);
    }
}

/// Draws the image on its own rectangle, read with its sampler.
impl<C> Drawable for Sampled<GpuImage<C>>
where
    C: IColor<ToRgba<u8> = RgbaU8>,
    u8: CastRangeFrom<C::Component>,
{
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        let rect = Rect2::new(self.pos().to_float(), self.size().to_float());
        DrawQuad::new(rect, Color::WHITE).with_texture(TextureSampled::new(Texture::from(self.value.gpu_texture()), self.sampler)).draw_in(renderer);
    }
}

/// Draws the gpu texture on a rectangle with one unit for each pixel, its bottom left pixel at the origin, read with its sampler.
impl Drawable for Sampled<GpuTexture> {
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        let rect = Rect2::new(Vec2::ZERO, self.size().to_float());
        DrawQuad::new(rect, Color::WHITE).with_texture(TextureSampled::new(Texture::from(self.value.clone_handle()), self.sampler)).draw_in(renderer);
    }
}

/// Draws the texture on a rectangle with one unit for each pixel, its bottom left pixel at the origin, read with its sampler.
impl Drawable for TextureSampled {
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        let rect = Rect2::new(Vec2::ZERO, self.size().to_float());
        DrawQuad::new(rect, Color::WHITE).with_texture(self.clone_handle()).draw_in(renderer);
    }
}

/// Draws the texture on a rectangle with one unit for each pixel, its bottom left pixel at the origin, read with the default
/// sampler: see [`Sampled`] to choose it. To place it elsewhere, draw it with a [`DrawQuad`].
impl Drawable for Texture {
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        TextureSampled::from(self).draw_in(renderer);
    }
}

/// Draws the part of the texture on a rectangle with one unit for each pixel, its bottom left pixel at the origin. To place
/// it elsewhere, draw it with [`DrawQuad::with_texture_region`].
impl<T, Q> Drawable for TextureRegion<T, Q>
where
    T: ITexture,
    Q: ITextureRect,
{
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        let rect = Rect2::new(Vec2::ZERO, self.rect.to_pixel_rect().size);
        DrawQuad::new(rect, Color::WHITE).with_texture_region(self).draw_in(renderer);
    }
}

/// Drawn stretched on a rectangle: a texture, a part of one, or an animation of them (ex: `SpriteAnimation`).
pub trait DrawableInRect {
    fn draw_in_rect_in<R>(&self, rect: Rect2, renderer: &mut R)
    where
        R: Drawer;
}

impl DrawableInRect for Texture {
    fn draw_in_rect_in<R>(&self, rect: Rect2, renderer: &mut R)
    where
        R: Drawer,
    {
        DrawQuad::new(rect, Color::WHITE).with_texture_region(self).draw_in(renderer);
    }
}
impl<T, Q> DrawableInRect for TextureRegion<T, Q>
where
    T: ITexture,
    Q: ITextureRect,
{
    fn draw_in_rect_in<R>(&self, rect: Rect2, renderer: &mut R)
    where
        R: Drawer,
    {
        DrawQuad::new(rect, Color::WHITE).with_texture_region(self).draw_in(renderer);
    }
}
/// The current frame. A magenta rectangle when there is none (an empty animation, an unknown name in a pack).
impl<M, P> DrawableInRect for Animation<M, P>
where
    P: IAnimationPlayer<M>,
    P::Value: DrawableInRect,
{
    fn draw_in_rect_in<R>(&self, rect: Rect2, renderer: &mut R)
    where
        R: Drawer,
    {
        match self.value() {
            Some(frame) => frame.draw_in_rect_in(rect, renderer),
            None => DrawQuad::new(rect, Color::MAGENTA).draw_in(renderer),
        }
    }
}

/// Draws the value of the file.
impl<T> Drawable for File<T>
where
    T: Load + Save + Drawable,
{
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        self.value().draw_in(renderer);
    }
}

/// Draws the current value of the asset: it is read-locked while drawing, so a hot reload waits for the end of the draw.
impl<T> Drawable for Asset<T>
where
    T: Load + Save + Async + Drawable,
{
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        self.value().draw_in(renderer);
    }
}

/// Draws the current value (see [`IAnimation::value`]).
impl<M, P> Drawable for Animation<M, P>
where
    P: IAnimationPlayer<M>,
    P::Value: Drawable,
{
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        if let Some(frame) = self.value() {
            frame.draw_in(renderer);
        }
    }
}

/// A texture of a [`DrawQuad`], and the part of it drawn on the rectangle.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawQuadTexture {
    pub texture: Option<TextureSampled>,
    /// The part of the texture drawn on the rectangle, from its top left corner. `0` to `1` is the whole texture.
    /// Outside of it, it depends on the sampler (ex: a repeating [`SamplerAddress`]).
    pub uv: UVRect,
}


impl DrawQuadTexture {
    pub fn new(texture: impl Into<Option<TextureSampled>>) -> Self {
        Self { texture: texture.into(), uv: UVRect::SIZED_ONE }
    }
    pub fn with_uv(self, uv: Rect2) -> Self {
        Self { uv, ..self }
    }
}
impl Default for DrawQuadTexture {
    /// No texture, and the whole of it.
    fn default() -> Self {
        Self::new(None)
    }
}

/// A filled rectangle, with optional textures stretched on it.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawQuad {
    pub rect: Rect2,
    /// Multiplied by the texture.
    pub color: Color,
    /// The default shader only uses the first one.
    pub textures: [DrawQuadTexture; MAX_TEXTURES],
}

impl DrawQuad {
    pub fn new(rect: Rect2, color: Color) -> Self {
        Self { rect, color, textures: Default::default() }
    }
    /// Sets the first texture.
    pub fn with_texture(self, texture: impl Into<Option<TextureSampled>>) -> Self {
        self.with_texture_at(0, texture)
    }
    /// Sets one texture, see [`SetOptionalTexture::set_texture_at`].
    pub fn with_texture_at(mut self, index: usize, texture: impl Into<Option<TextureSampled>>) -> Self {
        self.textures[index].texture = texture.into();
        self
    }
    /// The part of the textures drawn on the rectangle, the same for each one.
    pub fn with_uv(mut self, uv: Rect2) -> Self {
        for texture in &mut self.textures {
            texture.uv = uv;
        }
        self
    }
    /// The part of one texture drawn on the rectangle, see [`DrawQuadTexture::uv`].
    pub fn with_uv_at(mut self, index: usize, uv: Rect2) -> Self {
        self.textures[index].uv = uv;
        self
    }
    pub fn with_color(self, color: Color) -> Self {
        Self { color, ..self }
    }
    /// Sets the first texture and the part of it drawn: a [`Texture`], a [`TextureRegion`] (a frame of a sprite sheet,
    /// the value of a [`TextureAnimation`]...), any [`ITexture`].
    pub fn with_texture_region(mut self, texture: &impl ITexture) -> Self {
        self.textures[0] = DrawQuadTexture { texture: Some(texture.texture_sampled()), uv: texture.texture_uv() };
        self
    }
    /// The sampler of the first texture (ex: [`Sampler::NEAREST`] to see the pixels of pixel art).
    pub fn with_sampler(mut self, sampler: Sampler) -> Self {
        if let Some(texture) = &mut self.textures[0].texture {
            texture.sampler = sampler;
        }
        self
    }
}

impl DrawQuad {
    /// The two triangles of [`Self::vertices`], counterclockwise.
    const INDICES: [VertexIndex; 6] = [0, 1, 2, 0, 2, 3];

    /// The corners, counterclockwise from the bottom left, with the uv of each texture.
    ///
    /// Not generic, with plain arithmetic: compiled once, in this crate, and fast even without optimizations.
    fn vertices(&self) -> [Vertex; 4] {
        let (x0, y0) = (self.rect.pos.x as Gfloat, self.rect.pos.y as Gfloat);
        let (x1, y1) = (x0 + self.rect.size.x as Gfloat, y0 + self.rect.size.y as Gfloat);
        let [t0, t1, t2, t3] = &self.textures;
        // The uv (0, 0) is the top left pixel of the texture.
        let uv = |texture: &DrawQuadTexture, u: Gfloat, v: Gfloat| UV::new(texture.uv.pos.x + texture.uv.size.x * u, texture.uv.pos.y + texture.uv.size.y * v);
        let vertex = |x: Gfloat, y: Gfloat, u: Gfloat, v: Gfloat| Vertex {
            pos: GVec3::new(x, y, 0.),
            color: self.color,
            uv: [uv(t0, u, v), uv(t1, u, v), uv(t2, u, v), uv(t3, u, v)],
        };
        [vertex(x0, y0, 0., 1.), vertex(x1, y0, 1., 1.), vertex(x1, y1, 1., 0.), vertex(x0, y1, 0., 0.)]
    }
}

/// One call to the renderer: the quad joins the last draw call while its textures (and the other parameters) don't change.
impl Drawable for DrawQuad {
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        let [t0, t1, t2, t3] = &self.textures;
        let textures = [t0.texture.as_ref(), t1.texture.as_ref(), t2.texture.as_ref(), t3.texture.as_ref()];
        renderer.geometry_indexed_with_textures(textures, &self.vertices(), &Self::INDICES);
    }
}

/// A filled ellipse, made of `segments` triangles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawEllipse {
    pub ellipse: Ellipse<float, 2>,
    pub color: Color,
    /// The number of triangles. At least 3.
    pub segments: usize,
}

impl DrawEllipse {
    pub const DEFAULT_SEGMENTS: usize = 32;

    pub fn new(center: Vec2, radius: Vec2, color: Color) -> Self {
        Self::from_ellipse(Ellipse::new(center, radius), color)
    }

    pub fn from_ellipse(ellipse: Ellipse<float, 2>, color: Color) -> Self {
        Self {
            ellipse,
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

impl Drawable for DrawEllipse {
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        let segments = Ord::max(self.segments, 3);
        let vertex = |pos: Vec2| Vertex::new().with_position(vec3(pos.x, pos.y, 0.)).with_color(self.color);

        // A triangle fan around the center, counterclockwise.
        let mut vertices = Vec::with_capacity(segments + 1);
        vertices.push(vertex(self.ellipse.value));
        for i in 0..segments {
            let angle = (std::f64::consts::TAU as float) * (i as float / segments as float);
            vertices.push(vertex(
                self.ellipse.value + vec2(angle.cos() * self.ellipse.radius.x, angle.sin() * self.ellipse.radius.y),
            ));
        }

        let mut indices = Vec::with_capacity(segments * 3);
        for i in 0..segments {
            indices.extend([0, (i + 1) as VertexIndex, ((i + 1) % segments + 1) as VertexIndex]);
        }
        renderer.geometry_indexed_with_textures([None; MAX_TEXTURES], &vertices, &indices);
    }
}

/// A filled circle, made of `segments` triangles.
///
/// In normalized device coordinates, a circle is stretched like the viewport: use an [`DrawEllipse`] to correct it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawCircle {
    pub circle: Circle<float, 2>,
    pub color: Color,
    /// The number of triangles. At least 3.
    pub segments: usize, // Todo make this parameter generic, can use a policy depending on the radius / screen viewport size I guess
}

impl DrawCircle {
    pub fn new(center: Vec2, radius: float, color: Color) -> Self {
        Self::from_circle(Circle::new(center, radius), color)
    }

    pub fn from_circle(circle: Circle<float, 2>, color: Color) -> Self {
        Self {
            circle,
            color,
            segments: DrawEllipse::DEFAULT_SEGMENTS,
        }
    }
    pub fn with_segments(self, segments: usize) -> Self {
        Self { segments, ..self }
    }
    pub fn with_color(self, color: Color) -> Self {
        Self { color, ..self }
    }
}

impl From<DrawCircle> for DrawEllipse {
    fn from(circle: DrawCircle) -> Self {
        DrawEllipse::from_ellipse(Ellipse::new(circle.circle.value, Vector::splat(circle.circle.radius)), circle.color).with_segments(circle.segments)
    }
}

impl Drawable for DrawCircle {
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        DrawEllipse::from(*self).draw_in(renderer)
    }
}

/// A segment between two points, with a thickness.
///
/// For a texture or a shader, its vertices have two uv:
/// - `uv0`: from `0` to `1` along the line (from `from` to `to`), and across it (`0` on its left side).
/// - `uv1`: the distance along the line from `from`, and from its middle (positive on its left side), in units of the world:
///   a pattern that keeps its size whatever the length of the line (see the `shader_line` example).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawLine {
    pub segment: Segment<float, 2>,
    pub thickness: float,
    pub color: Color,
}

impl DrawLine {
    pub const DEFAULT_THICKNESS: float = 0.01;

    pub fn new(from: Vec2, to: Vec2, color: Color) -> Self {
        Self::from_segment(Segment::new(from, to), color)
    }

    pub fn from_segment(segment: Segment<float, 2>, color: Color) -> Self {
        Self {
            segment,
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

impl Drawable for DrawLine {
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        let direction = self.segment.direction();
        let length = (direction.x * direction.x + direction.y * direction.y).sqrt();
        if length == 0. {
            return;
        }
        // Half of the thickness, on the left of the direction.
        let half = self.thickness / 2.;
        let normal = vec2(-direction.y, direction.x) * (half / length);
        // `along` from 0 to 1, `side` 1 on the left and -1 on the right.
        let vertex = |pos: Vec2, along: float, side: float| {
            let mut vertex = Vertex::new().with_position(vec3(pos.x, pos.y, 0.)).with_color(self.color);
            vertex.uv[0] = UV::new(along as Gfloat, (0.5 - side / 2.) as Gfloat);
            vertex.uv[1] = UV::new((along * length) as Gfloat, (side * half) as Gfloat);
            vertex
        };
        // Counterclockwise: along the right side, then back along the left side.
        let vertices = [
            vertex(self.segment.from - normal, 0., -1.),
            vertex(self.segment.to - normal, 1., -1.),
            vertex(self.segment.to + normal, 1., 1.),
            vertex(self.segment.from + normal, 0., 1.),
        ];
        renderer.geometry_indexed_with_textures([None; MAX_TEXTURES], &vertices, &[0, 1, 2, 0, 2, 3]);
    }
}

/// Draws a [`DrawQuad`] with any [`Drawer`]: `Draw.quad(DrawQuad::new(...))`.
pub trait DrawQuadExt: Drawer + Sized {
    #[inline(always)]
    fn quad(&mut self, quad: DrawQuad) {
        let mut quad = quad;
        quad.draw_in(self);
    }
}
impl<R: Drawer> DrawQuadExt for R {}

/// Draws a [`DrawEllipse`] with any [`Drawer`]: `Draw.ellipse(DrawEllipse::new(...))`.
pub trait DrawEllipseExt: Drawer + Sized {
    fn ellipse(&mut self, ellipse: DrawEllipse) {
        let mut ellipse = ellipse;
        ellipse.draw_in(self);
    }
}
impl<R: Drawer> DrawEllipseExt for R {}

/// Draws a [`DrawCircle`] with any [`Drawer`]: `Draw.circle(DrawCircle::new(...))`.
pub trait DrawCircleExt: Drawer + Sized {
    fn circle(&mut self, circle: DrawCircle) {
        let mut circle = circle;
        circle.draw_in(self);
    }
}
impl<R: Drawer> DrawCircleExt for R {}

/// Draws a [`DrawLine`] with any [`Drawer`]: `Draw.line(DrawLine::new(...))`.
pub trait DrawLineExt: Drawer + Sized {
    fn line(&mut self, line: DrawLine) {
        let mut line = line;
        line.draw_in(self);
    }
}
impl<R: Drawer> DrawLineExt for R {}
