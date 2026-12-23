use super::*;

const SOURCE: &str = r#"
fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    let pixel = vec2<u32>(floor(in.clip_position.xy / max(param(0).y, 1.0))) % vec2<u32>(4u);
    let bayer = array<f32, 16>(0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
    let threshold = (bayer[pixel.y * 4u + pixel.x] + 0.5) / 16.0;
    let coverage = clamp(param(0).x * scalar_field(in.uv0, param(1), param(2)) * color.a, 0.0, 1.0);
    if (coverage < threshold) { discard; }
    return vec4<f32>(color.rgb, 1.0);
}
"#;

/// Ordered pixel coverage (screen-door transparency). Surviving pixels are fully opaque; the rest are discarded.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CoverageDither<T: Float = GpuFloat> {
    /// Fraction of pixels retained, 0..1; multiplied by source alpha.
    pub coverage: T,
    /// Size of a dither cell in screen pixels.
    pub size: T,
    /// Spatial influence in UV coordinates; negative falloff makes the effect hollow.
    pub field: ScalarField<T>,
}
impl<T: Float> Default for CoverageDither<T> {
    fn default() -> Self {
        Self { coverage: T::ONE, size: T::ONE, field: Default::default() }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for CoverageDither<T> {
    fn wgsl() -> ShaderStr { SOURCE.into() }
    fn effect_params(&self) -> ShaderParams {
        let [a, b] = scalar_field_params(self.field);
        [effect_param(self.coverage, self.size, T::ZERO, T::ZERO), a, b, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]
    }
    fn is_neutral(&self) -> bool { self.field.intensity <= T::ZERO }
}

impl<T: Float> Lerp<T> for CoverageDither<T> {
    type Output = Self;
    fn lerp_unclamped(self, dest: Self, t: T) -> Self {
        Self {
            coverage: self.coverage + (dest.coverage - self.coverage) * t,
            size: self.size + (dest.size - self.size) * t,
            field: self.field.lerp_unclamped(dest.field, t),
        }
    }
}
