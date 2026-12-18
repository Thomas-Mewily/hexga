use super::*;

/// Big pixels: each square of `size` pixels of the target (the window or a [`RenderTarget`]) has one color, the average of the
/// first texture inside it, whatever the size of what is drawn.
///
/// Works on the texture: to pixelate a whole scene, draw it on a [`RenderTarget`], then its texture with the effect.
/// Its default value (pixels of 1) changes nothing. Its shader is the one of [`ShaderEffect`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Pixelate<T: Float = GpuFloat> {
    /// In pixels of the target, at least 1.
    pub size: Vector2<T>,
}
impl<T: Float> Pixelate<T> {
    /// Square pixels.
    pub fn new(size: T) -> Self {
        Self { size: Vector2::splat(size) }
    }
}
impl<T: Float> Default for Pixelate<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self::new(T::ONE)
    }
}
