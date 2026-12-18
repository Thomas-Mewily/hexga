use super::*;

const VIGNETTE_WGSL: &str = "
// param(0): center (x, y) in uv, radius, softness. param(1): color. param(2).x: strength.
fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    let radius = param(0).z;
    let inner = radius * (1.0 - clamp(param(0).w, 0.0, 1.0));
    let distance = length(in.uv0 - param(0).xy);
    let amount = clamp(smoothstep(inner, max(radius, inner + 0.00001), distance) * param(2).x * param(1).a, 0.0, 1.0);
    return vec4<f32>(mix(color.rgb, param(1).rgb, amount), color.a);
}";

/// The edges of the first texture fade to a color (black by default), like the corners of a photo taken with an old lens.
///
/// Its default value (a `strength` of 0) changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Vignette<T: Float = GpuFloat> {
    /// In the uv of the texture: `(0.5, 0.5)` is its center.
    pub center: Vector2<T>,
    /// Where it is all `color`, in the uv of the texture (an ellipse when the texture isn't square). `0.7`: the corners.
    pub radius: T,
    /// From `0` (a sharp edge, at `radius`) to `1` (from the center to `radius`).
    pub softness: T,
    /// The color of the edges. Its alpha is how much it covers them.
    pub color: Rgba<T>,
    /// `0`: unchanged, `1`: the edges are `color`.
    pub strength: T,
}
impl<T: Float> Default for Vignette<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { center: Vector2::splat(T::HALF), radius: effect_value(0.75), softness: effect_value(0.6), color: Rgba::BLACK, strength: T::ZERO }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Vignette<T> {
    fn wgsl() -> ShaderStr {
        VIGNETTE_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [
            effect_param(self.center.x, self.center.y, self.radius, self.softness),
            effect_color(self.color),
            effect_param(self.strength, T::ZERO, T::ZERO, T::ZERO),
            GVec4::ZERO,
        ]
    }
}
