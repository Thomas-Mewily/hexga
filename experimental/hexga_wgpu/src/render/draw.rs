//! The images, the textures and the sampler of this crate, drawn by any [`Drawer`] whose textures are made from a [`GpuTexture`].
use super::*;
use hexga_draw::{DrawStack, DrawTexture, Drawable, Drawer, DrawShape, IntoDrawTexture, StackState};

/// Something drawn as a texture `T`, on its own rectangle: see [`Sampled`], which chooses how it is read.
pub trait AsTexture<T> {
    /// The texture, updated first if it needs to be (see [`GpuImage`]).
    fn as_texture(&self) -> T;
    /// One unit for each pixel.
    fn texture_rect(&self) -> Rect2;
}
impl<T: From<GpuTexture>> AsTexture<T> for GpuTexture {
    fn as_texture(&self) -> T {
        T::from(self.clone_handle())
    }
    fn texture_rect(&self) -> Rect2 {
        Rect2::new(Vec2::ZERO, self.size().to_float())
    }
}
impl<C, T: From<GpuTexture>> AsTexture<T> for GpuImage<C>
where
    Self: GetGpuTexture,
{
    fn as_texture(&self) -> T {
        T::from(self.gpu_texture())
    }
    fn texture_rect(&self) -> Rect2 {
        Rect2::new(self.pos().to_float(), self.size().to_float())
    }
}

/// Draws the texture (or the image) on a rectangle with one unit for each pixel, read with its sampler. The bottom left pixel
/// is at the origin, or at the position of the image.
impl<D, T, V> Drawable<D> for Sampled<V>
where
    D: Drawer<Texture = Sampled<T>>,
    V: AsTexture<T>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        self.value.texture_rect().with_texture(Sampled::new(self.value.as_texture(), self.sampler)).draw_in(drawer);
    }
}

/// Draws the image on its own rectangle (one unit for each pixel, its bottom left pixel at the origin), after uploading to
/// its texture what changed since the last draw: only that part, see [`GpuImage`].
///
/// Read with the default sampler: see [`Sampled`] to choose it (ex: [`Sampler::NEAREST`] to see the pixels).
/// To place it elsewhere, draw its [`GetGpuTexture::gpu_texture`] with a [`DrawQuad`](hexga_draw::DrawQuad).
impl<D, T, C> Drawable<D> for GpuImage<C>
where
    D: Drawer<Texture = Sampled<T>>,
    Self: AsTexture<T>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        self.texture_rect().with_texture(Sampled::from(self.as_texture())).draw_in(drawer);
    }
}

impl<T> IntoDrawTexture for Sampled<T> {
    type Texture = Self;
    #[inline]
    fn into_draw_texture(self) -> DrawTexture<Self> {
        DrawTexture::whole(self)
    }
}
impl<T: CloneHandle> IntoDrawTexture for &Sampled<T> {
    type Texture = Sampled<T>;
    #[inline]
    fn into_draw_texture(self) -> DrawTexture<Sampled<T>> {
        DrawTexture::whole(self.clone_handle())
    }
}

/// The sampler of every texture. `None` uses the one of each texture: `DrawSet(None::<Sampler>)`.
impl StackState for Sampler {
    type Value = Option<Self>;
    #[inline]
    fn stack_value(&self) -> Option<Self> {
        Some(*self)
    }
}
/// Drawing a sampler makes it the one of the next textures: it replaces the last one of the stack.
///
/// To use the sampler of each texture again: `DrawSet(None::<Sampler>)`.
impl<D: DrawStack<Option<Sampler>>> Drawable<D> for Sampler {
    type Output = ();
    #[inline]
    fn draw_in(&self, drawer: &mut D) {
        drawer.update_current(|_| Some(*self));
    }
}
