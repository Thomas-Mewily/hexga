use super::*;

const COLOR_GRADE_WGSL: &str = "
// param(0): brightness, contrast, gamma, sepia. param(1).x: temperature.
fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    let p = param(0);
    var rgb = fx_to_perceptual(color.rgb);
    let sepia = vec3<f32>(dot(rgb, vec3<f32>(0.393, 0.769, 0.189)), dot(rgb, vec3<f32>(0.349, 0.686, 0.168)), dot(rgb, vec3<f32>(0.272, 0.534, 0.131)));
    rgb = mix(rgb, sepia, p.w);
    rgb *= vec3<f32>(1.0 + 0.15 * param(1).x, 1.0, 1.0 - 0.15 * param(1).x);
    rgb = (rgb - 0.5) * p.y + 0.5 + p.x;
    rgb = pow(max(rgb, vec3<f32>(0.0)), vec3<f32>(1.0 / max(p.z, 0.0001)));
    return vec4<f32>(fx_to_linear(rgb), color.a);
}";

/// The brightness, the contrast, the gamma, sepia and the temperature of the first texture. Done in the opposite order, on the
/// colors as they are seen (not the linear ones), after the texture is multiplied by the color of the vertices.
///
/// Its default value changes nothing. For the hue, the saturation or to invert: [`ColorShift`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ColorGrade<T: Float = GpuFloat> {
    /// Added: `0` unchanged, `1` white, `-1` black.
    pub brightness: T,
    /// Around the middle gray: `1` unchanged, `0` gray, more: stronger.
    pub contrast: T,
    /// `1` unchanged, more: the dark colors are brighter, less: darker.
    pub gamma: T,
    /// Mixed with a sepia tone, like an old photo: `0` unchanged, `1` sepia.
    pub sepia: T,
    /// `0` unchanged, `1` warmer (orange), `-1` colder (blue).
    pub temperature: T,
}
impl<T: Float> Default for ColorGrade<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { brightness: T::ZERO, contrast: T::ONE, gamma: T::ONE, sepia: T::ZERO, temperature: T::ZERO }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for ColorGrade<T> {
    fn wgsl() -> ShaderStr {
        COLOR_GRADE_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [
            effect_param(self.brightness, self.contrast, self.gamma, self.sepia),
            effect_param(self.temperature, T::ZERO, T::ZERO, T::ZERO),
            GVec4::ZERO,
            GVec4::ZERO,
            GVec4::ZERO,
            GVec4::ZERO,
        ]
    }
}
