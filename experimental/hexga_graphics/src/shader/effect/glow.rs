use super::*;

const GLOW_WGSL: &str = "
// param(0): color. param(1): radius in pixels of the texture, softness, strength.
fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    let spacing = fx_texel() * param(1).x;
    // 3 rings of 8 samples: the most covered one makes an outline, their weighted average a glow.
    var most = 0.0;
    var sum = 0.0;
    var total = 0.0;
    for (var i = 0; i < 24; i++) {
        let ring = f32(i / 8 + 1) / 3.0;
        let angle = (f32(i % 8) + f32(i / 8) * 0.5) * 0.78539816;
        let offset = vec2<f32>(cos(angle), sin(angle)) * ring;
        let alpha = sample_0(in.uv0 + offset * spacing).a;
        let weight = 1.0 - ring * 0.8;
        most = max(most, alpha);
        sum += alpha * weight;
        total += weight;
    }
    let soft = clamp(sum / total * 2.0, 0.0, 1.0);
    let around = clamp(mix(most, soft, clamp(param(1).y, 0.0, 1.0)) * param(0).a * param(1).z, 0.0, 1.0);
    // Behind the texture: only where it is transparent.
    let glow = around * (1.0 - color.a);
    let alpha = color.a + glow;
    let rgb = (color.rgb * color.a + param(0).rgb * glow) / max(alpha, 0.0001);
    return vec4<f32>(rgb, alpha);
}";

/// An outline or a glow around what is drawn on the first texture (a sprite with transparent parts), behind it.
///
/// It is made of the alpha of the texture: around an opaque scene, there is nothing. It stays inside what is drawn, so the
/// texture needs a transparent margin. For lines on the edges inside a picture: [`EdgeDetect`].
///
/// Its default value (a `strength` of 0) changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Glow<T: Float = GpuFloat> {
    /// The color of the glow. Its alpha is how much it covers.
    pub color: Rgba<T>,
    /// How far it goes from the shape, in pixels of the texture.
    pub radius: T,
    /// `0`: a sharp outline, `1`: a soft glow that fades.
    pub softness: T,
    /// `0`: none, `1`: normal, more: stronger.
    pub strength: T,
}
impl<T: Float> Default for Glow<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { color: Rgba::WHITE, radius: T::EIGHT, softness: T::ONE, strength: T::ZERO }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Glow<T> {
    fn wgsl() -> ShaderStr {
        GLOW_WGSL.into()
    }

    fn is_neutral(&self) -> bool { self.strength <= T::ZERO }

    fn effect_params(&self) -> ShaderParams {
        [effect_color(self.color), effect_param(self.radius, self.softness, self.strength, T::ZERO), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]
    }
}
