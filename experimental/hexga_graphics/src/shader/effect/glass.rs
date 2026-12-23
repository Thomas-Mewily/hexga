use super::*;

const SOURCE: &str = r#"
fn fragment(in: Fragment) -> vec4<f32> {
    let original = sample_0(in.uv0) * in.color;
    let delta = in.uv0 - param(2).xy;
    let uv = in.uv0 + delta * dot(delta, delta) * param(0).z * fx_texel();
    var sum = vec4<f32>(0.0);
    for (var i = 0; i < 16; i++) {
        let c = sample_0(uv + fx_vogel(i, 16) * max(param(0).y, 0.0) * fx_texel());
        sum += vec4<f32>(c.rgb * c.a, c.a);
    }
    let filtered = vec4<f32>(sum.rgb / max(sum.a, 0.00001), sum.a / 16.0) * in.color;
    let gray = fx_luminance(filtered.rgb);
    let saturation = max(filtered.r, max(filtered.g, filtered.b)) - min(filtered.r, min(filtered.g, filtered.b));
    let vibrant = mix(vec3<f32>(gray), filtered.rgb, 1.0 + param(0).w * (1.0 - clamp(saturation, 0.0, 1.0)));
    let material = mix(vibrant, param(1).rgb, clamp(param(1).a, 0.0, 1.0));
    let amount = clamp(max(param(0).x, 0.0) * scalar_field(in.uv0, param(2), param(3)), 0.0, 1.0);
    return mix(original, vec4<f32>(material, filtered.a), amount);
}
"#;

/// A translucent backdrop material: filtered source texture, refraction, tint and vibrancy. Draw the backdrop first.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Glass<T: Float = GpuFloat> {
    /// Overall effect intensity; nonpositive disables.
    pub strength: T,
    /// Blur radius in source pixels.
    pub blur: T,
    /// Radial refraction in source pixels.
    pub refraction: T,
    /// Saturation boost, strongest in muted colors.
    pub vibrancy: T,
    /// Material tint; alpha controls the tint mix.
    pub tint: Rgba<T>,
    /// Spatial influence in UV coordinates; negative falloff makes the effect hollow.
    pub field: ScalarField<T>,
}
impl<T: Float> Default for Glass<T> {
    fn default() -> Self {
        Self { strength: T::ZERO, blur: effect_value(6.), refraction: effect_value(3.), vibrancy: effect_value(0.4), tint: Rgba::new(T::ONE, T::ONE, T::ONE, effect_value(0.15)), field: Default::default() }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Glass<T> {
    fn wgsl() -> ShaderStr { SOURCE.into() }
    fn effect_params(&self) -> ShaderParams {
        let [a, b] = scalar_field_params(self.field);
        [effect_param(self.strength, self.blur, self.refraction, self.vibrancy), effect_color(self.tint), a, b, GVec4::ZERO, GVec4::ZERO]
    }
    fn is_neutral(&self) -> bool { self.strength <= T::ZERO || self.field.intensity <= T::ZERO }
}

impl<T: Float> Lerp<T> for Glass<T> {
    type Output = Self;
    fn lerp_unclamped(self, dest: Self, t: T) -> Self {
        Self {
            strength: self.strength + (dest.strength - self.strength) * t,
            blur: self.blur + (dest.blur - self.blur) * t,
            refraction: self.refraction + (dest.refraction - self.refraction) * t,
            vibrancy: self.vibrancy + (dest.vibrancy - self.vibrancy) * t,
            tint: Rgba::new(self.tint.r + (dest.tint.r - self.tint.r) * t, self.tint.g + (dest.tint.g - self.tint.g) * t, self.tint.b + (dest.tint.b - self.tint.b) * t, self.tint.a + (dest.tint.a - self.tint.a) * t),
            field: self.field.lerp_unclamped(dest.field, t),
        }
    }
}
