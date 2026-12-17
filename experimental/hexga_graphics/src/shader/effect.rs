//! The built-in effects: [`ColorShift`], [`Fisheye`] and [`Pixelate`], or all of them in a [`ShaderEffect`].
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

fn fragment(in: Fragment) -> vec4<f32> {
    // The big pixel of the fragment, in pixels of the target, and the uv at its center.
    let size = max(param(1).yz, vec2<f32>(1.0));
    let position = in.clip_position.xy;
    let center = (floor(position / size) + 0.5) * size;
    let dx = dpdx(in.uv0);
    let dy = dpdy(in.uv0);
    let uv = in.uv0 + dx * (center.x - position.x) + dy * (center.y - position.y);

    var texture = vec4<f32>(0.0);
    if (size.x * size.y <= 1.0) {
        texture = sample_0(effect_fisheye(uv));
    } else {
        // The average of 4 by 4 pixels of the big pixel: a thin line isn't lost, or made as big as it.
        for (var i = 0; i < 4; i++) {
            for (var j = 0; j < 4; j++) {
                let offset = (vec2<f32>(f32(i), f32(j)) / 3.0 - 0.5) * (size - 1.0);
                texture += sample_0(effect_fisheye(uv + dx * offset.x + dy * offset.y));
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
pub struct ColorShift {
    /// Turns the hue on the color wheel: 120° makes red green, green blue, and blue red. `0`: unchanged.
    pub hue: Angle,
    /// `0`: gray, `1`: unchanged, more: more vivid.
    pub saturation: float,
    /// Mixed with white: `0` unchanged, `1` white.
    pub white: float,
    /// Mixed with black: `0` unchanged, `1` black.
    pub black: float,
    /// Mixed with the inverted color (`1 - color`), before the rest: `0` unchanged, `1` inverted, `0.5` gray.
    pub invert: float,
}
impl Default for ColorShift {
    /// Changes nothing.
    fn default() -> Self {
        Self { hue: Angle::ZERO, saturation: 1., white: 0., black: 0., invert: 0. }
    }
}

/// Seen through a lens: the part of the first texture inside a circle (an ellipse in uv) is magnified at its center, or shrunk.
///
/// Works on the uv of the texture: to bend a whole scene, draw it on a [`RenderTarget`], then its texture with the effect.
/// Its default value changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Fisheye {
    /// In the uv of the texture: `(0.5, 0.5)` is its center.
    pub center: Vec2,
    /// In the uv of the texture: what is outside doesn't move.
    pub radius: Vec2,
    /// `0`: unchanged. More: the center is magnified. Less (down to `-1`, excluded): it shrinks.
    pub strength: float,
}
impl Fisheye {
    /// At the center of the texture, as big as it.
    pub fn new(strength: float) -> Self {
        Self { strength, ..___() }
    }
}
impl Default for Fisheye {
    /// Changes nothing.
    fn default() -> Self {
        Self { center: Vec2::splat(0.5), radius: Vec2::splat(0.5), strength: 0. }
    }
}

/// Big pixels: each square of `size` pixels of the target (the window or a [`RenderTarget`]) has one color, the average of the
/// first texture inside it, whatever the size of what is drawn.
///
/// Works on the texture: to pixelate a whole scene, draw it on a [`RenderTarget`], then its texture with the effect.
/// Its default value (pixels of 1) changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Pixelate {
    /// In pixels of the target, at least 1.
    pub size: Vec2,
}
impl Pixelate {
    /// Square pixels.
    pub fn new(size: float) -> Self {
        Self { size: Vec2::splat(size) }
    }
}
impl Default for Pixelate {
    /// Changes nothing.
    fn default() -> Self {
        Self::new(1.)
    }
}

/// The built-in effects, done in one draw: [`Pixelate`] and [`Fisheye`] choose where the first texture is read, then [`ColorShift`]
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
pub struct ShaderEffect {
    pub color: ColorShift,
    pub fisheye: Fisheye,
    pub pixelate: Pixelate,
}

/// `None` when it changes nothing (its default value), or without gpu.
impl GetOptionalShader for ShaderEffect {
    fn shader(&self) -> Option<Shader> {
        match *self == Self::default() {
            true => None,
            false => effect_shader(),
        }
    }
    fn shader_params(&self) -> ShaderParams {
        let Self { color, fisheye, pixelate } = *self;
        let g = |value: float| value as Gfloat;
        [
            gvec4(g(color.hue.radian()), g(color.saturation), g(color.white), g(color.black)),
            gvec4(g(color.invert), g(pixelate.size.x), g(pixelate.size.y), g(fisheye.strength)),
            gvec4(g(fisheye.center.x), g(fisheye.center.y), g(fisheye.radius.x), g(fisheye.radius.y)),
            GVec4::ZERO,
        ]
    }
}

macro_rules! impl_effect {
    ($($effect:ident $field:ident),*) => {
        $(
            /// The effect alone.
            impl From<$effect> for ShaderEffect {
                fn from($field: $effect) -> Self {
                    Self { $field, ..___() }
                }
            }
            /// `None` when it changes nothing (its default value), or without gpu.
            impl GetOptionalShader for $effect {
                fn shader(&self) -> Option<Shader> {
                    ShaderEffect::from(*self).shader()
                }
                fn shader_params(&self) -> ShaderParams {
                    ShaderEffect::from(*self).shader_params()
                }
            }
        )*
        $(
            impl From<$effect> for ShaderState {
                fn from(effect: $effect) -> Self {
                    effect.shader_state()
                }
            }
        )*
    };
}
impl_effect!(ColorShift color, Fisheye fisheye, Pixelate pixelate);
impl From<ShaderEffect> for ShaderState {
    fn from(effect: ShaderEffect) -> Self {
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
        assert_eq!(ShaderEffect::default().shader(), None);
        assert_eq!(ColorShift::default().shader_state(), ShaderState { shader: None, params: ShaderEffect::default().shader_params() });
        // The parameters of each effect are in their place, the other ones keep their neutral value.
        let params = ShaderEffect::from(Pixelate::new(4.)).shader_params();
        assert_eq!(params[1], gvec4(0., 4., 4., 0.));
        assert_eq!(params[0], gvec4(0., 1., 0., 0.));
    }
}
