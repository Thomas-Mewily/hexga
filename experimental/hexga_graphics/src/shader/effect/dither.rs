use super::*;

const DITHER_WGSL: &str = "
// param(0): levels, size of a dot in pixels of the target, gray.
fn fragment(in: Fragment) -> vec4<f32> {
    let color = sample_0(in.uv0) * in.color;
    // A 4 by 4 Bayer matrix: each dot of a square has its own threshold.
    var bayer = array<f32, 16>(0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
    let cell = vec2<u32>(floor(in.clip_position.xy / max(param(0).y, 1.0))) % vec2<u32>(4u);
    let threshold = (bayer[cell.y * 4u + cell.x] + 0.5) / 16.0 - 0.5;

    let perceptual = fx_to_perceptual(color.rgb);
    let rgb = mix(perceptual, vec3<f32>(fx_luminance(perceptual)), clamp(param(0).z, 0.0, 1.0));
    let steps = max(param(0).x - 1.0, 1.0);
    let dithered = clamp(floor(rgb * steps + 0.5 + threshold) / steps, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(select(color.rgb, fx_to_linear(dithered), param(0).x >= 2.0), color.a);
}";

/// Fewer colors, mixed by a pattern of dots (an ordered dithering): each channel of the first texture has only `levels` values,
/// and a color between two of them is made of dots of both, like an old screen or a printer.
///
/// Its default value (0 levels) changes nothing. Without the dots: [`Posterize`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Dither<T: Float = GpuFloat> {
    /// The values of each channel, from black to full. `2`: each one is on or off. Below `2`: unchanged.
    pub levels: T,
    /// The size of a dot, in pixels of the target (the window or a [`RenderTarget`]), at least 1.
    pub size: T,
    /// `0`: the colors, `1`: the gray levels only (black and white with 2 levels).
    pub gray: T,
}
impl<T: Float> Default for Dither<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { levels: T::ZERO, size: T::ONE, gray: T::ZERO }
    }
}
impl<T: Float + CastInto<GpuFloat>> IShaderEffect for Dither<T> {
    fn wgsl() -> ShaderStr {
        DITHER_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        [effect_param(self.levels, self.size, self.gray, T::ZERO), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]
    }
    fn is_neutral(&self) -> bool {
        self.levels < T::TWO
    }
}
