use super::*;

/// A disk blur (24 samples alone, two separable 11-tap Gaussian passes in an effect stack) of the first texture. `radius` is a normalized strength, clamped to `0..=1`.
/// At `1`, the kernel radius is 3% of the first texture's shorter side, so it scales with the displayed scene.
/// `0` leaves the texture unchanged. The Gaussian standard deviation is half the radius.
///
/// Its shader is the one of [`ShaderEffect`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Blur<T: Float = GpuFloat> {
    pub radius: T,
}
impl<T: Float> Blur<T> {
    pub fn new(radius: T) -> Self {
        Self { radius }
    }
}

impl<T: Float> From<Blur<T>> for ShaderEffect<T> {
    fn from(blur: Blur<T>) -> Self { Self { blur, ..Default::default() } }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Blur<T> {
    fn wgsl() -> ShaderStr { ShaderEffect::<T>::wgsl() }
    fn effect_params(&self) -> ShaderParams { ShaderEffect::from(*self).effect_params() }
    fn is_neutral(&self) -> bool { self.radius <= T::ZERO }
    fn effect_passes(&self) -> Vec<ShaderState> {
        if self.is_neutral() { return Vec::new(); }
        vec![BlurPass { radius: self.radius, vertical: false }.shader_state(), BlurPass { radius: self.radius, vertical: true }.shader_state()]
    }
}

/// One separable Gaussian pass, used by effect stacks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlurPass<T: Float = GpuFloat> {
    pub radius: T,
    pub vertical: bool,
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for BlurPass<T> {
    fn wgsl() -> ShaderStr {
        r#"
fn fragment(in: Fragment) -> vec4<f32> {
    let size = fx_texture_size();
    let radius = clamp(param(0).x, 0.0, 1.0) * 0.03 * min(size.x, size.y);
    let direction = select(vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0), param(0).y > 0.5);
    var sum = vec4<f32>(0.0);
    var total = 0.0;
    for (var i = -5; i <= 5; i++) {
        let weight = exp(-2.0 * f32(i * i) / 25.0);
        let color = sample_0(in.uv0 + direction * fx_texel() * radius * f32(i) / 5.0);
        sum += vec4<f32>(color.rgb * color.a, color.a) * weight;
        total += weight;
    }
    return vec4<f32>(sum.rgb / max(sum.a, 0.00001), sum.a / total) * in.color;
}
"#.into()
    }
    fn effect_params(&self) -> ShaderParams {
        [effect_param(self.radius, if self.vertical { T::ONE } else { T::ZERO }, T::ZERO, T::ZERO), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]
    }
    fn is_neutral(&self) -> bool { self.radius <= T::ZERO }
}
