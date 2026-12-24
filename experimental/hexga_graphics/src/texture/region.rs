//! [`ITexture`]: a texture, or a part of one. [`TextureRegion`]: a part of a texture (a frame of a sprite sheet, a tile...).
use super::*;

/// What is drawn as a texture: a whole [`Texture`], or a part of one ([`TextureRegion`]).
pub trait ITexture {
    /// The texture with the pixels, and the sampler that reads it.
    fn texture_sampled(&self) -> TextureSampled;
    /// The part of the texture drawn, from `0` to `1` on each axis, `(0, 0)` being its top left corner (like a [`UV`]):
    /// `UVRect::SIZED_ONE` is the whole texture.
    fn texture_uv(&self) -> UVRect;
    /// The size in pixels of the part drawn.
    fn texture_size(&self) -> Vec2i;
}

impl ITexture for Texture {
    #[inline]
    fn texture_sampled(&self) -> TextureSampled {
        TextureSampled::from(self)
    }
    #[inline]
    fn texture_uv(&self) -> UVRect {
        UVRect::SIZED_ONE
    }
    fn texture_size(&self) -> Vec2i {
        self.size()
    }
}

impl ITexture for TextureSampled {
    fn texture_sampled(&self) -> TextureSampled {
        self.clone_handle()
    }
    #[inline]
    fn texture_uv(&self) -> UVRect {
        UVRect::SIZED_ONE
    }
    fn texture_size(&self) -> Vec2i {
        self.value.size()
    }
}

impl<T> ITexture for &T
where
    T: ITexture + ?Sized,
{
    fn texture_sampled(&self) -> TextureSampled {
        (**self).texture_sampled()
    }
    fn texture_uv(&self) -> UVRect {
        (**self).texture_uv()
    }
    fn texture_size(&self) -> Vec2i {
        (**self).texture_size()
    }
}

/// A rectangle in the pixels of a texture, with y going up like the position of a pixel in an image: `(0, 0)` is the
/// bottom left pixel. A [`Rect2`], a [`Rect2i`], a [`MinMax`]... of any number.
pub trait ITextureRect {
    fn to_pixel_rect(&self) -> Rect2;
}

impl<N> ITextureRect for Rectangle2<N>
where
    N: Number + CastInto<float>,
{
    fn to_pixel_rect(&self) -> Rect2 {
        Rect2::new(vec2(self.pos.x.cast_into(), self.pos.y.cast_into()), vec2(self.size.x.cast_into(), self.size.y.cast_into()))
    }
}

impl<N> ITextureRect for MinMax<N, 2>
where
    N: Number + CastInto<float>,
{
    fn to_pixel_rect(&self) -> Rect2 {
        let min = vec2(self.min.x.cast_into(), self.min.y.cast_into());
        let max: Vec2 = vec2(self.max.x.cast_into(), self.max.y.cast_into());
        Rect2::new(min, max - min)
    }
}

/// A part of a texture, in pixels: a frame of a sprite sheet, a tile...
///
/// Cheap to clone when its texture is (a [`Texture`] is a handle). A region of a region is a part of the part.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TextureRegion<T = Texture, R = Rect2> {
    pub texture: T,
    /// In the pixels of the texture (see [`ITexture::texture_size`]), with y going up like the position of a pixel in
    /// an image: `(0, 0)` is the bottom left pixel.
    pub rect: R,
}

impl<T, R> TextureRegion<T, R>
where
    T: ITexture,
    R: ITextureRect,
{
    pub fn new(texture: T, rect: R) -> Self {
        Self { texture, rect }
    }
}

impl<T> TextureRegion<T>
where
    T: ITexture,
{
    /// The whole texture.
    pub fn whole(texture: T) -> Self {
        let size = texture.texture_size();
        let rect = Rect2::new(Vec2::ZERO, vec2(size.x as float, size.y as float));
        Self { texture, rect }
    }
}

impl<T, R> ITexture for TextureRegion<T, R>
where
    T: ITexture,
    R: ITextureRect,
{
    fn texture_sampled(&self) -> TextureSampled {
        self.texture.texture_sampled()
    }
    fn texture_uv(&self) -> UVRect {
        let size = self.texture.texture_size();
        let parent = self.texture.texture_uv();
        let (width, height) = (Ord::max(size.x, 1) as Gfloat, Ord::max(size.y, 1) as Gfloat);
        let rect = self.rect.to_pixel_rect();
        // The uv goes down from the top, the pixels go up from the bottom.
        let top = size.y as Gfloat - (rect.pos.y + rect.size.y) as Gfloat;
        let (x, y) = (rect.pos.x as Gfloat / width, top / height);
        let (w, h) = (rect.size.x as Gfloat / width, rect.size.y as Gfloat / height);
        UVRect::new(
            gvec2(parent.pos.x + parent.size.x * x, parent.pos.y + parent.size.y * y),
            gvec2(parent.size.x * w, parent.size.y * h),
        )
    }
    fn texture_size(&self) -> Vec2i {
        let size = self.rect.to_pixel_rect().size;
        vec2i(size.x.round() as int, size.y.round() as int)
    }
}

impl<T: CloneHandle, R: Clone> CloneHandle for TextureRegion<T, R> {}

impl From<Texture> for TextureRegion {
    fn from(texture: Texture) -> Self {
        Self::whole(texture)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rect_gives_the_same_pixels() {
        let expected = Rect2::new(vec2(1., 2.), vec2(3., 4.));
        assert_eq!(Rect2i::new(vec2i(1, 2), vec2i(3, 4)).to_pixel_rect(), expected);
        assert_eq!(MinMax::<int, 2>::new(vec2i(1, 2), vec2i(4, 6)).to_pixel_rect(), expected);
        assert_eq!(expected.to_pixel_rect(), expected);
    }
}
