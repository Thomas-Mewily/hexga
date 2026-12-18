use super::*;

mod shader;
pub use shader::*;

mod effect;
pub use effect::*;

/// The number of `vec4` given to a [`Shader`] by each draw call.
pub const MAX_SHADER_PARAMS: usize = 4;
pub type ShaderParams = [GVec4; MAX_SHADER_PARAMS];

/// The language a [`Shader`] is written in.
///
/// Only [`Self::Wgsl`] is supported at the moment: it is the default one.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum ShaderLanguage {
    /// [WGSL](https://www.w3.org/TR/WGSL/): the shading language of WebGPU, the one of wgpu.
    #[default]
    Wgsl,
}

/// Questions on what has a [`ShaderLanguage`]: the language itself, a [`Shader`]...
pub trait ShaderLanguageExt: Has<ShaderLanguage> {
    fn shader_language(&self) -> ShaderLanguage {
        self.retrieve()
    }
    /// Written in WGSL.
    fn is_wgsl(&self) -> bool {
        self.shader_language() == ShaderLanguage::Wgsl
    }
}
impl<T: Has<ShaderLanguage> + ?Sized> ShaderLanguageExt for T {}

pub type ShaderResult<T = ()> = Result<T, ShaderError>;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShaderError {
    /// The source is wrong: where and why, on several lines.
    Compile(String),
    GpuNotInit,
}
impl std::fmt::Display for ShaderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Compile(message) => write!(f, "can't compile the shader: {message}"),
            Self::GpuNotInit => f.write_str("the gpu was not initialized"),
        }
    }
}
impl std::error::Error for ShaderError {}

/// The current shader; `None` uses [`Shader::default`].
///
/// Also what an effect gives (see [`IShaderEffect`]): `None` when it changes nothing.
pub trait GetOptionalShader {
    fn shader(&self) -> Option<Shader>;
    fn shader_params(&self) -> ShaderParams;
    /// The shader and its parameters, together.
    fn shader_state(&self) -> ShaderState {
        ShaderState { shader: self.shader(), params: self.shader_params() }
    }
}

/// A shader and the parameters of the draw calls: the value of the shader stack (see [`ShaderStackExtension`]).
///
/// Made from a [`Shader`], an `Option<Shader>`, or an effect (an [`IShaderEffect`]: [`ShaderEffect`], [`Vignette`], [`Bloom`]...).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShaderState {
    /// `None` uses [`Shader::default`].
    pub shader: Option<Shader>,
    /// `param(0)` to `param(3)` in the shader.
    pub params: ShaderParams,
}
impl GetOptionalShader for ShaderState {
    fn shader(&self) -> Option<Shader> {
        self.shader.clone_handle()
    }
    fn shader_params(&self) -> ShaderParams {
        self.params
    }
    fn shader_state(&self) -> ShaderState {
        self.clone()
    }
}
impl SetOptionalShader for ShaderState {
    fn set_shader(&mut self, shader: impl Into<Option<Shader>>) -> &mut Self {
        self.shader = shader.into();
        self
    }
    fn set_shader_params(&mut self, params: ShaderParams) -> &mut Self {
        self.params = params;
        self
    }
}
/// With all its parameters at zero.
impl From<Shader> for ShaderState {
    fn from(shader: Shader) -> Self {
        Some(shader).into()
    }
}
/// With all its parameters at zero.
impl From<Option<Shader>> for ShaderState {
    fn from(shader: Option<Shader>) -> Self {
        Self { shader, params: ___() }
    }
}

pub trait ShaderStackPush: Push<ShaderState> {
    /// A [`Shader`], an `Option<Shader>`, a [`ShaderState`] or an effect (see [`IShaderEffect`]).
    fn push_shader(&mut self, shader: impl Into<ShaderState>) -> Self::Output {
        Push::push(self, shader.into())
    }
}
impl<T> ShaderStackPush for T where T: Push<ShaderState> {}

pub trait ShaderStackDup: Dup<ShaderState> {
    fn dup_shader(&mut self) -> bool {
        self.dup()
    }
}
impl<T> ShaderStackDup for T where T: Dup<ShaderState> {}

pub trait ShaderStackPop: Pop<ShaderState> {
    /// The removed shader, `None` when the stack has only its first one.
    fn pop_shader(&mut self) -> Option<ShaderState> {
        Pop::pop(self)
    }
}
impl<T> ShaderStackPop for T where T: Pop<ShaderState> {}

/// The stack of the shader and of its parameters (see [`SetOptionalShader`]).
pub trait ShaderStackExtension: ShaderStackPush + ShaderStackDup + ShaderStackPop {}
impl<T> ShaderStackExtension for T where T: ShaderStackPush + ShaderStackDup + ShaderStackPop {}
pub trait SetOptionalShader {
    fn set_shader(&mut self, shader: impl Into<Option<Shader>>) -> &mut Self;
    /// `param(0)` to `param(3)` in the shader.
    fn set_shader_params(&mut self, params: ShaderParams) -> &mut Self;

    /// Draws the next draws with an effect (see [`IShaderEffect`]: [`Vignette`], [`Bloom`]...), a [`Shader`] or a [`ShaderState`]:
    /// the shader and its parameters.
    ///
    /// One shader draws at a time: [`ShaderEffect`] does [`ColorShift`], [`Fisheye`], [`Pixelate`] and [`Blur`] together, and the
    /// other effects follow each other through [`RenderTarget`]s.
    ///
    /// ```ignore
    /// Draw.set_effects(Vignette { strength: 0.8, ..___() });
    /// DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&scene)).draw();
    /// ```
    fn set_effects(&mut self, effects: impl Into<ShaderState>) -> &mut Self {
        let state = effects.into();
        self.set_shader(state.shader).set_shader_params(state.params)
    }
}
impl<F: Float> GetOptionalShader for DrawParam<F> {
    fn shader(&self) -> Option<Shader> {
        self.shader.clone_handle()
    }
    fn shader_params(&self) -> ShaderParams {
        self.shader_params
    }
}
impl<F: Float> SetOptionalShader for DrawParam<F> {
    fn set_shader(&mut self, shader: impl Into<Option<Shader>>) -> &mut Self {
        self.shader = shader.into();
        self
    }
    fn set_shader_params(&mut self, params: ShaderParams) -> &mut Self {
        self.shader_params = params;
        self
    }
}

/// Where the draw calls are drawn; `None` is the window.
pub trait GetRenderTarget {
    fn render_target(&self) -> Option<RenderTarget>;
}
pub trait SetRenderTarget {
    /// Draws on the target, or on the window with `None`. The viewport and the scissor then cover all of it.
    ///
    /// A target keeps what was drawn on it until [`ClearRenderTarget::clear_target`].
    fn set_render_target(&mut self, target: impl Into<Option<RenderTarget>>) -> &mut Self;
}
pub trait ClearRenderTarget {
    /// Fills the current target (or the window) with the color, and resets its depth.
    fn clear_target(&mut self, color: Color) -> &mut Self;
}
impl<F: Float> GetRenderTarget for DrawParam<F> {
    fn render_target(&self) -> Option<RenderTarget> {
        self.target.clone_handle()
    }
}
/// Only changes the target: the size of the window isn't known here.
impl<F: Float> SetRenderTarget for DrawParam<F> {
    fn set_render_target(&mut self, target: impl Into<Option<RenderTarget>>) -> &mut Self {
        self.target = target.into();
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "serde")]
    #[test]
    fn the_language_is_serialized_in_snake_case() {
        use hexga::encoding::prelude::*;
        assert_eq!(ShaderLanguage::Wgsl.to_ron().unwrap(), "wgsl");
        assert_eq!(ShaderLanguage::from_ron("wgsl").unwrap(), ShaderLanguage::Wgsl);
    }
}
