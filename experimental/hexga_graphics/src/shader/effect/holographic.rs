use super::*;

const HOLOGRAPHIC_WGSL: &str = "
// param(0): light (x, y) in uv, scale, strength. param(1): shine, shine width, sparkle, speed.
fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    let uv = in.uv0;
    let light = param(0).xy;
    let strength = clamp(param(0).w, 0.0, 1.0);

    // Bands of rainbow across the diagonal, bent by a noise like a crumpled foil. They follow the light: they shift when it moves,
    // like a foil card tilted under a lamp.
    let bend = (fx_noise(uv * 5.0) + 0.5 * fx_noise(uv * 11.0 + 3.7)) * 0.45;
    let phase = dot(uv, vec2<f32>(0.8, 0.5)) * param(0).z + dot(light, vec2<f32>(1.4, -1.1)) + bend + time() * param(1).w;
    let rainbow = fx_rainbow(phase);
    // Stronger where the texture is bright: the light reflected by a print.
    let luminance = fx_luminance(fx_to_perceptual(color.rgb));
    let foil = color.rgb * (0.85 + 0.3 * rainbow) + rainbow * (0.015 + 0.06 * luminance);

    // The glint: a band of light across the diagonal, at the light.
    let along = dot(uv - light, vec2<f32>(0.8, -0.6));
    let width = max(param(1).y, 0.0001);
    let glint = exp(-along * along / (width * width)) * param(1).x;

    // Sparkles: some small cells twinkle, more in the glint.
    let cell = floor(uv * fx_texture_size() / 3.0);
    let random = fx_hash(cell);
    let twinkle = step(1.0 - 0.08 * clamp(param(1).z, 0.0, 1.0), random) * (0.5 + 0.5 * pow_sin(time() * 5.0 + random * 60.0, 3.0));
    let sparkles = twinkle * (0.04 + 0.15 * glint);

    let light_color = mix(vec3<f32>(1.0), rainbow, 0.35);
    let rgb = foil + light_color * (glint * 0.18 + sparkles);
    return vec4<f32>(mix(color.rgb, rgb, strength), color.a);
}";

/// A shiny holographic foil, like a rare trading card: bands of rainbow, a glint and sparkles, that move with the light.
///
/// Move [`Self::light`] (with the mouse, or the tilt of a card) and its colors shift, and the glint follows it.
///
/// Its default value (a `strength` of 0) changes nothing. See [`Hologram`] for a projected hologram.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Holographic<T: Float = GpuFloat> {
    /// `0`: unchanged, `1`: a foil.
    pub strength: T,
    /// Where the light is, in the uv of the texture (`(0.5, 0.5)` is its center, and it can be outside).
    pub light: Vector2<T>,
    /// How many bands of rainbow are across the texture.
    pub scale: T,
    /// How bright the glint is: `0` none.
    pub shine: T,
    /// How wide the glint is, in the uv of the texture.
    pub shine_width: T,
    /// How many sparkles there are, from `0` to `1`.
    pub sparkle: T,
    /// How fast the rainbow moves by itself, in bands each second: `0` only with the light.
    pub speed: T,
}
impl<T: Float> Default for Holographic<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self {
            strength: T::ZERO,
            light: Vector2::splat(T::HALF),
            scale: effect_value(2.),
            shine: T::ONE,
            shine_width: effect_value(0.12),
            sparkle: T::HALF,
            speed: effect_value(0.05),
        }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Holographic<T> {
    fn wgsl() -> ShaderStr {
        HOLOGRAPHIC_WGSL.into()
    }

    fn is_neutral(&self) -> bool { self.strength <= T::ZERO }
    fn effect_passes(&self) -> Vec<ShaderState> {
        if self.is_neutral() { return Vec::new(); }
        let field = ScalarField { center: self.light, ..Default::default() };
        let mut passes = Rainbow { strength: self.strength, scale: self.scale, speed: self.speed, plastic: effect_value(0.9), distortion: effect_value(0.12), field, ..Default::default() }.effect_passes();
        passes.extend(Iridescence { strength: self.strength * self.shine * effect_value(0.18), width: self.shine_width, field, ..Default::default() }.effect_passes());
        passes.extend(Stars { strength: self.strength * self.sparkle * effect_value(0.3), count: effect_value(28.), min_size: effect_value(0.6), max_size: effect_value(3.), field, ..Default::default() }.effect_passes());
        passes
    }

    fn effect_params(&self) -> ShaderParams {
        [
            effect_param(self.light.x, self.light.y, self.scale, self.strength),
            effect_param(self.shine, self.shine_width, self.sparkle, self.speed),
            GVec4::ZERO,
            GVec4::ZERO,
            GVec4::ZERO,
            GVec4::ZERO,
        ]
    }
}
