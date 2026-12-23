use super::*;

const SOURCE: &str = r#"
fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    let delta = in.uv0 - param(3).xy;
    let direction = vec2<f32>(cos(param(0).y), sin(param(0).y));
    let distance = mix(length(delta), max(abs(delta.x), abs(delta.y)), clamp(param(4).y, 0.0, 1.0));
    let along = mix(dot(delta, direction), distance, clamp(param(1).x, 0.0, 1.0));
    // The bands bend like on a crumpled foil: 4 folds across the height, smaller ones in them.
    let bend = fx_crumple(in.uv0 * vec2<f32>(fx_aspect(), 1.0) * 4.0);
    let phase = (along * param(0).z + time() * param(0).w + bend * param(1).y) * 6.2831853;
    let rainbow = vec3<f32>(waveform(phase, param(5)), waveform(phase + 2.0943951, param(5)), waveform(phase + 4.1887902, param(5))) * 0.5 + 0.5;
    let luminance = fx_luminance(color.rgb);
    // Preserve the artwork: pigment modulation blends towards a thin, glossy reflected film.
    let pigment = color.rgb * (0.55 + rainbow * 0.9);
    let glossy = color.rgb + rainbow * (0.025 + 0.16 * sqrt(max(luminance, 0.0)));
    let foil = mix(pigment, glossy, clamp(param(1).z, 0.0, 1.0));
    let amount = max(param(0).x, 0.0) * scalar_field(in.uv0, param(3), param(4));
    return vec4<f32>(mix(color.rgb, foil, amount), color.a);
}
"#;

/// Rainbow foil, independent of stars and white reflections. Default strength zero disables it.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Rainbow<T: Float = GpuFloat> {
    /// Overall intensity; nonpositive disables.
    pub strength: T,
    /// Direction in radians.
    pub direction: T,
    /// Number of color bands.
    pub scale: T,
    /// Animation speed in cycles per second.
    pub speed: T,
    /// 0 directional bands, 1 distance from the field center.
    pub radial: T,
    /// How much the bands bend, like on a crumpled foil, in bands: `0` straight.
    pub distortion: T,
    /// 0 flat colors, 1 glossy modulation by the source image.
    pub plastic: T,
    /// Spatial influence in UV coordinates; negative falloff makes the effect hollow.
    pub field: ScalarField<T>,
    /// Wave shape, exponent, rectification and phase; continuously interpolable.
    pub wave: Waveform<T>,
}
impl<T: Float> Default for Rainbow<T> {
    fn default() -> Self {
        Self { strength: T::ZERO, direction: effect_value(0.6), scale: effect_value(3.), speed: effect_value(0.08), radial: T::ZERO, distortion: effect_value(0.2), plastic: T::HALF, field: Default::default(), wave: Default::default() }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Rainbow<T> {
    fn wgsl() -> ShaderStr { SOURCE.into() }
    fn effect_params(&self) -> ShaderParams {
        let [field_a, field_b] = scalar_field_params(self.field);
        [effect_param(self.strength, self.direction, self.scale, self.speed), effect_param(self.radial, self.distortion, self.plastic, T::ZERO), GVec4::ZERO, field_a, field_b, waveform_params(self.wave)]
    }
    fn is_neutral(&self) -> bool { self.strength <= T::ZERO || self.field.intensity <= T::ZERO }
}

impl<T: Float> Lerp<T> for Rainbow<T> {
    type Output = Self;
    fn lerp_unclamped(self, dest: Self, t: T) -> Self {
        Self {
            strength: self.strength + (dest.strength - self.strength) * t,
            direction: self.direction + (dest.direction - self.direction) * t,
            scale: self.scale + (dest.scale - self.scale) * t,
            speed: self.speed + (dest.speed - self.speed) * t,
            radial: self.radial + (dest.radial - self.radial) * t,
            distortion: self.distortion + (dest.distortion - self.distortion) * t,
            plastic: self.plastic + (dest.plastic - self.plastic) * t,
            field: self.field.lerp_unclamped(dest.field, t),
            wave: self.wave.lerp_unclamped(dest.wave, t),
        }
    }
}
