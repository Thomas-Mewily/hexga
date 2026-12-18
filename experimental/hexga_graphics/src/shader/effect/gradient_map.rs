use super::*;

const GRADIENT_MAP_WGSL: &str = "
// param(0): dark. param(1): middle (its alpha mixes it with the average of the other two). param(2): light. param(3).x: strength.
fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    let t = clamp(fx_luminance(fx_to_perceptual(color.rgb)), 0.0, 1.0);
    let dark = fx_to_perceptual(param(0).rgb);
    let light = fx_to_perceptual(param(2).rgb);
    let middle = mix((dark + light) * 0.5, fx_to_perceptual(param(1).rgb), param(1).a);
    let low = mix(dark, middle, t * 2.0);
    let high = mix(middle, light, t * 2.0 - 1.0);
    let mapped = fx_to_linear(select(high, low, t < 0.5));
    return vec4<f32>(mix(color.rgb, mapped, clamp(param(3).x, 0.0, 1.0)), color.a);
}";

/// Colors the first texture by its brightness: the dark parts are `dark`, the middle ones `middle`, the light ones `light`.
/// A duotone with a transparent `middle` (the default one), or a tritone.
///
/// Its default value (a `strength` of 0) changes nothing: with a `strength` of 1, it is in gray levels.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct GradientMap<T: Float = GpuFloat> {
    /// The color of black.
    pub dark: Rgba<T>,
    /// The color of the middle gray. Its alpha mixes it with the middle of `dark` and `light`: `0` for a duotone.
    pub middle: Rgba<T>,
    /// The color of white.
    pub light: Rgba<T>,
    /// `0`: unchanged, `1`: the colors of the gradient.
    pub strength: T,
}
impl<T: Float> Default for GradientMap<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { dark: Rgba::BLACK, middle: Rgba::new(T::ZERO, T::ZERO, T::ZERO, T::ZERO), light: Rgba::WHITE, strength: T::ZERO }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for GradientMap<T> {
    fn wgsl() -> ShaderStr {
        GRADIENT_MAP_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [effect_color(self.dark), effect_color(self.middle), effect_color(self.light), effect_param(self.strength, T::ZERO, T::ZERO, T::ZERO), GVec4::ZERO, GVec4::ZERO]
    }
}
