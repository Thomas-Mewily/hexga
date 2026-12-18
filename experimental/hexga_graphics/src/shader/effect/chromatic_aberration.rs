use super::*;

const CHROMATIC_ABERRATION_WGSL: &str = "
// param(0): center (x, y) in uv, strength.
fn fragment(in: Fragment) -> vec4<f32> {
    let center = param(0).xy;
    let delta = in.uv0 - center;
    let red = sample_0(center + delta * (1.0 + param(0).z));
    let green = sample_0(in.uv0);
    let blue = sample_0(center + delta * (1.0 - param(0).z));
    return vec4<f32>(red.r, green.g, blue.b, (red.a + green.a + blue.a) / 3.0) * in.color;
}";

/// The red, the green and the blue of the first texture are a bit apart, more on its edges: like a cheap lens, or a hit in a game.
///
/// Its default value (a `strength` of 0) changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ChromaticAberration<T: Float = GpuFloat> {
    /// What doesn't move, in the uv of the texture: `(0.5, 0.5)` is its center.
    pub center: Vector2<T>,
    /// The red is read further from the center, and the blue closer, by this part of their distance to it. `0.01` is subtle,
    /// `0.05` strong. Negative: the other way.
    pub strength: T,
}
impl<T: Float> Default for ChromaticAberration<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { center: Vector2::splat(T::HALF), strength: T::ZERO }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for ChromaticAberration<T> {
    fn wgsl() -> ShaderStr {
        CHROMATIC_ABERRATION_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [effect_param(self.center.x, self.center.y, self.strength, T::ZERO), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]
    }
}
