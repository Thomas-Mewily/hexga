use super::*;

const HOLOGRAM_WGSL: &str = "
// param(0): strength, speed, scanlines (over the height). param(1): tint.
fn fragment(in: Fragment) -> vec4<f32> {
    let strength = clamp(param(0).x, 0.0, 1.0);
    let t = time() * param(0).y;
    // Sometimes, a band of the image jumps aside.
    let frame = floor(t * 12.0);
    let band = floor(in.uv0.y * 32.0);
    let glitch = step(0.94, fx_hash(vec2<f32>(band, frame)));
    let shift = (fx_hash(vec2<f32>(band + 13.0, frame)) - 0.5) * 0.08 * glitch * strength;
    let uv = in.uv0 + vec2<f32>(shift, 0.0);

    let original = sample_0(in.uv0) * in.color;
    let color = sample_0(uv) * in.color;
    let luminance = fx_luminance(fx_to_perceptual(color.rgb));
    let tint = fx_to_perceptual(param(1).rgb);
    let shimmer = fx_to_perceptual(fx_rainbow(in.uv0.y * 1.5 + in.uv0.x * 0.5 - t * 0.25));
    let scanline = 0.7 + 0.3 * sin((in.uv0.y * param(0).z - t * 2.0) * 6.2831853);
    let flicker = 0.85 + 0.15 * fx_noise(vec2<f32>(t * 20.0, 0.5));
    let rim = fx_edge(uv, fx_texel() * 1.5);
    let rgb = (tint * (0.25 + luminance + rim) + shimmer * 0.3 * luminance) * scanline * flicker;
    let alpha = color.a * clamp(0.35 + luminance * 0.65 + rim, 0.0, 1.0) * flicker;
    return mix(original, vec4<f32>(fx_to_linear(rgb), alpha), strength);
}";

/// Seen as a hologram: tinted, translucent, with scanlines, a rainbow shimmer, a flicker and glitches. It moves with the time.
///
/// See [`Holographic`] for a shiny foil.
///
/// Its default value (a `strength` of 0) changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Hologram<T: Float = GpuFloat> {
    /// `0`: unchanged, `1`: a hologram.
    pub strength: T,
    /// How fast it moves: `1` normal, `0` still.
    pub speed: T,
    /// The number of scanlines over the height of the texture.
    pub scanlines: T,
    /// The color of the light of the hologram.
    pub tint: Rgba<T>,
}
impl<T: Float> Default for Hologram<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { strength: T::ZERO, speed: T::ONE, scanlines: effect_value(80.), tint: Rgba::new(effect_value(0.2), effect_value(0.8), T::ONE, T::ONE) }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Hologram<T> {
    fn wgsl() -> ShaderStr {
        HOLOGRAM_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [effect_param(self.strength, self.speed, self.scanlines, T::ZERO), effect_color(self.tint), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]
    }
}
