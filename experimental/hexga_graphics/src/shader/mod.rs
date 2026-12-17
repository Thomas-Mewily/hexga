use super::*;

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

/// Computes the color of each pixel of a draw call, from its textures, its vertices and its parameters.
///
/// The source is written in a [`ShaderLanguage`]: [`ShaderLanguage::Wgsl`], which is the default one, and the only one for now
/// (see [`Self::wgsl`], and [`Self::from_source`] to tell it). It defines `fragment`, and can use:
/// - `in.color`, and the uv of each texture: `in.uv0`, `in.uv1`, `in.uv2`, `in.uv3`.
/// - `sample_0(uv)`, `sample_1(uv)`, `sample_2(uv)`, `sample_3(uv)`: the textures. A missing one is white. The uv is the one of
///   the texture (`0, 0` is its top left pixel, `1, 1` the bottom right one), whatever its place in its gpu texture, and what is
///   outside of it follows the address of its sampler (repeat, mirror...): use them, not a direct read of `texture_0`...
/// - `param(0)` to `param(3)`: the [`ShaderParams`].
///
/// ```ignore
/// // Mixes two textures.
/// let mix = Shader::wgsl("
///     fn fragment(in: Fragment) -> vec4<f32> {
///         return mix(sample_0(in.uv0), sample_1(in.uv1), param(0).x) * in.color;
///     }
/// ")?;
/// ```
///
/// Serialized as its source: it is compiled in the default language (WGSL) when deserialized, so it fails if the source is wrong, or
/// before the gpu is ready.
///
/// Cheap to clone: it only holds handles. Create it once: two shaders are equal only when one is a clone of the other.
#[derive(Debug, Clone)]
pub struct Shader {
    pub lib_wgpu: wgpu::ShaderModule,
    language: ShaderLanguage,
    source: Arc<str>,
}
impl PartialEq for Shader {
    fn eq(&self, other: &Self) -> bool {
        self.lib_wgpu == other.lib_wgpu
    }
}
impl Eq for Shader {}
impl std::hash::Hash for Shader {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.lib_wgpu.hash(state);
    }
}
impl CloneHandle for Shader {}

impl Shader {
    /// The shader of the draw calls without one, in WGSL.
    const DEFAULT_WGSL: &str = "fn fragment(in: Fragment) -> vec4<f32> { return sample_0(in.uv0) * in.color; }";

    /// A shader written in the default language: [`ShaderLanguage::Wgsl`]. See [`Self::wgsl`].
    pub fn new(source: impl Into<Arc<str>>) -> ShaderResult<Self> {
        Self::from_source(ShaderLanguage::default(), source)
    }

    /// A shader written in WGSL ([`ShaderLanguage::Wgsl`]).
    pub fn wgsl(source: impl Into<Arc<str>>) -> ShaderResult<Self> {
        Self::from_source(ShaderLanguage::Wgsl, source)
    }

    /// A shader written in this language.
    pub fn from_source(language: ShaderLanguage, source: impl Into<Arc<str>>) -> ShaderResult<Self> {
        let source = source.into();
        let module = Self::compile(language, &source)?;
        if Gpu::is_not_init() {
            return Err(ShaderError::GpuNotInit);
        }
        Ok(Self {
            lib_wgpu: Gpu.device().create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("shader"), source: module }),
            language,
            source,
        })
    }

    /// The source given to [`Self::from_source`], in its [language](ShaderLanguageExt::shader_language).
    pub fn source(&self) -> &str {
        &self.source
    }

    /// What the gpu is given for the whole shader: the source, then the code that is common to all the shaders, in the same
    /// language. Checked here, because wgpu panics on an invalid one.
    fn compile(language: ShaderLanguage, source: &str) -> ShaderResult<wgpu::ShaderSource<'static>> {
        match language {
            ShaderLanguage::Wgsl => Self::compile_wgsl(source).map(|wgsl| wgpu::ShaderSource::Wgsl(wgsl.into())),
        }
    }

    fn compile_wgsl(source: &str) -> ShaderResult<String> {
        use wgpu::naga::{front::wgsl, valid};

        // The source is first: the lines of the errors are its own.
        let wgsl = [source, "\n", include_str!("shader_base.wgsl")].concat();
        let module = wgsl::parse_str(&wgsl).map_err(|err| ShaderError::Compile(err.emit_to_string(&wgsl)))?;
        valid::Validator::new(valid::ValidationFlags::all(), valid::Capabilities::empty())
            .validate(&module)
            .map_err(|err| ShaderError::Compile(err.emit_to_string(&wgsl)))?;
        Ok(wgsl)
    }
}

/// The language it was written in: [`ShaderLanguage::Wgsl`].
impl Has<ShaderLanguage> for Shader {
    fn retrieve(&self) -> ShaderLanguage {
        self.language
    }
}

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

#[cfg(feature = "serde")]
impl serde::Serialize for Shader {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.source)
    }
}
#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Shader {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let source = <String as serde::Deserialize>::deserialize(deserializer)?;
        Self::new(source).map_err(serde::de::Error::custom)
    }
}

/// The shader of the draw calls without one: the first texture, multiplied by the color.
impl Default for Shader {
    fn default() -> Self {
        Self::wgsl(Self::DEFAULT_WGSL).expect("the default shader is invalid")
    }
}

/// The current shader; `None` uses [`Shader::default`].
///
/// Also what an effect gives (see [`ShaderEffect`]): `None` when it changes nothing.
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
/// Made from a [`Shader`], an `Option<Shader>`, or an effect ([`ShaderEffect`], [`ColorShift`], [`Fisheye`], [`Pixelate`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShaderState {
    /// `None` uses [`Shader::default`].
    pub shader: Option<Shader>,
    /// `param(0)` to `param(3)` in the shader.
    pub params: ShaderParams,
}
impl GetOptionalShader for ShaderState {
    fn shader(&self) -> Option<Shader> {
        self.shader.clone()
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
    /// A [`Shader`], an `Option<Shader>`, a [`ShaderState`] or an effect (see [`ShaderEffect`]).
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
}
impl<F: Float> GetOptionalShader for DrawParam<F> {
    fn shader(&self) -> Option<Shader> {
        self.shader.clone()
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
        self.target.clone()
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

    #[test]
    fn the_language_is_wgsl_by_default() {
        assert_eq!(ShaderLanguage::default(), ShaderLanguage::Wgsl);
        assert!(ShaderLanguage::Wgsl.is_wgsl());
        // What the gpu is given is WGSL, the source of the shader first.
        let Ok(wgpu::ShaderSource::Wgsl(wgsl)) = Shader::compile(ShaderLanguage::default(), Shader::DEFAULT_WGSL) else {
            panic!("the default shader is in WGSL");
        };
        assert!(wgsl.starts_with(Shader::DEFAULT_WGSL));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn the_language_is_serialized_in_snake_case() {
        use hexga::encoding::prelude::*;
        assert_eq!(ShaderLanguage::Wgsl.to_ron().unwrap(), "wgsl");
        assert_eq!(ShaderLanguage::from_ron("wgsl").unwrap(), ShaderLanguage::Wgsl);
    }

    #[test]
    fn a_wrong_source_is_an_error_at_its_own_line() {
        assert!(Shader::compile(ShaderLanguage::Wgsl, Shader::DEFAULT_WGSL).is_ok());

        for (source, expected) in [
            ("", "fragment"),
            ("fn fragment(in: Fragment) -> vec4<f32> {\n    return nope;\n}", "wgsl:2:"),
            // Parsed, but the types don't match.
            ("fn fragment(in: Fragment) -> vec4<f32> {\n    return in.uv0;\n}", "wgsl:"),
        ] {
            let Err(ShaderError::Compile(message)) = Shader::compile(ShaderLanguage::Wgsl, source) else {
                panic!("compiled: {source}");
            };
            assert!(message.find(expected).is_some(), "{message}");
        }
        // Not a panic without gpu either (the gpu can be initialized by another test of the process).
        match Shader::wgsl(Shader::DEFAULT_WGSL) {
            Err(error) => assert_eq!(error, ShaderError::GpuNotInit),
            Ok(shader) => assert_eq!(shader.shader_language(), ShaderLanguage::Wgsl),
        }
    }
}
