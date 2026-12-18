use super::*;

const EDGE_DETECT_WGSL: &str = "
// param(0): color (its alpha mixes it with the vivid color of the texture). param(1): background (its alpha is how much it
// covers the texture). param(2): threshold, width in pixels of the texture, strength.
fn fragment(in: Fragment) -> vec4<f32> {
    let original = sample_0(in.uv0) * in.color;
    let edge = fx_edge(in.uv0, fx_texel() * max(param(2).y, 0.0));
    let threshold = param(2).x;
    let line = smoothstep(threshold, threshold + max(threshold, 0.02), edge);
    let vivid = original.rgb / max(max(original.r, max(original.g, original.b)), 0.0001);
    let line_color = mix(vivid, param(0).rgb, param(0).a);
    let background = mix(original.rgb, param(1).rgb, param(1).a);
    let result = vec4<f32>(mix(background, line_color, line), max(original.a, line));
    return mix(original, result, clamp(param(2).z, 0.0, 1.0));
}";

/// Lines on the edges of the first texture (where its colors change), on a background: neon lines on black by default.
///
/// For an outline around a sprite with transparent parts: [`Glow`]. With flat colors: [`Toon`].
/// Its default value (a `strength` of 0) changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct EdgeDetect<T: Float = GpuFloat> {
    /// The color of the lines. Its alpha mixes it with the color of the texture, made vivid: `0` for colored lines.
    pub color: Rgba<T>,
    /// The color between the lines. Its alpha is how much it covers the texture: `0` keeps it.
    pub background: Rgba<T>,
    /// From `0` to `1`: how strong an edge needs to be to have a line. Lower: more lines.
    pub threshold: T,
    /// The width of the lines, in pixels of the texture.
    pub width: T,
    /// `0`: unchanged, `1`: the lines.
    pub strength: T,
}
impl<T: Float> Default for EdgeDetect<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { color: Rgba::CYAN, background: Rgba::BLACK, threshold: effect_value(0.1), width: T::ONE, strength: T::ZERO }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for EdgeDetect<T> {
    fn wgsl() -> ShaderStr {
        EDGE_DETECT_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [effect_color(self.color), effect_color(self.background), effect_param(self.threshold, self.width, self.strength, T::ZERO), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]
    }
}
