use super::*;

/// The source of a [`Shader`]: interned, so the shaders and the effects of the same source share it, and comparing, hashing
/// and cloning it is cheap.
pub type ShaderStr = hexga::intern::InternedStr;

/// Computes the color of each pixel of a draw call, from its textures, its vertices and its parameters.
///
/// The source is written in a [`ShaderLanguage`]: [`ShaderLanguage::Wgsl`], which is the default one, and the only one for now
/// (see [`Self::wgsl`], and [`Self::from_source`] to tell it). It defines `fragment`, and can use:
/// - `in.color`, and the uv of each texture: `in.uv0`, `in.uv1`, `in.uv2`, `in.uv3`.
/// - `sample_0(uv)`, `sample_1(uv)`, `sample_2(uv)`, `sample_3(uv)`: the textures. A missing one is white. The uv is the one of
///   the texture (`0, 0` is its top left pixel, `1, 1` the bottom right one), whatever its place in its gpu texture, and what is
///   outside of it follows the address of its sampler (repeat, mirror...): use them, not a direct read of `texture_0`...
/// - `param(0)` to `param(5)`: the [`ShaderParams`].
/// - `time()`: the time in seconds since the app started, the same for every draw call of a frame, for what moves.
/// - `pow_cos(x, exponent)` and `pow_sin(x, exponent)`: sign-preserving powers of cosine and sine.
/// - `abs_pow_sin`, `abs_pow_cos`, `sawtooth`, `triangle_wave`, `square_wave`: radian waveforms.
/// - `waveform(angle, settings)`: morph sine/triangle/saw/square, with exponent, absolute blend and phase.
///   Pack [`Waveform`] with [`waveform_params`]; its CPU equivalent is [`Waveform::sample`].
/// - `scalar_field(point, a, b)`: radial/square spatial influence. Pack [`ScalarField`] with [`scalar_field_params`].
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
    source: ShaderStr,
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
    pub(super) const DEFAULT_WGSL: &str = "fn fragment(in: Fragment) -> vec4<f32> { return sample_0(in.uv0) * in.color; }";

    /// A shader written in the default language: [`ShaderLanguage::Wgsl`]. See [`Self::wgsl`].
    pub fn new(source: impl Into<ShaderStr>) -> ShaderResult<Self> {
        Self::from_source(ShaderLanguage::default(), source)
    }

    /// A shader written in WGSL ([`ShaderLanguage::Wgsl`]).
    pub fn wgsl(source: impl Into<ShaderStr>) -> ShaderResult<Self> {
        Self::from_source(ShaderLanguage::Wgsl, source)
    }

    /// A shader written in this language.
    pub fn from_source(language: ShaderLanguage, source: impl Into<ShaderStr>) -> ShaderResult<Self> {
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
    pub fn source(&self) -> &ShaderStr {
        &self.source
    }

    /// What the gpu is given for the whole shader: the source, then the code that is common to all the shaders, in the same
    /// language. Checked here, because wgpu panics on an invalid one.
    pub(super) fn compile(language: ShaderLanguage, source: &str) -> ShaderResult<wgpu::ShaderSource<'static>> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[crate::wgsl_shader]
    fn fragment(input: Fragment) -> GVec4 {
        let wave: Gfloat = (input.uv0.x + input.time).pow_sin(2.0);
        gvec4(wave, input.uv0.y, 0.5, 1.0)
    }

    #[test]
    fn attribute_shader_compiles_as_wgsl() {
        let cpu_color = fragment(Fragment::new(gvec2(0.5, 0.5), GVec4::ONE, 0.0));
        assert_eq!(cpu_color.z, 0.5);
        Shader::compile(ShaderLanguage::Wgsl, fragment_wgsl()).expect("attribute shader should compile as WGSL");
    }

    #[test]
    fn rust_syntax_shader_compiles_as_wgsl() {
        let source = crate::wgsl! {
            fn fragment(input: Fragment) -> GVec4 {
                let uv: GVec2 = input.uv0;
                let wave: Gfloat = (uv.x * 18.0 + time() * 2.0).pow_sin(2.0);
                let band: Gfloat = (uv.y * 12.0 - time()).pow_cos(3.0);
                gvec4(0.5 + wave * 0.5, 0.5 + band * 0.5, 0.7, 1.0) * input.color
            }
        };
        Shader::compile(ShaderLanguage::Wgsl, source).expect("Rust syntax shader should compile as WGSL");
    }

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

    #[test]
    fn powered_trigonometry_is_available_to_custom_shaders() {
        let source = "fn fragment(in: Fragment) -> vec4<f32> { let wave = pow_cos(in.uv0.x, 2.0) + pow_sin(in.uv0.y, 0.5); return vec4<f32>(wave, wave, wave, 1.0); }";
        assert!(Shader::compile(ShaderLanguage::Wgsl, source).is_ok());
    }

    #[test]
    fn common_models_are_available_to_custom_shaders() {
        let source = r#"fn fragment(in: Fragment) -> vec4<f32> {
            let wave = waveform(in.uv0.x, param(0)) + sawtooth(in.uv0.y) + triangle_wave(in.uv0.x)
                + square_wave(in.uv0.y) + abs_pow_sin(in.uv0.x, 2.0) + abs_pow_cos(in.uv0.y, 0.5);
            let field = scalar_field(in.uv0, param(1), param(2));
            return vec4<f32>(vec3<f32>(wave * field), 1.0);
        }"#;
        assert!(Shader::compile(ShaderLanguage::Wgsl, source).is_ok());
    }

    #[test]
    fn all_six_shader_params_are_available() {
        let source = "fn fragment(in: Fragment) -> vec4<f32> { return param(4) + param(5); }";
        assert!(Shader::compile(ShaderLanguage::Wgsl, source).is_ok());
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
