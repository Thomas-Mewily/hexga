//! The textures and the meshes of this renderer, drawn.
use super::*;

/// Draws a stored GPU mesh with the current draw parameters.
impl<D: Drawer<Mesh = GMesh>> Drawable<D> for GMesh {
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        drawer.draw_mesh(self.clone_handle());
    }
}

/// So that a [`TextureSampled`] is drawn like the other [`Sampled`] textures.
impl AsTexture<Texture> for Texture {
    fn as_texture(&self) -> Texture {
        self.clone_handle()
    }
    fn texture_rect(&self) -> Rect2 {
        Rect2::new(Vec2::ZERO, self.size().to_float())
    }
}

/// Draws the texture on a rectangle with one unit for each pixel, its bottom left pixel at the origin, read with the default
/// sampler: see [`Sampled`] to choose it. To place it elsewhere, draw it with `Draw.quad().rect(rect).texture(&texture)`.
impl<D: Drawer<Texture = TextureSampled>> Drawable<D> for Texture {
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        TextureSampled::from(self).draw_in(drawer);
    }
}

/// Draws the part of the texture on a rectangle with one unit for each pixel, its bottom left pixel at the origin. To place
/// it elsewhere, use `Draw.quad().rect(rect).texture(&region)`.
impl<D: Drawer<Texture = TextureSampled>, T: ITexture, Q: ITextureRect> Drawable<D> for TextureRegion<T, Q> {
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        self.draw_in_rect_in(Rect2::new(Vec2::ZERO, self.rect.to_pixel_rect().size), drawer);
    }
}

impl<D: Drawer<Texture = TextureSampled>> DrawableInRect<D> for Texture {
    fn draw_in_rect_in(&self, rect: Rect2, drawer: &mut D) {
        drawer.quad().rect(rect).texture(self);
    }
    /// Only the pixels of the part: nothing is cut.
    fn draw_part_in_rect_in(&self, part: Rect2, rect: Rect2, drawer: &mut D) {
        drawer.quad().rect(rect).texture(draw_texture_part(self, part));
    }
}
impl<D: Drawer<Texture = TextureSampled>, T: ITexture, Q: ITextureRect> DrawableInRect<D> for TextureRegion<T, Q> {
    fn draw_in_rect_in(&self, rect: Rect2, drawer: &mut D) {
        drawer.quad().rect(rect).texture(self);
    }
    /// Only the pixels of the part: nothing is cut.
    fn draw_part_in_rect_in(&self, part: Rect2, rect: Rect2, drawer: &mut D) {
        drawer.quad().rect(rect).texture(draw_texture_part(self, part));
    }
}

/// The part `part` of a texture (from `(0, 0)`, the min corner of the rectangle it is drawn on, to `(1, 1)`), as the uv of its
/// region: the top left corner of the image is the uv `(0, 0)`, at the max `y` of the rectangle.
fn draw_texture_part(texture: &impl ITexture, part: Rect2) -> DrawTexture<TextureSampled> {
    let uv = texture.texture_uv();
    let local = UVRect::new(UV::new(part.pos.x as Gfloat, (1. - part.pos.y - part.size.y) as Gfloat), UV::new(part.size.x as Gfloat, part.size.y as Gfloat));
    DrawTexture::from_uv(texture.texture_sampled(), UVRect::new(uv.pos + local.pos * uv.size, local.size * uv.size))
}

/// The texture and the part of it of any [`ITexture`], to stretch it on a shape: for your own types, the textures and the
/// regions are already [`IntoDrawTexture`].
#[inline]
pub fn draw_texture(texture: &impl ITexture) -> DrawTexture<TextureSampled> {
    DrawTexture::from_uv(texture.texture_sampled(), texture.texture_uv())
}
impl IntoDrawTexture for Texture {
    type Texture = TextureSampled;
    #[inline]
    fn into_draw_texture(self) -> DrawTexture<TextureSampled> {
        DrawTexture::whole(TextureSampled::from(self))
    }
}
impl IntoDrawTexture for &Texture {
    type Texture = TextureSampled;
    #[inline]
    fn into_draw_texture(self) -> DrawTexture<TextureSampled> {
        draw_texture(self)
    }
}
impl<T: ITexture, Q: ITextureRect> IntoDrawTexture for TextureRegion<T, Q> {
    type Texture = TextureSampled;
    #[inline]
    fn into_draw_texture(self) -> DrawTexture<TextureSampled> {
        draw_texture(&self)
    }
}
impl<T: ITexture, Q: ITextureRect> IntoDrawTexture for &TextureRegion<T, Q> {
    type Texture = TextureSampled;
    #[inline]
    fn into_draw_texture(self) -> DrawTexture<TextureSampled> {
        draw_texture(self)
    }
}
