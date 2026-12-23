use super::*;
use std::{cell::RefCell, collections::HashMap};

/// The helpers of every effect, after its source (see [`IShaderEffect::wgsl`]).
const EFFECT_BASE_WGSL: &str = include_str!("effect_base.wgsl");

/// A shader effect: a WGSL source, and the [`ShaderParams`] given by its value.
///
/// Each effect is a [`GetOptionalShader`] (`None` when it [changes nothing](Self::is_neutral), or without gpu) and converts to a
/// [`ShaderState`], for the shader stack (see [`ShaderStackExtension`]). Its shader is compiled once for each thread, the first time
/// it is used.
///
/// ```ignore
/// /// Shows only the red of the first texture.
/// #[derive(Clone, Copy, Debug, Default, PartialEq)]
/// struct Red { strength: f32 }
/// impl IShaderEffect for Red {
///     fn wgsl() -> ShaderStr {
///         "fn fragment(in: Fragment) -> vec4<f32> {
///             let color = sample_0(in.uv0) * in.color;
///             return mix(color, vec4<f32>(color.r, 0.0, 0.0, color.a), param(0).x);
///         }"
///         .into()
///     }
///     fn effect_params(&self) -> ShaderParams {
///         [gvec4(self.strength, 0., 0., 0.), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO]
///     }
/// }
/// ```
pub trait IShaderEffect: PartialEq + Default {
    /// The source of the effect, in WGSL: it defines `fragment`, and can use what the source of a [`Shader`] can use, and the
    /// helpers of the effects (prefixed by `fx_`, see `effect_base.wgsl`):
    /// - `fx_texture_size()`: the size of the first texture in pixels, and `fx_texel()`: one of its pixels, in its uv.
    /// - `fx_aspect()`: the width over the height of the first texture.
    /// - `fx_luminance(rgb)`, `fx_to_perceptual(rgb)` and `fx_to_linear(rgb)`: the colors of a shader are linear.
    /// - `fx_hash(p)`, `fx_hash2(p)`: pseudo random values from 0 to 1, and `fx_noise(p)`: a smooth one. `fx_crumple(p)`: the bends of
    ///   a crumpled foil, a noise from about -0.5 to 0.5.
    /// - `fx_star(p, radius)`: the light of a star of 4 rays, `p` from its center in pixels, and `fx_stars(uv, ...)`: twinkling ones
    ///   (see [`Stars`]).
    /// - `fx_rainbow(t)`: a color of the rainbow, `fx_vogel(i, count)`: points spread on a disk of radius 1.
    /// - `fx_edge(uv, spacing)`: how much the first texture changes around `uv` (0 when it is flat).
    ///
    /// The effects of the same source share their shader.
    fn wgsl() -> ShaderStr;

    /// `param(0)` to `param(5)` in [`Self::wgsl`].
    fn effect_params(&self) -> ShaderParams;

    /// Passes for an effect stack. The default is one pass; blur uses separable horizontal and vertical passes.
    fn effect_passes(&self) -> Vec<ShaderState> {
        vec![self.shader_state()]
    }

    /// When it changes nothing, it has no shader. By default, when it is its default value.
    fn is_neutral(&self) -> bool {
        *self == Self::default()
    }
}

/// `None` when it changes nothing ([`IShaderEffect::is_neutral`]), or without gpu.
impl<E: IShaderEffect> GetOptionalShader for E {
    fn shader(&self) -> Option<Shader> {
        match self.is_neutral() {
            true => None,
            false => effect_shader(E::wgsl()),
        }
    }
    fn shader_params(&self) -> ShaderParams {
        self.effect_params()
    }
}

/// The shader of the effect and its parameters.
impl<E: IShaderEffect> From<E> for ShaderState {
    fn from(effect: E) -> Self {
        effect.shader_state()
    }
}

/// The whole source of an effect: its own, then the helpers of the effects.
pub(super) fn effect_source(wgsl: &str) -> String {
    [wgsl, "\n", EFFECT_BASE_WGSL].concat()
}

/// The shader of an effect, compiled once for each thread. `None` without gpu (tried again the next time), or when the source
/// is wrong (a bug: each effect is tested).
fn effect_shader(wgsl: ShaderStr) -> Option<Shader> {
    thread_local! {
        static SHADERS: RefCell<HashMap<ShaderStr, Option<Shader>>> = RefCell::new(HashMap::new());
    }
    SHADERS.with_borrow_mut(|shaders| {
        if let Some(shader) = shaders.get(&wgsl) {
            return shader.clone_handle();
        }
        let shader = match Shader::wgsl(effect_source(&wgsl)) {
            Ok(shader) => Some(shader),
            Err(ShaderError::GpuNotInit) => return None,
            Err(_) => None,
        };
        shaders.insert(wgsl, shader.clone_handle());
        shader
    })
}

/// Converts an effect or an explicit shader into the passes of an effect stack.
pub trait IntoEffectPasses {
    fn into_effect_passes(self) -> Vec<ShaderState>;
}
impl<E: IShaderEffect> IntoEffectPasses for E {
    fn into_effect_passes(self) -> Vec<ShaderState> { self.effect_passes() }
}
impl IntoEffectPasses for ShaderState {
    fn into_effect_passes(self) -> Vec<ShaderState> { vec![self] }
}
impl IntoEffectPasses for Shader {
    fn into_effect_passes(self) -> Vec<ShaderState> { vec![self.into()] }
}
impl IntoEffectPasses for Option<Shader> {
    fn into_effect_passes(self) -> Vec<ShaderState> { vec![self.into()] }
}
