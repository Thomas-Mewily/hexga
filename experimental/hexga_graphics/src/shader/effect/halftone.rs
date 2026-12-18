use super::*;

const HALFTONE_WGSL: &str = "
// param(0): size of a cell in pixels of the target, angle in radians, strength. param(1): paper.
// param(2): ink (its alpha mixes it with the color of the scene).
fn fragment(in: Fragment) -> vec4<f32> {
    let original = sample_0(in.uv0) * in.color;
    let size = max(param(0).x, 2.0);
    let c = cos(param(0).y);
    let s = sin(param(0).y);
    // The grid of the dots is turned by the angle.
    let position = in.clip_position.xy;
    let turned = vec2<f32>(c * position.x + s * position.y, c * position.y - s * position.x);
    let cell = floor(turned / size);
    let dx = dpdx(in.uv0);
    let dy = dpdy(in.uv0);
    // The dots of the cell and of the ones around: a big dot goes over its cell.
    var rgb = param(1).rgb;
    for (var i = 0; i < 9; i++) {
        let cell_center = (cell + vec2<f32>(f32(i % 3 - 1), f32(i / 3 - 1)) + 0.5) * size;
        let center = vec2<f32>(c * cell_center.x - s * cell_center.y, s * cell_center.x + c * cell_center.y);
        let color = sample_0(in.uv0 + dx * (center.x - position.x) + dy * (center.y - position.y)) * in.color;
        // The darker the cell, the bigger its dot: a black one covers it.
        let darkness = 1.0 - clamp(fx_luminance(fx_to_perceptual(color.rgb)), 0.0, 1.0);
        let radius = size * 0.7072 * sqrt(darkness);
        let coverage = clamp(radius - length(turned - cell_center) + 0.5, 0.0, 1.0) * color.a;
        rgb = mix(rgb, mix(color.rgb, param(2).rgb, param(2).a), coverage);
    }
    return mix(original, vec4<f32>(rgb, original.a), clamp(param(0).z, 0.0, 1.0));
}";

/// Dots on a paper, bigger where the first texture is darker, like a printed comic or newspaper.
///
/// Its default value (a `strength` of 0) changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Halftone<T: Float = GpuFloat> {
    /// The distance between two dots, in pixels of the target (the window or a [`RenderTarget`]), at least 2.
    pub size: T,
    /// How the grid of the dots is turned: 45° by default, like a print.
    pub angle: AngleOf<T>,
    /// The color between the dots.
    pub paper: Rgba<T>,
    /// The color of the dots. Its alpha mixes it with the color of the texture under the dot: `0` (the default) for colored dots.
    pub ink: Rgba<T>,
    /// `0`: unchanged, `1`: dots.
    pub strength: T,
}
impl<T: Float> Default for Halftone<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self {
            size: T::EIGHT,
            angle: AngleOf::from_degree(effect_value(45.)),
            paper: Rgba::WHITE,
            ink: Rgba::new(T::ZERO, T::ZERO, T::ZERO, T::ZERO),
            strength: T::ZERO,
        }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Halftone<T> {
    fn wgsl() -> ShaderStr {
        HALFTONE_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [effect_param(self.size, self.angle.radian(), self.strength, T::ZERO), effect_color(self.paper), effect_color(self.ink), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]
    }
}
