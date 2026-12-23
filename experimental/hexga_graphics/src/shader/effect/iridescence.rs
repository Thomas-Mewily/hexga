use super::*;

const SOURCE: &str = r#"
fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    let d = in.uv0 - param(3).xy;
    let radial = mix(length(d), max(abs(d.x), abs(d.y)), clamp(param(4).y, 0.0, 1.0));
    let along = mix(dot(d, vec2<f32>(cos(param(0).y), sin(param(0).y))), radial, clamp(param(2).x, 0.0, 1.0));
    let offset = waveform(time() * param(0).w, param(5)) * 0.5;
    let width = max(abs(param(0).z), 0.0001);
    let glint = exp(-pow((along - offset) / width, 2.0));
    let amount = max(param(0).x, 0.0) * scalar_field(in.uv0, param(3), param(4));
    return vec4<f32>(color.rgb + param(1).rgb * param(1).a * glint * amount, color.a);
}
"#;

/// A stylized moving reflection band, separate from rainbow foil and star glints.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Iridescence<T: Float = GpuFloat> {
    /// Reflection intensity; nonpositive disables.
    pub strength: T,
    /// Band direction in radians.
    pub direction: T,
    /// Band width in UV units.
    pub width: T,
    /// Animation speed in radians per second.
    pub speed: T,
    /// Reflection color and opacity.
    pub color: Rgba<T>,
    /// Blend from a directional band to concentric reflection rings.
    pub radial: T,
    /// Spatial influence in UV coordinates; negative falloff makes the effect hollow.
    pub field: ScalarField<T>,
    /// Wave shape, exponent, rectification and phase; continuously interpolable.
    pub wave: Waveform<T>,
}
impl<T: Float> Default for Iridescence<T> {
    fn default() -> Self {
        Self { strength: T::ZERO, direction: effect_value(-0.6), width: effect_value(0.12), speed: effect_value(0.6), color: Rgba::WHITE, radial: T::ZERO, field: Default::default(), wave: Default::default() }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Iridescence<T> {
    fn wgsl() -> ShaderStr { SOURCE.into() }
    fn effect_params(&self) -> ShaderParams {
        let [field_a, field_b] = scalar_field_params(self.field);
        [effect_param(self.strength, self.direction, self.width, self.speed), effect_color(self.color), effect_param(self.radial, T::ZERO, T::ZERO, T::ZERO), field_a, field_b, waveform_params(self.wave)]
    }
    fn is_neutral(&self) -> bool { self.strength <= T::ZERO || self.field.intensity <= T::ZERO }
}

impl<T: Float> Lerp<T> for Iridescence<T> {
    type Output = Self;
    fn lerp_unclamped(self, dest: Self, t: T) -> Self {
        Self {
            strength: self.strength + (dest.strength - self.strength) * t,
            direction: self.direction + (dest.direction - self.direction) * t,
            width: self.width + (dest.width - self.width) * t,
            speed: self.speed + (dest.speed - self.speed) * t,
            color: Rgba::new(self.color.r + (dest.color.r - self.color.r) * t, self.color.g + (dest.color.g - self.color.g) * t, self.color.b + (dest.color.b - self.color.b) * t, self.color.a + (dest.color.a - self.color.a) * t),
            radial: self.radial + (dest.radial - self.radial) * t,
            field: self.field.lerp_unclamped(dest.field, t),
            wave: self.wave.lerp_unclamped(dest.wave, t),
        }
    }
}
