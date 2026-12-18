use super::*;

/// Changes the colors (not a multiplication, like the color of the vertices): the hue, the saturation, more white, more black,
/// inverted. Done in this order, after the texture is multiplied by the color of the vertices.
///
/// Its default value changes nothing. Its shader is the one of [`ShaderEffect`]. For the brightness, the contrast, the gamma or
/// sepia: [`ColorGrade`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ColorShift<T: Float = GpuFloat> {
    /// Turns the hue on the color wheel: 120° makes red green, green blue, and blue red. `0`: unchanged.
    pub hue: AngleOf<T>,
    /// `0`: gray, `1`: unchanged, more: more vivid.
    pub saturation: T,
    /// Mixed with white: `0` unchanged, `1` white.
    pub white: T,
    /// Mixed with black: `0` unchanged, `1` black.
    pub black: T,
    /// Mixed with the inverted color (`1 - color`), before the rest: `0` unchanged, `1` inverted, `0.5` gray.
    pub invert: T,
}
impl<T: Float> Default for ColorShift<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { hue: AngleOf::ZERO, saturation: T::ONE, white: T::ZERO, black: T::ZERO, invert: T::ZERO }
    }
}
