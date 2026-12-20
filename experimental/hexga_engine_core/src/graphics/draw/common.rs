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
        rect.with_texture(Texture::from(self.gpu_texture())).draw_in(renderer);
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
        rect.with_texture(TextureSampled::new(Texture::from(self.value.gpu_texture()), self.sampler)).draw_in(renderer);
    }
}

/// Draws the gpu texture on a rectangle with one unit for each pixel, its bottom left pixel at the origin, read with its sampler.
impl Drawable for Sampled<GpuTexture> {
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        let rect = Rect2::new(Vec2::ZERO, self.size().to_float());
        rect.with_texture(TextureSampled::new(Texture::from(self.value.clone_handle()), self.sampler)).draw_in(renderer);
    }
}

/// Draws the texture on a rectangle with one unit for each pixel, its bottom left pixel at the origin, read with its sampler.
impl Drawable for TextureSampled {
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        let rect = Rect2::new(Vec2::ZERO, self.size().to_float());
        rect.with_texture(self.clone_handle()).draw_in(renderer);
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
/// it elsewhere, draw a [`DrawQuad`] with it: `rect.with_texture(&region)`.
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
        rect.with_texture(self).draw_in(renderer);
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
        rect.with_texture(self).draw_in(renderer);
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
        rect.with_texture(self).draw_in(renderer);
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
            None => rect.with(Color::MAGENTA).draw_in(renderer),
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

/// A filled rectangle, in the current color: a [`Rect2`].
///
/// With a texture stretched on it, in another color: `rect.with_texture(&texture).with(Color::RED)`, see [`Textured`]
/// and [`DrawWith`].
pub type DrawQuad = Rect2;

/// One call to the renderer: the quad joins the last draw call while its textures (and the other parameters) don't change.
impl<F> DrawShape for Rectangle2<F>
where
    F: Float,
    float: CastFrom<F>,
{
    fn draw_textured_in<R>(&self, textures: &DrawTextures, renderer: &mut R)
    where
        R: Drawer,
    {
        /// The two triangles of the corners, counterclockwise.
        const INDICES: [VertexIndex; 6] = [0, 1, 2, 0, 2, 3];
        let (pos, size) = (to_vec2(self.pos), to_vec2(self.size));
        let (x0, y0) = (pos.x as Gfloat, pos.y as Gfloat);
        let (x1, y1) = (x0 + size.x as Gfloat, y0 + size.y as Gfloat);
        let color = renderer.mixed_color();
        // The uv (0, 0) is the top left corner.
        let vertex = |x: Gfloat, y: Gfloat, u: Gfloat, v: Gfloat| Vertex {
            pos: GVec3::new(x, y, 0.),
            color,
            uv: std::array::from_fn(|i| textures[i].uv_of(UV::new(u, v))),
        };
        let vertices = [vertex(x0, y0, 0., 1.), vertex(x1, y0, 1., 1.), vertex(x1, y1, 1., 0.), vertex(x0, y1, 0., 0.)];
        renderer.geometry_indexed_with_textures(texture_refs(textures), &vertices, &INDICES);
    }
}

fn to_vec2<F>(v: Vector2<F>) -> Vec2
where
    F: Copy,
    float: CastFrom<F>,
{
    vec2(float::cast_from(v.x), float::cast_from(v.y))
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

/// A filled ellipse, made of `segments` triangles, in the current color. A texture is stretched on its bounding box, see [`Textured`].
///
/// `R` is the radius (see [`EllipseRadius`]): a vector for an ellipse, the same for both axes for a [`DrawCircle`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawEllipse<F: Float = float, R = Vector2<F>> {
    /// The center and the radius.
    pub ellipse: Tickness<Vector2<F>, R>,
    /// The number of triangles. At least 3.
    pub segments: usize, // Todo: a policy depending on the radius / the size on the screen ?
}

/// A filled circle, made of `segments` triangles: a [`DrawEllipse`] with the same radius on both axes.
///
/// In normalized device coordinates, a circle is stretched like the viewport: use a [`DrawEllipse`] to correct it.
pub type DrawCircle<F = float> = DrawEllipse<F, F>;

impl<F: Float, R> DrawEllipse<F, R> {
    pub const DEFAULT_SEGMENTS: usize = 32;

    pub fn new(center: Vector2<F>, radius: R) -> Self {
        Self::from_ellipse(Tickness::new(center, radius))
    }
    /// From an [`Ellipse`] or a [`Circle`].
    pub fn from_ellipse(ellipse: Tickness<Vector2<F>, R>) -> Self {
        Self { ellipse, segments: Self::DEFAULT_SEGMENTS }
    }
    pub fn with_segments(self, segments: usize) -> Self {
        Self { segments, ..self }
    }
}
/// A circle as an ellipse.
impl<F: Float> From<DrawCircle<F>> for DrawEllipse<F> {
    fn from(circle: DrawCircle<F>) -> Self {
        DrawEllipse::new(circle.ellipse.value, circle.ellipse.radius.radius_xy()).with_segments(circle.segments)
    }
}

impl<F, R> Drawable for DrawEllipse<F, R>
where
    F: Float,
    R: EllipseRadius<F>,
    float: CastFrom<F>,
{
    fn draw_in<D>(&self, renderer: &mut D)
    where
        D: Drawer,
    {
        self.draw_textured_in(&NO_TEXTURES, renderer);
    }
}
impl<F, R> DrawShape for DrawEllipse<F, R>
where
    F: Float,
    R: EllipseRadius<F>,
    float: CastFrom<F>,
{
    fn draw_textured_in<D>(&self, textures: &DrawTextures, renderer: &mut D)
    where
        D: Drawer,
    {
        let segments = Ord::max(self.segments, 3);
        let color = renderer.mixed_color();
        let (center, radius) = (to_vec2(self.ellipse.value), to_vec2(self.ellipse.radius.radius_xy()));
        let vertex = |pos: Vec2| {
            // From the top left corner of the bounding box.
            let local = |offset: float, radius: float| if radius == 0. { 0.5 } else { offset / radius / 2. + 0.5 };
            let local = UV::new(local(pos.x - center.x, radius.x) as Gfloat, (1. - local(pos.y - center.y, radius.y)) as Gfloat);
            let mut vertex = Vertex::new().with_position(vec3(pos.x, pos.y, 0.)).with_color(color);
            vertex.uv = std::array::from_fn(|i| textures[i].uv_of(local));
            vertex
        };

        // A triangle fan around the center, counterclockwise.
        let mut vertices = Vec::with_capacity(segments + 1);
        vertices.push(vertex(center));
        for i in 0..segments {
            let angle = (std::f64::consts::TAU as float) * (i as float / segments as float);
            vertices.push(vertex(center + vec2(angle.cos() * radius.x, angle.sin() * radius.y)));
        }

        let mut indices = Vec::with_capacity(segments * 3);
        for i in 0..segments {
            indices.extend([0, (i + 1) as VertexIndex, ((i + 1) % segments + 1) as VertexIndex]);
        }
        renderer.geometry_indexed_with_textures(texture_refs(textures), &vertices, &indices);
    }
}

/// A [`DrawEllipse`] with the default number of segments.
impl<F> DrawShape for Ellipse<F, 2>
where
    F: Float,
    float: CastFrom<F>,
{
    fn draw_textured_in<D>(&self, textures: &DrawTextures, renderer: &mut D)
    where
        D: Drawer,
    {
        DrawEllipse::from_ellipse(*self).draw_textured_in(textures, renderer)
    }
}
/// A [`DrawCircle`] with the default number of segments.
impl<F> DrawShape for Circle<F, 2>
where
    F: Float,
    float: CastFrom<F>,
{
    fn draw_textured_in<D>(&self, textures: &DrawTextures, renderer: &mut D)
    where
        D: Drawer,
    {
        DrawCircle::from_ellipse(*self).draw_textured_in(textures, renderer)
    }
}

/// A segment between two points, with a thickness, in the current color.
///
/// For a texture or a shader, its vertices have two uv:
/// - `uv0`: from `0` to `1` along the line (from `from` to `to`), and across it (`0` on its left side), in the part
///   of the first texture (see [`Textured`]).
/// - `uv1`: the distance along the line from `from`, and from its middle (positive on its left side), in units of the world:
///   a pattern that keeps its size whatever the length of the line (see the `shader_line` example).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawLine<F: Float = float> {
    pub segment: Segment<F, 2>,
    pub thickness: F,
}

impl<F: Float> DrawLine<F> {
    pub fn default_thickness() -> F {
        F::cast_from(0.01)
    }

    pub fn new(from: Vector2<F>, to: Vector2<F>) -> Self {
        Self::from_segment(Segment::new(from, to))
    }

    pub fn from_segment(segment: Segment<F, 2>) -> Self {
        Self { segment, thickness: Self::default_thickness() }
    }
    pub fn with_thickness(self, thickness: F) -> Self {
        Self { thickness, ..self }
    }
}

impl<F> Drawable for DrawLine<F>
where
    F: Float,
    float: CastFrom<F>,
{
    fn draw_in<D>(&self, renderer: &mut D)
    where
        D: Drawer,
    {
        self.draw_textured_in(&NO_TEXTURES, renderer);
    }
}
impl<F> DrawShape for DrawLine<F>
where
    F: Float,
    float: CastFrom<F>,
{
    fn draw_textured_in<D>(&self, textures: &DrawTextures, renderer: &mut D)
    where
        D: Drawer,
    {
        let (from, to) = (to_vec2(self.segment.from), to_vec2(self.segment.to));
        let direction = to - from;
        let length = (direction.x * direction.x + direction.y * direction.y).sqrt();
        if length == 0. {
            return;
        }
        // Half of the thickness, on the left of the direction.
        let half = float::cast_from(self.thickness) / 2.;
        let normal = vec2(-direction.y, direction.x) * (half / length);
        // `along` from 0 to 1, `side` 1 on the left and -1 on the right.
        let (color, texture) = (renderer.mixed_color(), &textures[0]);
        let vertex = |pos: Vec2, along: float, side: float| {
            let mut vertex = Vertex::new().with_position(vec3(pos.x, pos.y, 0.)).with_color(color);
            vertex.uv[0] = texture.uv_of(UV::new(along as Gfloat, (0.5 - side / 2.) as Gfloat));
            vertex.uv[1] = UV::new((along * length) as Gfloat, (side * half) as Gfloat);
            vertex
        };
        // Counterclockwise: along the right side, then back along the left side.
        let vertices = [vertex(from - normal, 0., -1.), vertex(to - normal, 1., -1.), vertex(to + normal, 1., 1.), vertex(from + normal, 0., 1.)];
        renderer.geometry_indexed_with_textures(texture_refs(textures), &vertices, &[0, 1, 2, 0, 2, 3]);
    }
}

/// No texture: the shape is drawn in its color only.
const NO_TEXTURES: DrawTextures = [DrawTexture::NONE; MAX_TEXTURES];

fn texture_refs(textures: &DrawTextures) -> SampledTexturesRef<'_> {
    textures.each_ref().map(|texture| texture.texture.as_ref())
}

/// A shape that can be drawn with textures stretched on it ([`DrawQuad`], [`DrawEllipse`], [`DrawCircle`], [`DrawLine`]): see [`Textured`].
pub trait DrawShape: Drawable {
    /// Draws the shape with `textures` stretched on it, each one in its [`DrawTexture::uv`].
    fn draw_textured_in<R>(&self, textures: &DrawTextures, renderer: &mut R)
    where
        R: Drawer;

    /// With a texture stretched on it: a [`Texture`], a [`TextureSampled`], a [`TextureRegion`] (a frame of a sprite sheet...),
    /// a [`DrawTexture`] (to choose the part of it)...
    fn with_texture(self, texture: impl Into<DrawTexture>) -> Textured<Self>
    where
        Self: Sized,
    {
        Textured::new(self).with_texture(texture)
    }
    /// With several textures, for a [`Shader`]: the default one only uses the first.
    fn with_textures(self, textures: DrawTextures) -> Textured<Self>
    where
        Self: Sized,
    {
        Textured { shape: self, textures }
    }
}

/// A shape with textures stretched on it, ex: `rect.with_texture(&texture)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Textured<S> {
    pub shape: S,
    /// The default shader only uses the first one.
    pub textures: DrawTextures,
}
impl<S> Textured<S> {
    /// No texture yet.
    pub const fn new(shape: S) -> Self {
        Self { shape, textures: NO_TEXTURES }
    }
    /// Sets the first texture.
    pub fn with_texture(self, texture: impl Into<DrawTexture>) -> Self {
        self.with_texture_at(0, texture)
    }
    /// Sets one texture. Panics if `index` isn't less than [`MAX_TEXTURES`].
    pub fn with_texture_at(mut self, index: usize, texture: impl Into<DrawTexture>) -> Self {
        self.textures[index] = texture.into();
        self
    }
}
impl<S: DrawShape> Drawable for Textured<S> {
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        self.shape.draw_textured_in(&self.textures, renderer);
    }
}

/// Draws a [`DrawQuad`] with any [`Drawer`]: `Draw.quad(rect)`.
pub trait DrawQuadExt: Drawer + Sized {
    #[inline(always)]
    fn quad<F>(&mut self, rect: Rectangle2<F>)
    where
        F: Float,
        float: CastFrom<F>,
    {
        rect.draw_textured_in(&NO_TEXTURES, self);
    }
}
impl<R: Drawer> DrawQuadExt for R {}

/// Draws a [`DrawEllipse`] with any [`Drawer`]: `Draw.ellipse(center, radius)`.
pub trait DrawEllipseExt: Drawer + Sized {
    #[inline(always)]
    fn ellipse<F>(&mut self, center: Vector2<F>, radius: Vector2<F>)
    where
        F: Float,
        float: CastFrom<F>,
    {
        DrawEllipse::new(center, radius).draw_in(self);
    }
}
impl<R: Drawer> DrawEllipseExt for R {}

/// Draws a [`DrawCircle`] with any [`Drawer`]: `Draw.circle(center, radius)`.
pub trait DrawCircleExt: Drawer + Sized {
    #[inline(always)]
    fn circle<F>(&mut self, center: Vector2<F>, radius: F)
    where
        F: Float,
        float: CastFrom<F>,
    {
        DrawCircle::new(center, radius).draw_in(self);
    }
}
impl<R: Drawer> DrawCircleExt for R {}

/// Draws a [`DrawLine`] with any [`Drawer`]: `Draw.line(from, to)`.
pub trait DrawLineExt: Drawer + Sized {
    #[inline(always)]
    fn line<F>(&mut self, from: Vector2<F>, to: Vector2<F>)
    where
        F: Float,
        float: CastFrom<F>,
    {
        DrawLine::new(from, to).draw_in(self);
    }
}
impl<R: Drawer> DrawLineExt for R {}
