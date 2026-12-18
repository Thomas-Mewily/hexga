//! [`ColorShift`], [`Fisheye`], [`Pixelate`] and [`Blur`] together, in one shader: a [`ShaderEffect`].
//!
//! ```ignore
//! // The texture of a scene drawn on a render target, seen through a lens, with big pixels.
//! let effect = ShaderEffect { fisheye: Fisheye::new(0.6), pixelate: Pixelate::new(6.), ..___() };
//! ```

use super::*;

/// The source of [`ShaderEffect`], and of each of its effects alone. Every effect does nothing with its default parameters.
const SHADER_EFFECT_WGSL: &str = "
// param(0): hue in radians, saturation, white, black.
// param(1): invert, size of the big pixels (x, y) in pixels of the target, fisheye strength.
// param(2): fisheye center (x, y) and radius (x, y), in the uv of the first texture.
// param(3): normalized blur strength (0..=1).

// Inside the radius, reads closer to the center (a bulge) or further (a pinch). The edge doesn't move.
fn effect_fisheye(uv: vec2<f32>) -> vec2<f32> {
    let center = param(2).xy;
    let radius = max(param(2).zw, vec2<f32>(0.000001));
    let delta = uv - center;
    let distance = length(delta / radius);
    let scale = select(1.0, pow(max(distance, 0.000001), param(1).w), distance < 1.0);
    return center + delta * scale;
}

fn effect_color(color: vec3<f32>) -> vec3<f32> {
    let p = param(0);
    var rgb = mix(color, 1.0 - color, param(1).x);
    // The hue turns around the gray axis.
    let axis = vec3<f32>(0.57735027);
    let c = cos(p.x);
    rgb = rgb * c + cross(axis, rgb) * sin(p.x) + axis * dot(axis, rgb) * (1.0 - c);
    let gray = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    rgb = mix(vec3<f32>(gray), rgb, p.y);
    rgb = mix(rgb, vec3<f32>(1.0), p.z);
    return mix(rgb, vec3<f32>(0.0), p.w);
}

fn effect_sample(uv: vec2<f32>) -> vec4<f32> {
    let radius = clamp(param(3).x, 0.0, 1.0);
    if (radius <= 0.0) {
        return sample_0(effect_fisheye(uv));
    }
    // Sample the whole diameter densely: widely spaced taps look like repeated pixels.
    let texture_size = vec2<f32>(textureDimensions(texture_0));
    let texel = (radius * 0.03 * min(texture_size.x, texture_size.y) / 5.0) / texture_size;
    let rect_size = max(draw_uniform.uv_rects[0].zw, vec2<f32>(0.000001));
    let step = texel / rect_size;
    var sum = vec4<f32>(0.0);
    var total_weight = 0.0;
    for (var y = -5; y <= 5; y++) {
        for (var x = -5; x <= 5; x++) {
            let offset = vec2<f32>(f32(x), f32(y));
            let weight = exp(-2.0 * dot(offset, offset) / 25.0);
            sum += sample_0(effect_fisheye(uv + offset * step)) * weight;
            total_weight += weight;
        }
    }
    return sum / total_weight;
}

fn fragment(in: Fragment) -> vec4<f32> {
    // The big pixel of the fragment, in pixels of the target, and the uv at its center.
    let size = max(param(1).yz, vec2<f32>(1.0));
    let position = in.clip_position.xy;
    let center = (floor(position / size) + 0.5) * size;
    let dx = dpdx(in.uv0);
    let dy = dpdy(in.uv0);
    let uv = in.uv0 + dx * (center.x - position.x) + dy * (center.y - position.y);

    var texture = vec4<f32>(0.0);
    if (size.x * size.y <= 1.0 || param(3).x > 0.0) {
        texture = effect_sample(uv);
    } else {
        // The average of 4 by 4 pixels of the big pixel: a thin line isn't lost, or made as big as it.
        for (var i = 0; i < 4; i++) {
            for (var j = 0; j < 4; j++) {
                let offset = (vec2<f32>(f32(i), f32(j)) / 3.0 - 0.5) * (size - 1.0);
                texture += effect_sample(uv + dx * offset.x + dy * offset.y);
            }
        }
        texture /= 16.0;
    }
    let color = texture * in.color;
    return vec4<f32>(effect_color(color.rgb), color.a);
}
";

/// The first effects, done in one draw: [`Pixelate`], [`Fisheye`] and [`Blur`] choose how the first texture is read, then
/// [`ColorShift`] changes the color.
///
/// It is an [`IShaderEffect`]: its default value changes nothing, so it has no shader (it is drawn with [`Shader::default`]).
/// Each of its effects alone is one too, with the same shader.
///
/// ```ignore
/// let effect = ShaderEffect { color: ColorShift { invert: 1., ..___() }, pixelate: Pixelate::new(8.), ..___() };
/// Draw.with_shader(effect.shader(), effect.shader_params(), |pen| pen.quad(quad));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ShaderEffect<T: Float = GpuFloat> {
    pub color: ColorShift<T>,
    pub fisheye: Fisheye<T>,
    pub pixelate: Pixelate<T>,
    pub blur: Blur<T>,
}

impl<T: Float + CastInto<GpuFloat>> IShaderEffect for ShaderEffect<T> {
    fn wgsl() -> ShaderStr {
        SHADER_EFFECT_WGSL.into()
    }

    fn effect_params(&self) -> ShaderParams {
        let Self { color, fisheye, pixelate, blur } = *self;
        [
            effect_param(color.hue.radian(), color.saturation, color.white, color.black),
            effect_param(color.invert, pixelate.size.x, pixelate.size.y, fisheye.strength),
            effect_param(fisheye.center.x, fisheye.center.y, fisheye.radius.x, fisheye.radius.y),
            effect_param(blur.radius, T::ZERO, T::ZERO, T::ZERO),
            GVec4::ZERO,
            GVec4::ZERO,
        ]
    }
}

macro_rules! impl_shader_effect_part {
    ($($effect:ident $field:ident),*) => {
        $(
            /// The effect alone.
            impl<T: Float> From<$effect<T>> for ShaderEffect<T> {
                fn from($field: $effect<T>) -> Self {
                    Self { $field, ..___() }
                }
            }
            /// The shader of [`ShaderEffect`], with the other effects at their default value.
            impl<T: Float + CastInto<GpuFloat>> IShaderEffect for $effect<T> {
                fn wgsl() -> ShaderStr {
                    SHADER_EFFECT_WGSL.into()
                }

                fn effect_params(&self) -> ShaderParams {
                    ShaderEffect::from(*self).effect_params()
                }
            }
        )*
    };
}
impl_shader_effect_part!(ColorShift color, Fisheye fisheye, Pixelate pixelate, Blur blur);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_effect_has_no_shader() {
        assert_eq!(ShaderEffect::<GpuFloat>::default().shader(), None);
        assert_eq!(ColorShift::<GpuFloat>::default().shader_state(), ShaderState { shader: None, params: ShaderEffect::<GpuFloat>::default().shader_params() });
        // The parameters of each effect are in their place, the other ones keep their neutral value.
        let params = ShaderEffect::from(Pixelate::new(4.)).shader_params();
        assert_eq!(params[1], gvec4(0., 4., 4., 0.));
        assert_eq!(params[0], gvec4(0., 1., 0., 0.));
    }

    #[test]
    fn effects_accept_f64_values() {
        let effect = ShaderEffect::<f64> { blur: Blur::new(2.5), ..Default::default() };
        assert_eq!(effect.shader_params()[3].x, 2.5);
        assert_eq!(ShaderEffect::<f64>::default().shader(), None);
    }
}
