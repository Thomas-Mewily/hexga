use super::*;

const POSTERIZE_WGSL: &str = "
// param(0).x: levels.
fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    let steps = max(param(0).x - 1.0, 1.0);
    let rgb = round(fx_to_perceptual(color.rgb) * steps) / steps;
    return vec4<f32>(select(color.rgb, fx_to_linear(rgb), param(0).x >= 2.0), color.a);
}";

/// Fewer colors: each channel of the first texture has only `levels` values, evenly spread for the eye, like an old poster.
///
/// Its default value (0 levels) changes nothing. To mix the levels with a pattern instead of flat areas: [`Dither`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Posterize<T: Float = GpuFloat> {
    /// The values of each channel, from black to full. Below `2`: unchanged.
    pub levels: T,
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Posterize<T> {
    fn wgsl() -> ShaderStr {
        POSTERIZE_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [effect_param(self.levels, T::ZERO, T::ZERO, T::ZERO), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]
    }
    fn is_neutral(&self) -> bool {
        self.levels < T::TWO
    }
}
