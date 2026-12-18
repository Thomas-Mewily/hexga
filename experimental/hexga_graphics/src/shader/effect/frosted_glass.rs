use super::*;

const FROSTED_GLASS_WGSL: &str = "
// param(0): blur in pixels of the texture, distortion in pixels of the texture, size of the frost in pixels of the target.
// param(1): tint (its alpha is how much it covers).
fn fragment(in: Fragment) -> vec4<f32> {
    let texel = fx_texel();
    // Each grain of the frost reads a bit aside.
    let grain = floor(in.clip_position.xy / max(param(0).z, 1.0));
    let jitter = (fx_hash2(grain) - 0.5) * 2.0 * param(0).y * texel;
    let turn = fx_hash(in.clip_position.xy) * 6.2831853;
    let rotation = mat2x2<f32>(cos(turn), sin(turn), -sin(turn), cos(turn));
    var sum = vec4<f32>(0.0);
    for (var i = 0; i < 24; i++) {
        sum += sample_0(in.uv0 + jitter + rotation * fx_vogel(i, 24) * param(0).x * texel);
    }
    let color = sum / 24.0 * in.color;
    return vec4<f32>(mix(color.rgb, param(1).rgb, param(1).a), color.a);
}";

/// Seen through a frosted glass: blurred, a bit distorted by grains, and tinted. Draw a part of a scene (see `with_uv` of a
/// quad) with it to make a translucent panel.
///
/// Its default value (no blur, no distortion and a transparent tint) changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct FrostedGlass<T: Float = GpuFloat> {
    /// The radius of the blur, in pixels of the texture.
    pub blur: T,
    /// How far each grain reads aside, in pixels of the texture.
    pub distortion: T,
    /// The size of a grain, in pixels of the target (the window or a [`RenderTarget`]), at least 1.
    pub size: T,
    /// The color of the glass. Its alpha is how much it covers.
    pub tint: Rgba<T>,
}
impl<T: Float> Default for FrostedGlass<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { blur: T::ZERO, distortion: T::ZERO, size: T::TWO, tint: Rgba::new(T::ONE, T::ONE, T::ONE, T::ZERO) }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for FrostedGlass<T> {
    fn wgsl() -> ShaderStr {
        FROSTED_GLASS_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [effect_param(self.blur, self.distortion, self.size, T::ZERO), effect_color(self.tint), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]
    }
}
