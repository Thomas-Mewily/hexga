use super::*;

const BLOOM_WGSL: &str = "
// param(0): threshold, intensity, radius in pixels of the texture, softness.

// The part of a color brighter than the threshold.
fn bloom_bright(color: vec3<f32>) -> vec3<f32> {
    let knee = max(param(0).w, 0.0001);
    return color * smoothstep(param(0).x - knee, param(0).x + knee, fx_luminance(fx_to_perceptual(color)));
}

fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    let spacing = fx_texel() * param(0).z;
    // Each pixel turns the disk of its samples: a fine noise instead of rings.
    let turn = fx_hash(in.clip_position.xy) * 6.2831853;
    let rotation = mat2x2<f32>(cos(turn), sin(turn), -sin(turn), cos(turn));
    var sum = vec3<f32>(0.0);
    var total = 0.0;
    for (var i = 0; i < 24; i++) {
        let offset = rotation * fx_vogel(i, 24);
        let weight = exp(-3.0 * dot(offset, offset));
        sum += bloom_bright(sample_0(in.uv0 + offset * spacing).rgb) * weight;
        total += weight;
    }
    return vec4<f32>(color.rgb + sum / total * in.color.rgb * param(0).y, color.a);
}";

/// The bright parts of the first texture shine around them: a light, a fire, a laser...
///
/// Done in one pass (24 samples), on the bright parts only: their glow is added to the texture. It stays inside what is drawn,
/// so draw a scene with a margin.
///
/// Its default value (an `intensity` of 0) changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Bloom<T: Float = GpuFloat> {
    /// The brightness that shines, as the eye sees it: `0` all, `1` only white.
    pub threshold: T,
    /// How bright the glow is: `0` none, `1` normal, more: stronger.
    pub intensity: T,
    /// How far it shines, in pixels of the texture.
    pub radius: T,
    /// Around the threshold, the colors shine a bit: a smooth start.
    pub softness: T,
}
impl<T: Float> Default for Bloom<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { threshold: effect_value(0.7), intensity: T::ZERO, radius: effect_value(32.), softness: effect_value(0.1) }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Bloom<T> {
    fn wgsl() -> ShaderStr {
        BLOOM_WGSL.into()
    }

    fn is_neutral(&self) -> bool { self.intensity <= T::ZERO }

    fn effect_params(&self) -> ShaderParams {
        [effect_param(self.threshold, self.intensity, self.radius, self.softness), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]
    }
}
