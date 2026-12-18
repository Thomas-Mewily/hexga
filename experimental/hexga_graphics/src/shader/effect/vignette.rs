use super::*;

const VIGNETTE_WGSL: &str = "
// param(0): center (x, y) in uv, radius (x, y) in uv. param(1): color.
// param(2): strength, softness, exponent, wave amplitude.
// param(3): wave count, wave offset, amplitude lobes, amplitude variation.
fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    let delta = (in.uv0 - param(0).xy) / max(abs(param(0).zw), vec2<f32>(0.00001));
    let angle = atan2(delta.y, delta.x);
    let exponent = max(param(2).z, 0.00001);
    let amplitude = param(2).w * (1.0 + clamp(param(3).w, -1.0, 1.0) * pow_sin(angle * param(3).z + param(3).y, exponent));
    let boundary = max(1.0 + amplitude * pow_sin(angle * param(3).x + param(3).y, exponent), 0.00001);
    // 1 on the angle-dependent boundary; with zero wave amplitude, it is an ellipse.
    let distance = length(delta) / boundary;
    let inner = 1.0 - clamp(param(2).y, 0.0, 1.0);
    let progress = clamp((distance - inner) / max(1.0 - inner, 0.00001), 0.0, 1.0);
    let fade = 0.5 + 0.5 * pow_sin((progress - 0.5) * 3.14159265, exponent);
    let amount = clamp(fade * param(2).x * param(1).a, 0.0, 1.0);
    return vec4<f32>(mix(color.rgb, param(1).rgb, amount), color.a);
}";

/// The edges of the first texture fade to a color (black by default). By default the boundary has a powered sine wave
/// with several angle-dependent lobes; set `wave_amplitude` to zero for a plain ellipse.
///
/// Its default value (a `strength` of 0) changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Vignette<T: Float = GpuFloat> {
    /// In the uv of the texture: `(0.5, 0.5)` is its center.
    pub center: Vector2<T>,
    /// Where it is all `color`: the radius on each axis, in the uv of the texture. `(0.7, 0.7)` reaches the corners, an ellipse
    /// when the texture isn't square: for a circle, multiply `y` by the width over the height of the texture (ex:
    /// `vec2(0.5, 0.5 * 16. / 9.)`).
    pub radius: Vector2<T>,
    /// From `0` (a sharp edge, at `radius`) to `1` (from the center to `radius`).
    pub softness: T,
    /// Shapes the edge fade and radial waves: `1` is a sine wave, higher values narrow its peaks.
    pub exponent: T,
    /// Radial change of the boundary, as a fraction of `radius`. `0` gives an ellipse.
    pub wave_amplitude: T,
    /// Number of powered sine waves around the boundary. Use an integer for a seamless loop.
    pub wave_count: T,
    /// Phase offset of the boundary wave, in radians.
    pub wave_offset: T,
    /// Number of lobes in the angle-dependent wave amplitude. Use an integer for a seamless loop.
    pub amplitude_lobes: T,
    /// How much the amplitude varies between lobes, from `-1` to `1`.
    pub amplitude_variation: T,
    /// The color of the edges. Its alpha is how much it covers them.
    pub color: Rgba<T>,
    /// `0`: unchanged, `1`: the edges are `color`.
    pub strength: T,
}
impl<T: Float> Default for Vignette<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { center: Vector2::splat(T::HALF), radius: Vector2::splat(effect_value(0.75)), softness: effect_value(0.6), exponent: T::ONE, wave_amplitude: effect_value(0.15), wave_count: effect_value(8.0), wave_offset: T::ZERO, amplitude_lobes: effect_value(3.0), amplitude_variation: effect_value(0.6), color: Rgba::BLACK, strength: T::ZERO }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Vignette<T> {
    fn wgsl() -> ShaderStr {
        VIGNETTE_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [
            effect_param(self.center.x, self.center.y, self.radius.x, self.radius.y),
            effect_color(self.color),
            effect_param(self.strength, self.softness, self.exponent, self.wave_amplitude),
            effect_param(self.wave_count, self.wave_offset, self.amplitude_lobes, self.amplitude_variation),
            GVec4::ZERO,
            GVec4::ZERO,
        ]
    }
}
