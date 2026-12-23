use super::*;

const WIREFRAME_WGSL: &str = "
// param(0): color. param(1): thickness in pixels of the target, fill.
// The barycentric coordinates of the triangle are `in.uv3.x`, `in.uv3.y` and `in.uv2.x`: 1 at a corner, 0 on the opposite edge.
fn fragment(in: Fragment) -> vec4<f32> {
    let face = sample_0(in.uv0) * in.color;
    let barycentric = vec3<f32>(in.uv3.x, in.uv3.y, in.uv2.x);
    let distance = barycentric / max(fwidth(barycentric), vec3<f32>(0.000001));
    let nearest = min(distance.x, min(distance.y, distance.z));
    let half_thickness = param(1).x * 0.5;
    let line = (1.0 - smoothstep(half_thickness - 0.5, half_thickness + 0.5, nearest)) * param(0).a;
    // The line over the face.
    let face_alpha = face.a * clamp(param(1).y, 0.0, 1.0);
    let alpha = line + face_alpha * (1.0 - line);
    // Nothing is drawn: not even the depth, so the lines behind stay visible through the faces without fill.
    if alpha < 0.002 {
        discard;
    }
    let rgb = (param(0).rgb * line + face.rgb * face_alpha * (1.0 - line)) / max(alpha, 0.0001);
    return vec4<f32>(rgb, alpha);
}";

/// Draws the edges of the triangles: a wireframe, of 2D or 3D shapes.
///
/// It needs the barycentric coordinates of each triangle, in the uv of the textures 2 and 3 (`uv3.x`, `uv3.y` and `uv2.x`): use the
/// `DrawWireframe` of the engine, which gives them, and hides the edges between two triangles in the same plane (the inside of a
/// polygon). It always changes something: it has a shader even with its default value.
///
/// What isn't drawn of a face (without [`Self::fill`]) doesn't hide anything: all the edges are seen, the ones behind too.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Wireframe<T: Float = GpuFloat> {
    /// The color of the lines. Its alpha is how much they cover.
    pub color: Rgba<T>,
    /// The width of the lines, in pixels of the target (the window or a [`RenderTarget`]), whatever the distance.
    pub thickness: T,
    /// How much of the faces is drawn under the lines (their texture and color): `0` only the lines, `1` the whole faces.
    pub fill: T,
    /// How much of the lines hidden by a face (or by what was drawn before) is drawn: `0` they are hidden, `1` like the other
    /// ones. They never hide what is drawn after them.
    ///
    /// Only with `DrawWireframe`, which draws them in another pass: the shader alone draws what the depth test lets it.
    #[cfg_attr(feature = "serde", serde(default))]
    pub hidden: T,
}
impl<T: Float> Default for Wireframe<T> {
    /// White lines of 1.5 pixels, without the faces, and without the lines hidden by something else.
    fn default() -> Self {
        Self { color: Rgba::WHITE, thickness: effect_value(1.5), fill: T::ZERO, hidden: T::ZERO }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Wireframe<T> {
    fn wgsl() -> ShaderStr {
        WIREFRAME_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [effect_color(self.color), effect_param(self.thickness, self.fill, T::ZERO, T::ZERO), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]
    }
    /// Never: the lines are drawn even with the default value.
    fn is_neutral(&self) -> bool {
        false
    }
}
