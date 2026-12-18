use super::*;

const SHOCKWAVE_WGSL: &str = "
// param(0): center (x, y) in uv, radius, width (in parts of the height). param(1): strength in uv, exponent.
fn fragment(in: Fragment) -> vec4<f32> {
    // A circle, whatever the size of the texture.
    let scale = vec2<f32>(fx_aspect(), 1.0);
    let delta = (in.uv0 - param(0).xy) * scale;
    let distance = length(delta);
    let x = clamp((distance - param(0).z) / max(param(0).w, 0.0001), -1.0, 1.0);
    let wave = pow_sin(x * 3.14159265, max(param(1).y, 0.00001)) * (1.0 - abs(x));
    let direction = delta / max(distance, 0.0001);
    return sample_0(in.uv0 - direction * wave * param(1).x / scale) * in.color;
}";

/// A ring that bends the first texture, like the wave of an explosion: make its `radius` grow, and its `strength` fade.
///
/// Its default value (a `strength` of 0) changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Shockwave<T: Float = GpuFloat> {
    /// In the uv of the texture: `(0.5, 0.5)` is its center.
    pub center: Vector2<T>,
    /// The radius of the ring, in parts of the height of the texture (it stays a circle).
    pub radius: T,
    /// The width of the ring, in parts of the height of the texture.
    pub width: T,
    /// How far the texture moves in the ring, in its uv: `0.02` is subtle, `0.1` strong.
    pub strength: T,
    /// Shape of the ring: `1` is a sine wave, higher values narrow its peaks.
    pub exponent: T,
}
impl<T: Float> Default for Shockwave<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { center: Vector2::splat(T::HALF), radius: effect_value(0.25), width: effect_value(0.1), strength: T::ZERO, exponent: T::ONE }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Shockwave<T> {
    fn wgsl() -> ShaderStr {
        SHOCKWAVE_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [effect_param(self.center.x, self.center.y, self.radius, self.width), effect_param(self.strength, self.exponent, T::ZERO, T::ZERO), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]
    }
}
