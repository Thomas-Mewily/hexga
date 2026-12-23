use super::*;

const SOURCE: &str = r#"
fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    let count = clamp(param(0).y, 0.0, 4096.0);
    let grid = clamp(param(2).y, 1.0, 64.0);
    let cell = floor(in.uv0 * grid);
    let size = fx_texture_size();
    var light = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let id = cell + vec2<f32>(f32(x), f32(y));
            if (any(id < vec2<f32>(0.0)) || any(id >= vec2<f32>(grid))) { continue; }
            if (fx_hash(id + 19.0) > count / (grid * grid)) { continue; }
            let random = fx_hash(id);
            let center = (id + 0.15 + fx_hash2(id) * 0.7) / grid;
            let radius = clamp(mix(max(param(0).z, 0.1), max(param(0).w, param(0).z), random), 0.1, max(min(size.x, size.y) / grid * 0.45, 0.1));
            let d = abs((in.uv0 - center) * size) / max(radius, 0.1);
            let cross_light = exp(-24.0 * min(d.x, d.y)) * pow(max(1.0 - max(d.x, d.y), 0.0), 2.0);
            let twinkle = max(waveform(time() * param(2).x + random * 6.2831853, param(5)), 0.0);
            light += (cross_light + exp(-12.0 * dot(d, d))) * twinkle;
        }
    }
    let amount = max(param(0).x, 0.0) * scalar_field(in.uv0, param(3), param(4));
    return vec4<f32>(color.rgb + param(1).rgb * param(1).a * light * amount, color.a);
}
"#;

/// Animated colored star glints. Count, size range and twinkle waveform are independent controls.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Stars<T: Float = GpuFloat> {
    /// Overall intensity; nonpositive disables.
    pub strength: T,
    /// Approximate number of stars per texture. Density changes reveal stable candidates; existing stars do not move.
    pub count: T,
    /// Candidate grid cells per axis (1..64). Only changing this scale moves existing stars.
    pub scale: T,
    /// Minimum star radius in texture pixels.
    pub min_size: T,
    /// Maximum star radius in texture pixels.
    pub max_size: T,
    /// Twinkle speed in radians per second.
    pub speed: T,
    /// Star color and opacity.
    pub color: Rgba<T>,
    /// Spatial influence in UV coordinates; negative falloff makes the effect hollow.
    pub field: ScalarField<T>,
    /// Wave shape, exponent, rectification and phase; continuously interpolable.
    pub wave: Waveform<T>,
}
impl<T: Float> Default for Stars<T> {
    fn default() -> Self {
        Self { strength: T::ZERO, count: effect_value(50.), scale: effect_value(16.), min_size: effect_value(1.), max_size: effect_value(8.), speed: effect_value(2.), color: Rgba::WHITE, field: Default::default(), wave: Waveform { exponent: effect_value(4.), ..Default::default() } }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Stars<T> {
    fn wgsl() -> ShaderStr { SOURCE.into() }
    fn effect_params(&self) -> ShaderParams {
        let [field_a, field_b] = scalar_field_params(self.field);
        [effect_param(self.strength, self.count, self.min_size, self.max_size), effect_color(self.color), effect_param(self.speed, self.scale, T::ZERO, T::ZERO), field_a, field_b, waveform_params(self.wave)]
    }
    fn is_neutral(&self) -> bool { self.strength <= T::ZERO || self.count <= T::ZERO || self.field.intensity <= T::ZERO }
}

impl<T: Float> Lerp<T> for Stars<T> {
    type Output = Self;
    fn lerp_unclamped(self, dest: Self, t: T) -> Self {
        Self {
            strength: self.strength + (dest.strength - self.strength) * t,
            count: self.count + (dest.count - self.count) * t,
            scale: self.scale + (dest.scale - self.scale) * t,
            min_size: self.min_size + (dest.min_size - self.min_size) * t,
            max_size: self.max_size + (dest.max_size - self.max_size) * t,
            speed: self.speed + (dest.speed - self.speed) * t,
            color: Rgba::new(self.color.r + (dest.color.r - self.color.r) * t, self.color.g + (dest.color.g - self.color.g) * t, self.color.b + (dest.color.b - self.color.b) * t, self.color.a + (dest.color.a - self.color.a) * t),
            field: self.field.lerp_unclamped(dest.field, t),
            wave: self.wave.lerp_unclamped(dest.wave, t),
        }
    }
}
