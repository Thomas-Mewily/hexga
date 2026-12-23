use super::*;

const SOURCE: &str = r#"
fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    let p = (in.uv0 - param(0).xy) / max(abs(param(0).zw), vec2<f32>(0.00001));
    let r = clamp(param(1).y, 0.0, 1.0);
    let q = abs(p) - vec2<f32>(1.0 - r);
    let box_distance = length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
    var distance = mix(length(p) - 1.0, box_distance, clamp(param(1).x, 0.0, 1.0));
    distance -= param(2).y * waveform(atan2(p.y, p.x) * param(2).z + time() * param(2).w, param(3));
    let feather = max(max(param(1).z, fwidth(distance)), 0.00001);
    let inside = 1.0 - smoothstep(-feather, feather, distance);
    let mask = mix(inside, 1.0 - inside, clamp(param(2).x, 0.0, 1.0));
    return vec4<f32>(color.rgb, color.a * mix(1.0, mask, clamp(param(1).w, 0.0, 1.0)));
}
"#;

/// A soft shader mask: circle, rounded rectangle and animated waveform boundary. Scissor remains a rectangular bounds check.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ShaderClip<T: Float = GpuFloat> {
    /// Center in local UV coordinates.
    pub center: Vector2<T>,
    /// Half extents in local UV coordinates.
    pub radius: Vector2<T>,
    /// 0 ellipse, 1 rounded rectangle.
    pub shape_mix: T,
    /// Rectangle corner radius in normalized units: 0 sharp, 1 round.
    pub roundness: T,
    /// Edge softness in normalized radius units; zero uses pixel antialiasing.
    pub feather: T,
    /// Mask blend: 0 disabled, 1 fully clipped.
    pub strength: T,
    /// 0 keep inside, 1 keep outside; intermediate values blend the masks.
    pub hollow: T,
    /// Boundary modulation relative to radius.
    pub amplitude: T,
    /// Waves around the boundary; integer values close the seam.
    pub frequency: T,
    /// Boundary animation in radians per second.
    pub speed: T,
    /// Wave shape, exponent, rectification and phase; continuously interpolable.
    pub wave: Waveform<T>,
}
impl<T: Float> Default for ShaderClip<T> {
    fn default() -> Self {
        Self { center: Vector2::splat(T::HALF), radius: Vector2::splat(effect_value(0.45)), shape_mix: T::ZERO, roundness: effect_value(0.2), feather: T::ZERO, strength: T::ZERO, hollow: T::ZERO, amplitude: T::ZERO, frequency: effect_value(6.), speed: T::ZERO, wave: Default::default() }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for ShaderClip<T> {
    fn wgsl() -> ShaderStr { SOURCE.into() }
    fn effect_params(&self) -> ShaderParams {
        [effect_param(self.center.x, self.center.y, self.radius.x, self.radius.y),
         effect_param(self.shape_mix, self.roundness, self.feather, self.strength),
         effect_param(self.hollow, self.amplitude, self.frequency, self.speed), waveform_params(self.wave), GVec4::ZERO, GVec4::ZERO]
    }
    fn is_neutral(&self) -> bool { self.strength <= T::ZERO }
}

impl<T: Float> Lerp<T> for ShaderClip<T> {
    type Output = Self;
    fn lerp_unclamped(self, dest: Self, t: T) -> Self {
        Self {
            center: self.center + (dest.center - self.center) * t,
            radius: self.radius + (dest.radius - self.radius) * t,
            shape_mix: self.shape_mix + (dest.shape_mix - self.shape_mix) * t,
            roundness: self.roundness + (dest.roundness - self.roundness) * t,
            feather: self.feather + (dest.feather - self.feather) * t,
            strength: self.strength + (dest.strength - self.strength) * t,
            hollow: self.hollow + (dest.hollow - self.hollow) * t,
            amplitude: self.amplitude + (dest.amplitude - self.amplitude) * t,
            frequency: self.frequency + (dest.frequency - self.frequency) * t,
            speed: self.speed + (dest.speed - self.speed) * t,
            wave: self.wave.lerp_unclamped(dest.wave, t),
        }
    }
}
