//! The built-in effects: [`ColorShift`], [`Fisheye`], [`Pixelate`] and [`Blur`], or all of them in a [`ShaderEffect`].
//!
//! They are made of values, not of options: an effect with its default value changes nothing, and gives no shader
//! ([`GetOptionalShader::shader`] is `None`), so it doesn't split the draw calls either. One shader does them all: they can be
//! combined, in one draw.
//!
//! ```ignore
//! // Only the colors.
//! Draw.push_shader(ColorShift { hue: 120.degree(), ..___() });
//! // The texture of a scene drawn on a render target, seen through a lens, with big pixels.
//! let effect = ShaderEffect { fisheye: Fisheye::new(0.6), pixelate: Pixelate::new(6.), ..___() };
//! ```

use super::*;
use std::cell::RefCell;

/// The source of the built-in effects. Every effect does nothing with its default parameters.
const EFFECT_WGSL: &str = "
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

/// The shader of the effects, compiled once for each thread. `None` without gpu.
fn effect_shader() -> Option<Shader> {
    thread_local! {
        static SHADER: RefCell<Option<Shader>> = const { RefCell::new(None) };
    }
    SHADER.with_borrow_mut(|shader| {
        if shader.is_none() {
            *shader = Shader::wgsl(EFFECT_WGSL).ok();
        }
        shader.clone()
    })
}

/// Changes the colors (not a multiplication, like the color of the vertices): the hue, the saturation, more white, more black,
/// inverted. Done in this order, after the texture is multiplied by the color of the vertices.
///
/// Its default value changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ColorShift<T: Float = GpuFloat> {
    /// Turns the hue on the color wheel: 120° makes red green, green blue, and blue red. `0`: unchanged.
    pub hue: AngleOf<T>,
    /// `0`: gray, `1`: unchanged, more: more vivid.
    pub saturation: T,
    /// Mixed with white: `0` unchanged, `1` white.
    pub white: T,
    /// Mixed with black: `0` unchanged, `1` black.
    pub black: T,
    /// Mixed with the inverted color (`1 - color`), before the rest: `0` unchanged, `1` inverted, `0.5` gray.
    pub invert: T,
}
impl<T: Float> Default for ColorShift<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { hue: AngleOf::ZERO, saturation: T::ONE, white: T::ZERO, black: T::ZERO, invert: T::ZERO }
    }
}

/// Seen through a lens: the part of the first texture inside a circle (an ellipse in uv) is magnified at its center, or shrunk.
///
/// Works on the uv of the texture: to bend a whole scene, draw it on a [`RenderTarget`], then its texture with the effect.
/// Its default value changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Fisheye<T: Float = GpuFloat> {
    /// In the uv of the texture: `(0.5, 0.5)` is its center.
    pub center: Vector2<T>,
    /// In the uv of the texture: what is outside doesn't move.
    pub radius: Vector2<T>,
    /// `0`: unchanged. More: the center is magnified. Less (down to `-1`, excluded): it shrinks.
    pub strength: T,
}
impl<T: Float> Fisheye<T> {
    /// At the center of the texture, as big as it.
    pub fn new(strength: T) -> Self {
        Self { strength, ..___() }
    }
}
impl<T: Float> Default for Fisheye<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self { center: Vector2::splat(T::HALF), radius: Vector2::splat(T::HALF), strength: T::ZERO }
    }
}

/// Big pixels: each square of `size` pixels of the target (the window or a [`RenderTarget`]) has one color, the average of the
/// first texture inside it, whatever the size of what is drawn.
///
/// Works on the texture: to pixelate a whole scene, draw it on a [`RenderTarget`], then its texture with the effect.
/// Its default value (pixels of 1) changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Pixelate<T: Float = GpuFloat> {
    /// In pixels of the target, at least 1.
    pub size: Vector2<T>,
}
impl<T: Float> Pixelate<T> {
    /// Square pixels.
    pub fn new(size: T) -> Self {
        Self { size: Vector2::splat(size) }
    }
}
impl<T: Float> Default for Pixelate<T> {
    /// Changes nothing.
    fn default() -> Self {
        Self::new(T::ONE)
    }
}

/// A 121-sample Gaussian blur of the first texture. `radius` is a normalized strength, clamped to `0..=1`.
/// At `1`, the kernel radius is 3% of the first texture's shorter side, so it scales with the displayed scene.
/// `0` leaves the texture unchanged. The Gaussian standard deviation is half the radius.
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

/// The built-in effects, done in one draw: [`Pixelate`], [`Fisheye`] and [`Blur`] choose how the first texture is read, then [`ColorShift`]
/// changes the color.
///
/// It is a [`GetOptionalShader`]: its default value changes nothing, so it has no shader (it is drawn with [`Shader::default`]).
/// Each effect alone is one too, and converts to a [`ShaderState`] for the shader stack (see [`ShaderStackExtension`]).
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

/// `None` when it changes nothing (its default value), or without gpu.
impl<T: Float + CastInto<GpuFloat>> GetOptionalShader for ShaderEffect<T> {
    fn shader(&self) -> Option<Shader> {
        match *self == Self::default() {
            true => None,
            false => effect_shader(),
        }
    }
    fn shader_params(&self) -> ShaderParams {
        let Self { color, fisheye, pixelate, blur } = *self;
        [
            gvec4(color.hue.radian().cast_into(), color.saturation.cast_into(), color.white.cast_into(), color.black.cast_into()),
            gvec4(color.invert.cast_into(), pixelate.size.x.cast_into(), pixelate.size.y.cast_into(), fisheye.strength.cast_into()),
            gvec4(fisheye.center.x.cast_into(), fisheye.center.y.cast_into(), fisheye.radius.x.cast_into(), fisheye.radius.y.cast_into()),
            gvec4(blur.radius.cast_into(), 0., 0., 0.),
        ]
    }
}

macro_rules! impl_effect {
    ($($effect:ident $field:ident),*) => {
        $(
            /// The effect alone.
            impl<T: Float> From<$effect<T>> for ShaderEffect<T> {
                fn from($field: $effect<T>) -> Self {
                    Self { $field, ..___() }
                }
            }
            /// `None` when it changes nothing (its default value), or without gpu.
            impl<T: Float + CastInto<GpuFloat>> GetOptionalShader for $effect<T> {
                fn shader(&self) -> Option<Shader> {
                    ShaderEffect::from(*self).shader()
                }
                fn shader_params(&self) -> ShaderParams {
                    ShaderEffect::from(*self).shader_params()
                }
            }
        )*
        $(
            impl<T: Float + CastInto<GpuFloat>> From<$effect<T>> for ShaderState {
                fn from(effect: $effect<T>) -> Self {
                    effect.shader_state()
                }
            }
        )*
    };
}
impl_effect!(ColorShift color, Fisheye fisheye, Pixelate pixelate, Blur blur);
impl<T: Float + CastInto<GpuFloat>> From<ShaderEffect<T>> for ShaderState {
    fn from(effect: ShaderEffect<T>) -> Self {
        effect.shader_state()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_effects_compile() {
        assert!(Shader::compile(ShaderLanguage::Wgsl, EFFECT_WGSL).is_ok());
    }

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
