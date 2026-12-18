use super::*;

const WOBBLE_WGSL: &str = "
// param(0): amplitude in uv, frequency (waves over the texture), speed (waves per second), exponent.
fn fragment(in: Fragment) -> vec4<f32> {
    let t = time() * param(0).z * 6.2831853;
    let f = param(0).y * 6.2831853;
    let uv = in.uv0;
    let wave = vec2<f32>(
        pow_sin(uv.y * f + t, max(param(0).w, 0.00001)) + 0.5 * pow_sin(uv.y * f * 2.3 - t * 1.3, max(param(0).w, 0.00001)),
        pow_cos(uv.x * f + t * 0.8, max(param(0).w, 0.00001)) + 0.5 * pow_cos(uv.x * f * 1.7 + t * 1.1, max(param(0).w, 0.00001)),
    );
    return sample_0(uv + wave * param(0).x / 1.5) * in.color;
}";

/// The first texture waves, like seen under water or through a heat haze. It moves with the time.
///
/// Its default value (an `amplitude` of 0) changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Wobble<T: Float = GpuFloat> {
    /// How far the texture moves, in its uv: `0.005` is subtle, `0.03` strong.
    pub amplitude: T,
    /// The number of waves over the texture.
    pub frequency: T,
    /// The number of waves that pass each second: `0` still.
    pub speed: T,
    /// Shape of the waves: `1` is a sine wave, higher values narrow its peaks.
    pub exponent: T,
}
impl<T: Float> Default for Wobble<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { amplitude: T::ZERO, frequency: T::FOUR, speed: T::HALF, exponent: T::ONE }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Wobble<T> {
    fn wgsl() -> ShaderStr {
        WOBBLE_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [effect_param(self.amplitude, self.frequency, self.speed, self.exponent), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]
    }
}
