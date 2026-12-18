use super::*;

const TOON_WGSL: &str = "
// param(0): bands, edge threshold, edge width in pixels of the texture. param(1): edge color.
fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    // The brightness has a few values, the hue stays.
    let perceptual = fx_to_perceptual(color.rgb);
    let value = max(perceptual.r, max(perceptual.g, perceptual.b));
    let banded = ceil(value * max(param(0).x, 1.0)) / max(param(0).x, 1.0);
    let toon = select(perceptual, perceptual * (banded / max(value, 0.0001)), param(0).x >= 1.0);

    let threshold = param(0).y;
    let edge = fx_edge(in.uv0, fx_texel() * max(param(0).z, 0.0));
    let line = select(0.0, smoothstep(threshold, threshold * 1.5 + 0.01, edge), threshold > 0.0) * param(1).a;
    return vec4<f32>(mix(fx_to_linear(toon), param(1).rgb, line), color.a);
}";

/// Like a cartoon (a cel shading): flat areas of light, and dark lines on the edges of the first texture.
///
/// Its default value (no band and no line) changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Toon<T: Float = GpuFloat> {
    /// The number of brightness levels, the hue stays. `0`: unchanged.
    pub bands: T,
    /// From `0` to `1`: how strong an edge needs to be to have a line. Lower: more lines. `0`: no line.
    pub edge: T,
    /// The width of the lines, in pixels of the texture.
    pub edge_width: T,
    /// The color of the lines. Its alpha is how much it covers.
    pub edge_color: Rgba<T>,
}
impl<T: Float> Default for Toon<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { bands: T::ZERO, edge: T::ZERO, edge_width: T::ONE, edge_color: Rgba::BLACK }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Toon<T> {
    fn wgsl() -> ShaderStr {
        TOON_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [effect_param(self.bands, self.edge, self.edge_width, T::ZERO), effect_color(self.edge_color), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]
    }
}
