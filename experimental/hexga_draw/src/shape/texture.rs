//! The textures of a shape, with the part of each one stretched on it: [`DrawTexture`], [`Textured`].
use super::*;

/// A texture of a shape, and the part of it stretched on the shape. `T` is the [`TexturedMeshExtend::Texture`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawTexture<T> {
    pub texture: Option<T>,
    /// The part of the texture stretched on a shape, from its top left corner. `0` to `1` is the whole texture.
    /// Outside of it, it depends on how the texture is read (ex: repeated).
    pub uv: UVRect,
}
impl<T> DrawTexture<T> {
    /// No texture.
    pub const NONE: Self = Self { texture: None, uv: UVRect::SIZED_ONE };

    /// The texture and the part of it: a whole texture, a region of one (a frame of a sprite sheet...).
    pub fn new(texture: impl IntoDrawTexture<Texture = T>) -> Self {
        texture.into_draw_texture()
    }
    /// The part `uv` of the texture.
    pub const fn from_uv(texture: T, uv: UVRect) -> Self {
        Self { texture: Some(texture), uv }
    }
    /// The whole texture.
    pub const fn whole(texture: T) -> Self {
        Self::from_uv(texture, UVRect::SIZED_ONE)
    }
    /// The whole texture, without its uv.
    #[inline]
    pub fn texture(&self) -> Option<&T> {
        self.texture.as_ref()
    }
    pub fn with_uv(self, uv: UVRect) -> Self {
        Self { uv, ..self }
    }
    /// The uv in the texture of a point of a shape, `(0, 0)` being the top left corner of the shape and `(1, 1)` its bottom right one.
    #[inline(always)]
    pub fn uv_of(&self, local: UV) -> UV {
        UV::new(self.uv.pos.x + self.uv.size.x * local.x, self.uv.pos.y + self.uv.size.y * local.y)
    }
}
impl<T> Default for DrawTexture<T> {
    /// No texture, and the whole of it.
    fn default() -> Self {
        Self::NONE
    }
}

/// The textures of a shape. The first one is stretched on it, the other ones are for the shaders.
pub type DrawTextures<T> = [DrawTexture<T>; MAX_TEXTURES];

/// What can be stretched on a shape (see [`DrawShape::with_texture`]): implemented by the textures of a rendering api.
pub trait IntoDrawTexture {
    /// The [`TexturedMeshExtend::Texture`] it becomes.
    type Texture;
    fn into_draw_texture(self) -> DrawTexture<Self::Texture>;
}
impl<T> IntoDrawTexture for DrawTexture<T> {
    type Texture = T;
    #[inline]
    fn into_draw_texture(self) -> Self {
        self
    }
}

/// A shape that can be drawn with textures stretched on it ([`DrawQuad`], [`DrawEllipse`], [`DrawCircle`], [`DrawLine`]): see [`Textured`].
pub trait DrawShape {
    /// Draws the shape with `textures` stretched on it, each one in its [`DrawTexture::uv`].
    fn draw_textured_in<D: Drawer>(&self, textures: &DrawTextures<D::Texture>, drawer: &mut D);

    /// With a texture stretched on it: a texture, a part of one (a frame of a sprite sheet...), a [`DrawTexture`] (to choose the
    /// part of it)...
    #[inline]
    fn with_texture<T: IntoDrawTexture>(self, texture: T) -> Textured<Self, T::Texture>
    where
        Self: Sized,
    {
        // Built directly: called for each sprite.
        let mut first = Some(texture.into_draw_texture());
        Textured { shape: self, textures: std::array::from_fn(|i| if i == 0 { first.take().unwrap_or_default() } else { DrawTexture::NONE }) }
    }
    /// With several textures, for a shader: the default one only uses the first.
    fn with_textures<T>(self, textures: DrawTextures<T>) -> Textured<Self, T>
    where
        Self: Sized,
    {
        Textured { shape: self, textures }
    }
}

/// A shape with textures stretched on it, ex: `rect.with_texture(&texture)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Textured<S, T> {
    pub shape: S,
    /// The default shader only uses the first one.
    pub textures: DrawTextures<T>,
}
impl<S, T> Textured<S, T> {
    /// No texture yet.
    #[inline]
    pub const fn new(shape: S) -> Self {
        Self { shape, textures: [DrawTexture::NONE; MAX_TEXTURES] }
    }
    /// Sets the first texture.
    #[inline]
    pub fn with_texture(self, texture: impl IntoDrawTexture<Texture = T>) -> Self {
        self.with_texture_at(0, texture)
    }
    /// Sets one texture. Panics if `index` isn't less than [`MAX_TEXTURES`].
    #[inline]
    pub fn with_texture_at(mut self, index: usize, texture: impl IntoDrawTexture<Texture = T>) -> Self {
        self.textures[index] = texture.into_draw_texture();
        self
    }
}
impl<S: DrawShape, D: Drawer> Drawable<D> for Textured<S, D::Texture> {
    type Output = ();
    #[inline]
    fn draw_in(&self, drawer: &mut D) {
        self.shape.draw_textured_in(&self.textures, drawer);
    }
}
