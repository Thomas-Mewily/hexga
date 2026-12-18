use super::*;

const LIGHT_RAYS_WGSL: &str = "
// param(0): center (x, y) in uv, length, decay. param(1): threshold, strength. param(2): color.
fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    // From the pixel toward the light, with a random start: a fine noise instead of steps.
    let delta = (param(0).xy - in.uv0) * param(0).z / 48.0;
    var uv = in.uv0 + delta * fx_hash(in.clip_position.xy);
    let threshold = clamp(param(1).x, 0.0, 0.999);
    var weight = 1.0;
    var sum = vec3<f32>(0.0);
    var total = 0.0;
    for (var i = 0; i < 48; i++) {
        let light = sample_0(uv).rgb;
        let bright = max(fx_luminance(fx_to_perceptual(light)) - threshold, 0.0) / (1.0 - threshold);
        sum += light * bright * weight;
        total += weight;
        weight *= param(0).w;
        uv += delta;
    }
    return vec4<f32>(color.rgb + sum / total * 4.0 * param(2).rgb * param(1).y, color.a);
}";

/// Rays of light from a point of the first texture (the sun...), stopped by what is darker: through clouds, trees, a window.
///
/// The bright parts of the texture (above `threshold`) are spread from `center`. Its default value (a `strength` of 0) changes
/// nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct LightRays<T: Float = GpuFloat> {
    /// The light, in the uv of the texture (it can be outside of it).
    pub center: Vector2<T>,
    /// The length of the rays, as a part of the distance of each pixel to the light: `1` all the way.
    pub length: T,
    /// From `0` to `1`: how fast a ray fades from its pixel to the light. `1`: it doesn't.
    pub decay: T,
    /// The brightness that makes rays, as the eye sees it: `0` all, `1` only white.
    pub threshold: T,
    /// `0`: no ray, `1` normal, more: stronger.
    pub strength: T,
    /// Multiplies the light of the rays.
    pub color: Rgba<T>,
}
impl<T: Float> Default for LightRays<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self {
            center: Vector2::splat(T::HALF),
            length: effect_value(0.8),
            decay: effect_value(0.97),
            threshold: T::HALF,
            strength: T::ZERO,
            color: Rgba::WHITE,
        }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for LightRays<T> {
    fn wgsl() -> ShaderStr {
        LIGHT_RAYS_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [
            effect_param(self.center.x, self.center.y, self.length, self.decay),
            effect_param(self.threshold, self.strength, T::ZERO, T::ZERO),
            effect_color(self.color),
            GVec4::ZERO,
            GVec4::ZERO,
            GVec4::ZERO,
        ]
    }
}
