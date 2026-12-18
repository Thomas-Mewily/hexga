use super::*;

const FILM_GRAIN_WGSL: &str = "
// param(0): strength, size in pixels of the target, speed (changes per second).
fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    let frame = floor(time() * param(0).z);
    let cell = floor(in.clip_position.xy / max(param(0).y, 1.0));
    let grain = fx_hash(cell + vec2<f32>(frame * 17.31, frame * 7.77)) - 0.5;
    // Stronger in the middle tones, like a film.
    let perceptual = fx_to_perceptual(color.rgb);
    let middle = 1.0 - abs(fx_luminance(perceptual) * 2.0 - 1.0);
    let rgb = perceptual + grain * param(0).x * (0.5 + 0.5 * middle);
    return vec4<f32>(fx_to_linear(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0))), color.a);
}";

/// A random grain on the first texture, that changes `speed` times per second: like a film.
///
/// Its default value (a `strength` of 0) changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct FilmGrain<T: Float = GpuFloat> {
    /// `0`: unchanged, `0.1` is subtle, `0.3` strong.
    pub strength: T,
    /// The size of a grain, in pixels of the target (the window or a [`RenderTarget`]), at least 1.
    pub size: T,
    /// How many times per second it changes. `0`: it doesn't move.
    pub speed: T,
}
impl<T: Float> Default for FilmGrain<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { strength: T::ZERO, size: effect_value(1.5), speed: T::TWENTY_FOUR }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for FilmGrain<T> {
    fn wgsl() -> ShaderStr {
        FILM_GRAIN_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [effect_param(self.strength, self.size, self.speed, T::ZERO), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]
    }
}
