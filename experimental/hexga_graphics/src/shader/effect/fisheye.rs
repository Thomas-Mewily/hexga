use super::*;

/// Seen through a lens: the part of the first texture inside a circle (an ellipse in uv) is magnified at its center, or shrunk.
///
/// Works on the uv of the texture: to bend a whole scene, draw it on a [`RenderTarget`], then its texture with the effect.
/// Its default value changes nothing. Its shader is the one of [`ShaderEffect`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Fisheye<T: Float = GpuFloat> {
    /// In the uv of the texture: `(0.5, 0.5)` is its center.
    pub center: Vector2<T>,
    /// In the uv of the texture: what is outside doesn't move.
    pub radius: Vector2<T>,
    /// `0`: unchanged. More: the center is magnified. Less (down to `-1`, excluded): it shrinks.
    pub strength: T,
}
impl<T: Float> Fisheye<T> {
    /// At the center of the texture, as big as it.
    pub fn new(strength: T) -> Self {
        Self { strength, ..___() }
    }
}
impl<T: Float> Default for Fisheye<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { center: Vector2::splat(T::HALF), radius: Vector2::splat(T::HALF), strength: T::ZERO }
    }
}
