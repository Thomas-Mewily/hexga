//! The textures of a shape, with the part of each one stretched on it: [`DrawTexture`], [`DrawTextures`].
use super::*;
use crate::traits::ITexture;
use crate::texture::Texture;

/// A texture of a shape, and the part of it stretched on the shape.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawTexture {
    pub texture: Option<TextureSampled>,
    /// The part of the texture stretched on a shape, from its top left corner. `0` to `1` is the whole texture.
    /// Outside of it, it depends on the sampler (ex: a repeating [`SamplerAddress`]).
    pub uv: UVRect,
}

impl DrawTexture {
    /// No texture.
    pub const NONE: Self = Self { texture: None, uv: UVRect::SIZED_ONE };

    pub fn new(texture: impl Into<Option<TextureSampled>>) -> Self {
        Self { texture: texture.into(), uv: UVRect::SIZED_ONE }
    }
    /// The texture and the part of it of any [`ITexture`]: a [`Texture`], a [`TextureRegion`] (a frame of a sprite sheet...).
    pub fn from_texture(texture: &impl ITexture) -> Self {
        Self { texture: Some(texture.texture_sampled()), uv: texture.texture_uv() }
    }
    pub fn with_uv(self, uv: UVRect) -> Self {
        Self { uv, ..self }
    }
    /// The sampler of the texture (ex: [`Sampler::NEAREST`] to see the pixels of pixel art).
    pub fn with_sampler(mut self, sampler: Sampler) -> Self {
        if let Some(texture) = &mut self.texture {
            texture.sampler = sampler;
        }
        self
    }
    /// The uv in the texture of a point of a shape, `(0, 0)` being the top left corner of the shape and `(1, 1)` its bottom right one.
    #[inline(always)]
    pub fn uv_of(&self, local: UV) -> UV {
        UV::new(self.uv.pos.x + self.uv.size.x * local.x, self.uv.pos.y + self.uv.size.y * local.y)
    }
}
impl Default for DrawTexture {
    /// No texture, and the whole of it.
    fn default() -> Self {
        Self::NONE
    }
}
impl From<Texture> for DrawTexture {
    fn from(texture: Texture) -> Self {
        Self::new(TextureSampled::from(texture))
    }
}
impl From<TextureSampled> for DrawTexture {
    fn from(texture: TextureSampled) -> Self {
        Self::new(texture)
    }
}
impl<T: ITexture> From<&T> for DrawTexture {
    fn from(texture: &T) -> Self {
        Self::from_texture(texture)
    }
}

/// The textures of a shape. The default shader only uses the first one: use the other ones with a [`Shader`].
pub type DrawTextures = [DrawTexture; MAX_TEXTURES];

/// Only the first texture: the whole of it, or its part for a [`TextureRegion`].
pub fn draw_textures(texture: &impl ITexture) -> DrawTextures {
    let mut textures = DrawTextures::default();
    textures[0] = DrawTexture::from_texture(texture);
    textures
}