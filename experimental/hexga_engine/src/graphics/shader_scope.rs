use super::*;

/// While it lives, [`Draw`] draws with the shader given to [`Draw::shader_scope`]. When dropped, the previous shader is back.
///
/// Drop it before the next frame.
#[must_use = "the shader is removed when the scope is dropped"]
pub struct ShaderScope {
    _private: (),
}

impl Draw {
    /// Draws with the shader until the scope is dropped: a [`Shader`], a [`ShaderState`] or an effect ([`Vignette`], [`Bloom`]...
    /// see [`IShaderEffect`]).
    ///
    /// ```ignore
    /// {
    ///     let _effect = Draw.shader_scope(Vignette { strength: 0.8, ..___() });
    ///     DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&scene)).draw();
    /// }
    /// // The previous shader is back.
    /// ```
    pub fn shader_scope(&mut self, shader: impl Into<ShaderState>) -> ShaderScope {
        self.push_shader(shader);
        ShaderScope { _private: () }
    }

    /// [`Self::shader_scope`] during `f`: the previous shader is back after it.
    ///
    /// ```ignore
    /// Draw.shader_fn(Vignette { strength: 0.8, ..___() }, || DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&scene)).draw());
    /// ```
    pub fn shader_fn<O>(&mut self, shader: impl Into<ShaderState>, f: impl FnOnce() -> O) -> O {
        let _scope = self.shader_scope(shader);
        f()
    }
}

impl Drop for ShaderScope {
    fn drop(&mut self) {
        Draw.pop_shader();
    }
}
