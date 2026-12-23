use super::*;

/// The 3 passes of [`Holographic::effect_passes`] in one: the parameters are theirs (see [`Holographic::effect_params`]).
const HOLOGRAPHIC_WGSL: &str = "
// param(0): light (x, y) in uv, bands, strength of the rainbow. param(1): its speed, its distortion, its plastic, the speed of the glint.
// param(2): strength of the glint, its width, strength of the stars, their speed. param(3): their count, grid, smallest and longest rays.
// param(4): the wave of their twinkle. param(5): radius and falloff of their field around the light.
fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    let uv = in.uv0;
    let to_light = uv - param(0).xy;

    // Bands of rainbow across the diagonal, bent like on a crumpled foil. They follow the light: they shift when it moves, like a
    // foil card tilted under a lamp.
    let bend = fx_crumple(uv * vec2<f32>(fx_aspect(), 1.0) * 4.0);
    let phase = (dot(to_light, vec2<f32>(0.8253356, 0.5646425)) * param(0).z + time() * param(1).x + bend * param(1).y) * 6.2831853;
    let rainbow = 0.5 + 0.5 * sin(phase + vec3<f32>(0.0, 2.0943951, 4.1887902));
    // A thin glossy film over the print, brighter where the print is.
    let pigment = color.rgb * (0.55 + rainbow * 0.9);
    let glossy = color.rgb + rainbow * (0.025 + 0.16 * sqrt(max(fx_luminance(color.rgb), 0.0)));
    var rgb = mix(color.rgb, mix(pigment, glossy, clamp(param(1).z, 0.0, 1.0)), max(param(0).w, 0.0));

    // The glint: a band of light across the other diagonal, that swings around the light.
    let along = dot(to_light, vec2<f32>(0.8253356, -0.5646425)) - sin(time() * param(1).w) * 0.5;
    let width = max(abs(param(2).y), 0.0001);
    rgb += exp(-pow(along / width, 2.0)) * max(param(2).x, 0.0);

    // The stars, brighter near the light.
    let near = scalar_field(uv, vec4<f32>(param(0).xy, 0.0, param(5).x), vec4<f32>(param(5).y, 0.0, 1.0, 0.0));
    rgb += fx_stars(uv, param(3).x, param(3).y, param(3).zw, param(2).w, param(4)) * max(param(2).z, 0.0) * near;
    return vec4<f32>(rgb, color.a);
}";

/// A shiny holographic foil, like a rare trading card: bands of rainbow bent like on a crumpled foil, a glint and twinkling stars,
/// that move with the light.
///
/// Move [`Self::light`] (with the mouse, or the tilt of a card) and its colors shift, the glint follows it, and the stars near it
/// shine the most.
///
/// In an effect stack, it is a [`Rainbow`], an [`Iridescence`] and [`Stars`], one after the other. As one shader (a
/// [`ShaderState`]), it is the 3 at once.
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
    /// How much the bands bend, like on a crumpled foil, in bands: `0` straight.
    pub distortion: T,
    /// How bright the glint is: `0` none.
    pub shine: T,
    /// How wide the glint is, in the uv of the texture.
    pub shine_width: T,
    /// How many stars there are and how bright, from `0` to `1`.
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
            distortion: effect_value(1.2),
            shine: T::ONE,
            shine_width: effect_value(0.12),
            sparkle: T::HALF,
            speed: effect_value(0.05),
        }
    }
}
impl<T: Float> Holographic<T> {
    /// Its bands of rainbow.
    fn rainbow(&self) -> Rainbow<T> {
        Rainbow {
            strength: self.strength,
            scale: self.scale,
            speed: self.speed,
            distortion: self.distortion,
            plastic: effect_value(0.85),
            field: ScalarField { center: self.light, ..Default::default() },
            ..Default::default()
        }
    }

    /// Its glint.
    fn glint(&self) -> Iridescence<T> {
        Iridescence { strength: self.strength * self.shine * effect_value(0.25), width: self.shine_width, field: ScalarField { center: self.light, ..Default::default() }, ..Default::default() }
    }

    /// Its stars: the more `sparkle`, the more of them and the brighter. The brightest near the light.
    fn stars(&self) -> Stars<T> {
        let sparkle = self.sparkle.clamp(T::ZERO, T::ONE);
        Stars {
            strength: self.strength * (effect_value::<T>(0.6) + sparkle * effect_value(0.8)),
            count: sparkle * effect_value(64.),
            scale: effect_value(12.),
            min_size: effect_value(4.),
            max_size: effect_value(15.),
            speed: effect_value(2.5),
            field: ScalarField { center: self.light, radius: effect_value(2.5), falloff: T::ONE, ..Default::default() },
            wave: Waveform { exponent: effect_value(3.), absolute: T::ONE, ..Default::default() },
            ..Default::default()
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
        let mut passes = self.rainbow().effect_passes();
        passes.extend(self.glint().effect_passes());
        passes.extend(self.stars().effect_passes());
        passes
    }

    /// The parameters of its 3 passes in one shader.
    fn effect_params(&self) -> ShaderParams {
        let (rainbow, glint, stars) = (self.rainbow(), self.glint(), self.stars());
        [
            effect_param(self.light.x, self.light.y, rainbow.scale, rainbow.strength),
            effect_param(rainbow.speed, rainbow.distortion, rainbow.plastic, glint.speed),
            effect_param(glint.strength, glint.width, stars.strength, stars.speed),
            effect_param(stars.count, stars.scale, stars.min_size, stars.max_size),
            waveform_params(stars.wave),
            effect_param(stars.field.radius, stars.field.falloff, T::ZERO, T::ZERO),
        ]
    }
}
