use super::*;

/// WGSL fragment source used by [`Voronoi`]. It expects the effect parameters and the shared effect helpers.
pub const VORONOI_WGSL: &str = "
// param(0): scale (cells over the height), speed, border (part of a cell), random color. param(1): border color.
// param(2).x: strength.
fn fragment(in: Fragment) -> vec4<f32> {
    let original = sample_0(in.uv0) * in.color;
    let scale = vec2<f32>(param(0).x * fx_aspect(), param(0).x);
    let p = in.uv0 * scale;
    let cell = floor(p);
    let t = time() * param(0).y;

    // The nearest point of the cells around, and the distance to the second nearest one.
    var nearest = p;
    var nearest_cell = cell;
    var first = 8.0;
    var second = 8.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let around = cell + vec2<f32>(f32(x), f32(y));
            let point = around + 0.5 + 0.4 * sin(t + 6.2831853 * fx_hash2(around));
            let distance = length(point - p);
            if (distance < first) {
                second = first;
                first = distance;
                nearest = point;
                nearest_cell = around;
            } else if (distance < second) {
                second = distance;
            }
        }
    }
    // Each cell has the color of the texture at its point, or a random one.
    let inside = sample_0(nearest / max(scale, vec2<f32>(0.0001))) * in.color;
    let fill = mix(inside.rgb, fx_rainbow(fx_hash(nearest_cell + 3.17)), clamp(param(0).w, 0.0, 1.0));
    let gap = second - first;
    let blur = fwidth(gap);
    let border = select(0.0, 1.0 - smoothstep(param(0).z - blur, param(0).z + blur, gap), param(0).z > 0.0) * param(1).a;
    let result = vec4<f32>(mix(fill, param(1).rgb, border), inside.a);
    return mix(original, result, clamp(param(2).x, 0.0, 1.0));
}";

/// Cells around random points that move (a Voronoi pattern): each one has the color of the first texture at its point (like a
/// stained glass, or crystals), or a random one, with borders.
///
/// It moves with the time. Its default value (a `strength` of 0) changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Voronoi<T: Float = GpuFloat> {
    /// The number of cells over the height of the texture.
    pub scale: T,
    /// How fast the points move: `0` still.
    pub speed: T,
    /// The width of the borders, as a part of a cell. `0`: none.
    pub border: T,
    /// The color of the borders. Its alpha is how much it covers.
    pub border_color: Rgba<T>,
    /// `0`: each cell has the color of the texture at its point, `1`: a random color.
    pub random_color: T,
    /// `0`: unchanged, `1`: cells.
    pub strength: T,
}
impl<T: Float> Default for Voronoi<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self {
            scale: T::TEN,
            speed: T::HALF,
            border: effect_value(0.05),
            border_color: Rgba::BLACK,
            random_color: T::ZERO,
            strength: T::ZERO,
        }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Voronoi<T> {
    fn wgsl() -> ShaderStr {
        VORONOI_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [
            effect_param(self.scale, self.speed, self.border, self.random_color),
            effect_color(self.border_color),
            effect_param(self.strength, T::ZERO, T::ZERO, T::ZERO),
            GVec4::ZERO,
            GVec4::ZERO,
            GVec4::ZERO,
        ]
    }
}
