use super::*;

/// The number of `vec4` given to a [`Shader`] by each draw call.
pub const MAX_SHADER_PARAMS: usize = 4;
pub type ShaderParams = [GVec4; MAX_SHADER_PARAMS];

/// Computes the color of each pixel of a draw call, from its textures, its vertices and its parameters.
///
/// The source is in WGSL, and defines `fragment`. It can use:
/// - `in.color`, and the uv of each texture: `in.uv0`, `in.uv1`, `in.uv2`, `in.uv3`.
/// - `sample_0(uv)`, `sample_1(uv)`, `sample_2(uv)`, `sample_3(uv)`: the textures. A missing one is white. The uv is the one of
///   the texture (`0, 0` is its top left pixel, `1, 1` the bottom right one), whatever its place in its gpu texture, and what is
///   outside of it follows the address of its sampler (repeat, mirror...): use them, not a direct read of `texture_0`...
/// - `param(0)` to `param(3)`: the [`ShaderParams`].
///
/// ```ignore
/// // Mixes two textures.
/// let mix = Shader::new("
///     fn fragment(in: Fragment) -> vec4<f32> {
///         return mix(sample_0(in.uv0), sample_1(in.uv1), param(0).x) * in.color;
///     }
/// ")?;
/// ```
///
/// Serialized as its source. Deserializing compiles it: it fails if the source is wrong, or before the gpu is ready.
///
/// Cheap to clone: it only holds handles. Create it once: two shaders are equal only when one is a clone of the other.
#[derive(Debug, Clone)]
pub struct Shader {
    pub lib_wgpu: wgpu::ShaderModule,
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
    const DEFAULT_SOURCE: &str = "fn fragment(in: Fragment) -> vec4<f32> { return sample_0(in.uv0) * in.color; }";

    pub fn new(source: impl Into<Arc<str>>) -> ShaderResult<Self> {
        let source = source.into();
        let wgsl = Self::compile(&source)?;
        if Gpu::is_not_init() {
            return Err(ShaderError::GpuNotInit);
        }
        Ok(Self {
            lib_wgpu: Gpu.device().create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("shader"),
                source: wgpu::ShaderSource::Wgsl(wgsl.into()),
            }),
            source,
        })
    }

    /// The source given to [`Self::new`].
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The whole WGSL of the shader. Checked here, because wgpu panics on an invalid one.
    fn compile(source: &str) -> ShaderResult<String> {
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
        Self::new(Self::DEFAULT_SOURCE).expect("the default shader is invalid")
    }
}

/// The current shader; `None` uses [`Shader::default`].
pub trait GetOptionalShader {
    fn shader(&self) -> Option<Shader>;
    fn shader_params(&self) -> ShaderParams;
}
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
    fn a_wrong_source_is_an_error_at_its_own_line() {
        assert!(Shader::compile(Shader::DEFAULT_SOURCE).is_ok());

        for (source, expected) in [
            ("", "fragment"),
            ("fn fragment(in: Fragment) -> vec4<f32> {\n    return nope;\n}", "wgsl:2:"),
            // Parsed, but the types don't match.
            ("fn fragment(in: Fragment) -> vec4<f32> {\n    return in.uv0;\n}", "wgsl:"),
        ] {
            let Err(ShaderError::Compile(message)) = Shader::compile(source) else {
                panic!("compiled: {source}");
            };
            assert!(message.find(expected).is_some(), "{message}");
        }
        // Not a panic without gpu either.
        assert_eq!(Shader::new(Shader::DEFAULT_SOURCE).unwrap_err(), ShaderError::GpuNotInit);
    }
}
