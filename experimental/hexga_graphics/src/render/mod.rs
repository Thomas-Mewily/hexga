//use std::ops::Range;
//use std::range::Range;

use super::*;

mod immediate_render;
pub use immediate_render::*;

mod immediate_render_builder;
pub use immediate_render_builder::*;

/// The textures of a draw call. The default shader only uses the first one.
pub type SampledTextures = [Option<TextureSampled>; MAX_TEXTURES];
/// The textures of some geometry, borrowed: see [`MeshExtendTextured`].
pub type SampledTexturesRef<'a> = [Option<&'a TextureSampled>; MAX_TEXTURES];

/// How fragment colors combine with the target.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BlendMode { Opaque, #[default] Alpha, Additive }
/// Depth comparison and writes. `Disabled` always draws and leaves depth unchanged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DepthTest { Disabled, Less, #[default] LessEqual }
/// Which triangle winding is discarded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CullMode { None, Front, #[default] Back }

/// Pipeline settings captured by each draw call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct RenderState {
    pub blend_mode: BlendMode,
    pub depth_test: DepthTest,
    pub cull_mode: CullMode,
}

pub mod prelude {
    pub use super::traits::*;
    pub use super::{
        BlendMode, CullMode, DepthTest, DrawCall, DrawParam, RenderState, SampledTextures, SampledTexturesRef,
        immediate_render::{DrawGeometry, DrawGeometryImmediate, ImmediateRender},
        immediate_render_builder::ImmediateRenderBuilder,
        shader::{MAX_SHADER_PARAMS, Shader, ShaderError, ShaderLanguage, ShaderParams, ShaderResult},
    };
}

pub mod traits {
    pub use super::{
        //DrawCallBuilder,
        DrawParamExt,

        DrawStackExt,

        GetDrawParam,
        GetOptionalTexture,
        GetOptionalSampler,
        GetRenderState,
        ImmediateRendering,
        ImmediateStackableRendering,
        MeshExtendTextured,
        MeshRenderer,

        SetDrawParam,
        SetOptionalTexture,
        SetOptionalSampler,
        SetRenderState,

        shader::{ClearRenderTarget, GetOptionalShader, GetRenderTarget, SetOptionalShader, SetRenderTarget, ShaderLanguageExt},
    };
}

use prelude::*;

impl<const N: usize> Default for DrawGeometry<N> {
    fn default() -> Self {
        Self::Immediate(___())
    }
}

#[derive(Clone, Debug, Default)]
pub struct DrawCall<F: Float = float, const N: usize = 3> {
    pub geometry: DrawGeometry<N>,
    pub param: DrawParam<F>,
}
impl<F: Float, const N: usize> Deref for DrawCall<F, N> {
    type Target = DrawParam<F>;
    fn deref(&self) -> &Self::Target {
        &self.param
    }
}
impl<F: Float, const N: usize> DerefMut for DrawCall<F, N> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.param
    }
}
impl<F: Float, const N: usize> DrawCall<F, N> {
    pub fn is_geometry_empty(&self) -> bool {
        self.geometry.is_empty()
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct DrawParam<F: Float = float> {
    pub camera: Camera<F>,
    pub viewport: Viewport<F>,
    pub scissor: Scissor,
    pub textures: SampledTextures,
    /// Overrides the texture sampler. `None` uses the texture's own sampler.
    pub sampler: Option<Sampler>,
    pub render_state: RenderState,
    /// `None` uses [`Shader::default`].
    pub shader: Option<Shader>,
    pub shader_params: ShaderParams,
    /// Where it is drawn, `None` for the window.
    pub target: Option<RenderTarget>,
}

impl<F: Float> Default for DrawParam<F> {
    fn default() -> Self {
        Self {
            camera: Camera::CAMERA_2D,
            viewport: Viewport::default(),
            scissor: Scissor::default(),
            textures: ___(),
            sampler: None,
            render_state: RenderState::default(),
            shader: None,
            shader_params: [GVec4::ZERO; MAX_SHADER_PARAMS],
            target: None,
        }
    }
}

impl<F: Float> GetMatrix<F, 4, 4> for DrawParam<F> {
    fn matrix(&self) -> Matrix<F, 4, 4> {
        self.camera.matrix
    }
}
impl<F: Float> SetMatrix<F, 4, 4> for DrawParam<F> {
    fn set_matrix(&mut self, matrix: Matrix<F, 4, 4>) -> &mut Self {
        self.camera.matrix = matrix;
        self
    }
}

impl<F: Float> GetCamera<F> for DrawParam<F> {
    fn have_depth(&self) -> bool {
        self.camera.have_depth()
    }
}

impl<F: Float> SetCamera<F> for DrawParam<F> {
    fn set_camera(&mut self, camera: Camera<F>) -> &mut Self {
        self.camera = camera;
        self
    }
}
impl<F: Float> GetPosition<F, 3> for DrawParam<F> {
    fn pos(&self) -> Vector3<F> {
        self.camera.pos()
    }
}
impl<F: Float> SetPosition<F, 3> for DrawParam<F> {
    fn set_pos(&mut self, pos: Vector3<F>) -> bool {
        self.camera.set_pos(pos)
    }
}
impl<F: Float> GetScale<F, 3> for DrawParam<F> {
    fn scale(&self) -> Vector3<F> {
        self.camera.scale()
    }
}
impl<F: Float> SetScale<F, 3> for DrawParam<F> {
    fn set_scale(&mut self, scale: Vector3<F>) -> &mut Self {
        self.camera.set_scale(scale);
        self
    }
}
impl<F: Float> RotateX<F> for DrawParam<F> {
    fn rotate_x(&mut self, angle: AngleOf<F>) -> &mut Self {
        self.camera.rotate_x(angle);
        self
    }
}
impl<F: Float> RotateY<F> for DrawParam<F> {
    fn rotate_y(&mut self, angle: AngleOf<F>) -> &mut Self {
        self.camera.rotate_y(angle);
        self
    }
}
impl<F: Float> RotateZ<F> for DrawParam<F> {
    fn rotate_z(&mut self, angle: AngleOf<F>) -> &mut Self {
        self.camera.rotate_z(angle);
        self
    }
}

impl<F: Float> GetScissor for DrawParam<F> {
    fn scissor(&self) -> Scissor {
        self.scissor
    }
}
impl<F: Float> SetScissor for DrawParam<F> {
    fn set_scissor(&mut self, scissor: Scissor) -> &mut Self {
        self.scissor = scissor;
        self
    }
}
impl<F: Float> GetOptionalTexture for DrawParam<F> {
    fn textures(&self) -> SampledTextures {
        self.textures.clone()
    }
}
impl<F: Float> SetOptionalTexture for DrawParam<F> {
    fn set_textures(&mut self, textures: SampledTextures) -> &mut Self {
        self.textures = textures;
        self
    }
    fn set_texture_at(&mut self, index: usize, texture: impl Into<Option<TextureSampled>>) -> &mut Self {
        self.textures[index] = texture.into();
        self
    }
}

/// The current sampler override; `None` uses each texture's sampler.
pub trait GetOptionalSampler {
    fn sampler(&self) -> Option<Sampler>;
}
pub trait SetOptionalSampler {
    /// Sets the sampler override, or clears it with `None`.
    fn set_sampler(&mut self, sampler: impl Into<Option<Sampler>>) -> &mut Self;
}
impl<F: Float> GetOptionalSampler for DrawParam<F> {
    fn sampler(&self) -> Option<Sampler> {
        self.sampler
    }
}
impl<F: Float> SetOptionalSampler for DrawParam<F> {
    fn set_sampler(&mut self, sampler: impl Into<Option<Sampler>>) -> &mut Self {
        self.sampler = sampler.into();
        self
    }
}

pub trait GetOptionalTexture {
    fn textures(&self) -> SampledTextures;
    /// The first texture.
    fn texture(&self) -> Option<TextureSampled> {
        let [texture, ..] = self.textures();
        texture
    }
}
pub trait SetOptionalTexture {
    fn set_textures(&mut self, textures: SampledTextures) -> &mut Self;
    /// Sets one texture, drawn with the uv of the same index. Panics if `index` isn't less than [`MAX_TEXTURES`].
    ///
    /// The default shader only uses the first one: use the other ones with a [`Shader`].
    fn set_texture_at(&mut self, index: usize, texture: impl Into<Option<TextureSampled>>) -> &mut Self;
    /// Sets the first texture.
    fn set_texture(&mut self, texture: impl Into<Option<TextureSampled>>) -> &mut Self {
        self.set_texture_at(0, texture)
    }
}

/// Reads blend, depth and culling settings of the current draw call.
pub trait GetRenderState {
    fn render_state(&self) -> RenderState;
    fn blend_mode(&self) -> BlendMode { self.render_state().blend_mode }
    fn depth_test(&self) -> DepthTest { self.render_state().depth_test }
    fn cull_mode(&self) -> CullMode { self.render_state().cull_mode }
}
/// Changes blend, depth and culling settings for subsequent draw calls.
pub trait SetRenderState {
    fn set_render_state(&mut self, state: RenderState) -> &mut Self;
    fn set_blend_mode(&mut self, mode: BlendMode) -> &mut Self;
    fn set_depth_test(&mut self, test: DepthTest) -> &mut Self;
    fn set_cull_mode(&mut self, mode: CullMode) -> &mut Self;
}
impl<F: Float> GetRenderState for DrawParam<F> {
    fn render_state(&self) -> RenderState { self.render_state }
}
impl<F: Float> SetRenderState for DrawParam<F> {
    fn set_render_state(&mut self, state: RenderState) -> &mut Self { self.render_state = state; self }
    fn set_blend_mode(&mut self, mode: BlendMode) -> &mut Self { self.render_state.blend_mode = mode; self }
    fn set_depth_test(&mut self, test: DepthTest) -> &mut Self { self.render_state.depth_test = test; self }
    fn set_cull_mode(&mut self, mode: CullMode) -> &mut Self { self.render_state.cull_mode = mode; self }
}

pub trait GetDrawParam<F: Float = float>: GetCamera<F> + GetScissor + GetViewport<F> + GetOptionalTexture + GetOptionalSampler + GetRenderState + GetOptionalShader + GetRenderTarget + GetPosition<F, 3> + GetScale<F, 3> {
    fn draw_param(&self) -> DrawParam<F> {
        DrawParam {
            camera: self.camera(),
            viewport: self.viewport(),
            scissor: self.scissor(),
            textures: self.textures(),
            sampler: self.sampler(),
            render_state: self.render_state(),
            shader: self.shader(),
            shader_params: self.shader_params(),
            target: self.render_target(),
        }
    }
}
pub trait SetDrawParam<F: Float = float>: SetCamera<F> + SetScissor + SetViewport<F> + SetOptionalTexture + SetOptionalSampler + SetRenderState + SetOptionalShader + SetRenderTarget + SetPosition<F, 3> + SetScale<F, 3> {
    fn set_draw_param(&mut self, param: DrawParam<F>) -> &mut Self {
        // First: it changes the viewport and the scissor.
        self.set_render_target(param.target);
        self.set_camera(param.camera);
        self.set_viewport(param.viewport);
        self.set_scissor(param.scissor);
        self.set_textures(param.textures);
        self.set_sampler(param.sampler);
        self.set_render_state(param.render_state);
        self.set_shader(param.shader);
        self.set_shader_params(param.shader_params);
        self
    }

    fn map_draw_param<Func, O>(&mut self, f: Func) -> O
    where
        Self: GetDrawParam<F>,
        Func: FnOnce(&mut DrawParam<F>) -> O,
    {
        let mut param = self.draw_param();
        let o = f(&mut param);
        self.set_draw_param(param);
        o
    }
}

pub trait DrawParamExt<F: Float = float>: GetDrawParam<F> + SetDrawParam<F> + RotateX<F> + RotateY<F> + RotateZ<F> {}
impl<T, F: Float> DrawParamExt<F> for T where T: GetDrawParam<F> + SetDrawParam<F> + RotateX<F> + RotateY<F> + RotateZ<F> {}

pub trait DrawStackExt<F: Float = float>: MatrixStackExt<F> + ViewportStackExtension<F> + ScissorStackExtension {}
impl<T, F: Float> DrawStackExt<F> for T where T: MatrixStackExt<F> + ViewportStackExtension<F> + ScissorStackExtension {}

impl<F: Float, const N: usize> Collection<Matrix<F, 4, 4>> for ImmediateRenderBuilder<F, N> {
    type Ref<'a>
        = &'a Matrix<F, 4, 4>
    where
        Self: 'a,
        Matrix<F, 4, 4>: 'a;
}
impl<F: Float, const N: usize> CollectionMut<Matrix<F, 4, 4>> for ImmediateRenderBuilder<F, N> {
    type RefMut<'a>
        = &'a mut Matrix<F, 4, 4>
    where
        Self: 'a,
        Matrix<F, 4, 4>: 'a;
}

impl<F: Float, const N: usize> CollectionIndex<Matrix<F, 4, 4>> for ImmediateRenderBuilder<F, N> {
    type Output = Matrix<F, 4, 4>;
    type Ref<'a>
        = &'a Matrix<F, 4, 4>
    where
        Self: 'a;
}
impl<F: Float, const N: usize> CollectionIndexMut<Matrix<F, 4, 4>> for ImmediateRenderBuilder<F, N> {
    type OutputMut = Self::Output;
    type RefMut<'a>
        = &'a mut Matrix<F, 4, 4>
    where
        Self: 'a;
}
impl<F: Float, const N: usize> Last<Matrix<F, 4, 4>> for ImmediateRenderBuilder<F, N> {
    fn last<'a>(&'a self) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        Some(self.matrix_stack.last())
    }
}
impl<F: Float, const N: usize> LastMut<Matrix<F, 4, 4>> for ImmediateRenderBuilder<F, N> {
    fn last_mut<'a>(&'a mut self) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        Some(self.matrix_stack.last_mut())
    }
}
impl<F: Float, const N: usize> Push<Matrix<F, 4, 4>> for ImmediateRenderBuilder<F, N> {
    type Output = ();
    fn push(&mut self, matrix: Matrix<F, 4, 4>) {
        Push::push(&mut self.matrix_stack, matrix);
    }
}
impl<F: Float, const N: usize> Pop<Matrix<F, 4, 4>> for ImmediateRenderBuilder<F, N> {
    fn pop(&mut self) -> Option<Matrix<F, 4, 4>> {
        Pop::pop(&mut self.matrix_stack)
    }
}

impl<F: Float, const N: usize> Collection<Viewport<F>> for ImmediateRenderBuilder<F, N> {
    type Ref<'a>
        = &'a Viewport<F>
    where
        Self: 'a,
        Viewport<F>: 'a;
}
impl<F: Float, const N: usize> CollectionMut<Viewport<F>> for ImmediateRenderBuilder<F, N> {
    type RefMut<'a>
        = &'a mut Viewport<F>
    where
        Self: 'a,
        Viewport<F>: 'a;
}

impl<F: Float, const N: usize> CollectionIndex<Viewport<F>> for ImmediateRenderBuilder<F, N> {
    type Output = Viewport<F>;
    type Ref<'a>
        = &'a Viewport<F>
    where
        Self: 'a;
}
impl<F: Float, const N: usize> CollectionIndexMut<Viewport<F>> for ImmediateRenderBuilder<F, N> {
    type OutputMut = Self::Output;
    type RefMut<'a>
        = &'a mut Viewport<F>
    where
        Self: 'a;
}
impl<F: Float, const N: usize> Last<Viewport<F>> for ImmediateRenderBuilder<F, N> {
    fn last<'a>(&'a self) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        Some(self.viewports_stack.last())
    }
}
impl<F: Float, const N: usize> LastMut<Viewport<F>> for ImmediateRenderBuilder<F, N> {
    fn last_mut<'a>(&'a mut self) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        Some(self.viewports_stack.last_mut())
    }
}
impl<F: Float, const N: usize> Push<Viewport<F>> for ImmediateRenderBuilder<F, N> {
    type Output = ();
    fn push(&mut self, viewport: Viewport<F>) {
        Push::push(&mut self.viewports_stack, viewport);
    }
}
impl<F: Float, const N: usize> Pop<Viewport<F>> for ImmediateRenderBuilder<F, N> {
    fn pop(&mut self) -> Option<Viewport<F>> {
        Pop::pop(&mut self.viewports_stack)
    }
}

impl<F: Float, const N: usize> Collection<Scissor> for ImmediateRenderBuilder<F, N> {
    type Ref<'a>
        = &'a Scissor
    where
        Self: 'a,
        Scissor: 'a;
}
impl<F: Float, const N: usize> CollectionMut<Scissor> for ImmediateRenderBuilder<F, N> {
    type RefMut<'a>
        = &'a mut Scissor
    where
        Self: 'a,
        Scissor: 'a;
}

impl<F: Float, const N: usize> CollectionIndex<Scissor> for ImmediateRenderBuilder<F, N> {
    type Output = Scissor;
    type Ref<'a>
        = &'a Scissor
    where
        Self: 'a;
}
impl<F: Float, const N: usize> CollectionIndexMut<Scissor> for ImmediateRenderBuilder<F, N> {
    type OutputMut = Self::Output;
    type RefMut<'a>
        = &'a mut Scissor
    where
        Self: 'a;
}
impl<F: Float, const N: usize> Last<Scissor> for ImmediateRenderBuilder<F, N> {
    fn last<'a>(&'a self) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        Some(self.scissor_stack.last())
    }
}
impl<F: Float, const N: usize> LastMut<Scissor> for ImmediateRenderBuilder<F, N> {
    fn last_mut<'a>(&'a mut self) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        Some(self.scissor_stack.last_mut())
    }
}
impl<F: Float, const N: usize> Push<Scissor> for ImmediateRenderBuilder<F, N> {
    type Output = ();
    fn push(&mut self, scissor: Scissor) {
        Push::push(&mut self.scissor_stack, scissor);
    }
}
impl<F: Float, const N: usize> Pop<Scissor> for ImmediateRenderBuilder<F, N> {
    fn pop(&mut self) -> Option<Scissor> {
        Pop::pop(&mut self.scissor_stack)
    }
}


/// The combined interface for building immediate geometry and setting its draw parameters.
///
/// The geometry is drawn with the current texture (see [`SetOptionalTexture::set_texture`]), sampled at the [`UV`] of each vertex
/// and multiplied by the vertex color. Without texture, the vertex color is used as is.
/// [`SetOptionalSampler::set_sampler`] overrides the texture's sampler for subsequent draw calls.
/// Passing `None` restores the use of each texture's sampler. The engine resets draw state each frame.
pub trait ImmediateRendering<F: Float = float, const N: usize = 3>: MeshExtend<N> + GetDrawParam<F> + SetDrawParam<F> {
    /// Draws with the sampler override inside `f`, then restores the previous override.
    fn with_sampler<O>(&mut self, sampler: impl Into<Option<Sampler>>, f: impl FnOnce(&mut Self) -> O) -> O {
        let previous = self.sampler();
        self.set_sampler(sampler);
        let output = f(self);
        self.set_sampler(previous);
        output
    }

    /// Draws with the texture inside `f`, then restores the previous texture.
    ///
    /// ```ignore
    /// Draw.with_texture(texture.clone(), |pen| pen.geometry_indexed(&quad, &[0, 1, 2, 0, 2, 3]));
    /// ```
    fn with_texture<O>(&mut self, texture: impl Into<Option<TextureSampled>>, f: impl FnOnce(&mut Self) -> O) -> O {
        let previous = self.texture();
        self.set_texture(texture);
        let output = f(self);
        self.set_texture(previous);
        output
    }

    /// Draws with several textures inside `f`, then restores the previous ones. The missing ones are removed.
    ///
    /// Panics with more than [`MAX_TEXTURES`] textures. Use them with [`Self::with_shader`].
    fn with_textures<O>(&mut self, textures: impl IntoIterator<Item = TextureSampled>, f: impl FnOnce(&mut Self) -> O) -> O {
        let mut all = SampledTextures::default();
        for (i, texture) in textures.into_iter().enumerate() {
            all[i] = Some(texture);
        }
        let previous = self.textures();
        self.set_textures(all);
        let output = f(self);
        self.set_textures(previous);
        output
    }

    /// Draws with the shader and its parameters inside `f`, then restores the previous ones.
    fn with_shader<O>(&mut self, shader: impl Into<Option<Shader>>, params: ShaderParams, f: impl FnOnce(&mut Self) -> O) -> O {
        let previous = (self.shader(), self.shader_params());
        self.set_shader(shader).set_shader_params(params);
        let output = f(self);
        self.set_shader(previous.0).set_shader_params(previous.1);
        output
    }

    /// Draws on the target inside `f` (or on the window with `None`), then restores the previous target, viewport and
    /// scissor.
    ///
    /// The target keeps what was drawn on it: use [`ClearRenderTarget::clear_target`] to start from an empty one.
    ///
    /// ```ignore
    /// let target = RenderTarget::new(vec2i(256, 256));
    /// Draw.with_render_target(target.clone(), |pen| {
    ///     pen.clear_target(Color::BLACK);
    ///     pen.circle(DrawCircle::new(vec2(0., 0.), 0.5, Color::RED));
    /// });
    /// Draw.quad(DrawQuad::new(Rect2::NDC, Color::WHITE).with_texture(Texture::from(&target)));
    /// ```
    fn with_render_target<O>(&mut self, target: impl Into<Option<RenderTarget>>, f: impl FnOnce(&mut Self) -> O) -> O {
        let (previous, viewport, scissor) = (self.render_target(), self.viewport(), self.scissor());
        self.set_render_target(target);
        let output = f(self);
        self.set_render_target(previous);
        self.set_viewport(viewport);
        self.set_scissor(scissor);
        output
    }
}
impl<T, F: Float, const N: usize> ImmediateRendering<F, N> for T where T: MeshExtend<N> + GetDrawParam<F> + SetDrawParam<F> {}

/// Adds geometry drawn with its own textures, without changing the textures of the next draws.
///
/// The same as [`ImmediateRendering::with_textures`] around [`MeshExtend::geometry_indexed`], in one call: a sprite drawn
/// for each frame (ex: a quad of `hexga_engine`) joins the last draw call while the textures and the other parameters don't change.
///
/// ```ignore
/// Draw.geometry_indexed_with_textures([Some(&texture), None, None, None], &quad, &[0, 1, 2, 0, 2, 3]);
/// ```
pub trait MeshExtendTextured<const N: usize = 3>: MeshExtend<N> {
    /// `None` for a texture that isn't used (the default shader only uses the first one).
    fn geometry_indexed_with_textures(&mut self, textures: SampledTexturesRef<'_>, vertex: &[VertexOf<N>], index: &[VertexIndex]);
}

/// Builds a reusable GPU mesh and draws it with the current draw parameters.
pub trait MeshRenderer<F: Float = float, const N: usize = 3>: ImmediateRendering<F, N> {
    /// Captures only the vertices and indices drawn inside `draw`.
    /// Camera, texture, shader and other parameters are chosen when [`Self::draw_mesh`] is called.
    fn capture_mesh(&mut self, draw: impl FnOnce(&mut ImmediateRenderBuilder<F, N>)) -> GMesh<N> {
        let mut builder = ImmediateRenderBuilder::default();
        draw(&mut builder);
        GMesh::from(&builder.render.geometry)
    }

    /// Adds `mesh` to the current frame. Clone its handle to draw it again later.
    fn draw_mesh(&mut self, mesh: GMesh<N>) -> &mut Self;
}

/// Immediate rendering with support for scoped draw parameter changes.
pub trait ImmediateStackableRendering<F: Float = float, const N: usize = 3>: ImmediateRendering<F, N> + DrawStackExt<F> {}
impl<T, F: Float, const N: usize> ImmediateStackableRendering<F, N> for T where T: ImmediateRendering<F, N> + DrawStackExt<F> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry_updates_draw_ranges() {
        let mut builder = <ImmediateRenderBuilder>::default();
        builder.geometry_indexed(&[Vertex::new(); 4], &[0, 1, 2, 0, 2, 3]);
        builder.extend_indexed([Vertex::new(); 3], [0, 1, 2]);

        let DrawGeometry::Immediate(geometry) = builder.render.draw_call.last().unwrap().geometry else {
            panic!("Expected immediate geometry");
        };
        assert_eq!(geometry.vertices.start, 0);
        assert_eq!(geometry.vertices.end, 7);
        assert_eq!(geometry.indices.start, 0);
        assert_eq!(geometry.indices.end, 9);
        assert_eq!(builder.render.geometry.indices(), &[0, 1, 2, 0, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn parameter_changes_preserve_state_and_split_draw_calls() {
        let mut builder = <ImmediateRenderBuilder>::default();
        let viewport = Viewport {
            area: vec2(640., 480.).to_rect(),
            ..Default::default()
        };
        let scissor = Vec2i::new(320, 240).to_rect();
        builder.set_viewport(viewport);
        builder.set_scissor(scissor);
        builder.geometry_indexed(&[Vertex::new(); 3], &[0, 1, 2]);
        builder.set_camera(Camera::CAMERA_3D);
        builder.geometry_indexed(&[Vertex::new(); 3], &[0, 1, 2]);

        assert_eq!(builder.viewport(), viewport);
        assert_eq!(builder.scissor(), scissor);
        assert_eq!(builder.render.draw_call.len(), 2);
        let calls: Vec<_> = builder.render.draw_call.iter().collect();
        assert_eq!(calls[0].viewport, viewport);
        assert_eq!(calls[1].viewport, viewport);
        assert_eq!(calls[1].scissor, scissor);
        assert_eq!(calls[1].camera, Camera::CAMERA_3D);
        let DrawGeometry::Immediate(geometry) = calls[1].geometry else {
            panic!("Expected immediate geometry");
        };
        assert_eq!(geometry.vertices.start, 3);
        assert_eq!(geometry.vertices.end, 6);
        assert_eq!(geometry.indices.start, 3);
        assert_eq!(geometry.indices.end, 6);
    }

    #[test]
    fn clear_and_shader_params_split_draw_calls() {
        let mut builder = <ImmediateRenderBuilder>::default();
        let triangle = |builder: &mut ImmediateRenderBuilder| builder.geometry_indexed(&[Vertex::new(); 3], &[0, 1, 2]);
        triangle(&mut builder);
        builder.clear_target(Color::BLACK);
        triangle(&mut builder);
        let params = [GVec4::ONE; MAX_SHADER_PARAMS];
        builder.with_shader(None, params, |b| triangle(b));
        assert_eq!(builder.shader_params(), [GVec4::ZERO; MAX_SHADER_PARAMS]);

        let calls = &builder.render.draw_call;
        assert_eq!(calls.len(), 4);
        assert!(matches!(calls[1].geometry, DrawGeometry::Clear(_)));
        assert_eq!(calls[3].shader_params, params);
    }

    #[test]
    fn drawing_on_a_target_restores_the_viewport() {
        let mut builder = <ImmediateRenderBuilder>::default();
        builder.window_size = Vec2i::new(640, 480);
        let scissor = Vec2i::new(10, 20).to_rect();
        builder.set_scissor(scissor);
        builder.with_render_target(None, |b| assert_eq!(b.scissor(), Vec2i::new(640, 480).to_rect()));
        assert_eq!(builder.scissor(), scissor);
    }

    #[test]
    fn duplication_uses_the_index_for_each_draw_stack() {
        let mut builder = ImmediateRenderBuilder::<float, 3>::default();
        let matrix = Matrix::ZERO;
        let viewport = Viewport {
            depth: (0.25..0.75).into(),
            ..Viewport::default()
        };
        let scissor = Vec2i::new(4, 4).to_rect();

        builder.push_matrix(matrix);
        builder.push_viewport(viewport);
        builder.push_scissor(scissor);
        assert!(builder.dup_matrix());
        assert!(builder.dup_viewport());
        assert!(builder.dup_scissor());

        for _ in 0..2 {
            assert_eq!(builder.pop_matrix(), Some(matrix));
            assert_eq!(builder.pop_viewport(), Some(viewport));
            assert_eq!(builder.pop_scissor(), Some(scissor));
        }
    }

    #[test]
    fn a_parameter_set_to_its_value_or_restored_keeps_the_draw_call() {
        let mut builder = <ImmediateRenderBuilder>::default();
        let triangle = |builder: &mut ImmediateRenderBuilder| builder.geometry_indexed(&[Vertex::new(); 3], &[0, 1, 2]);
        triangle(&mut builder);
        builder.set_blend_mode(BlendMode::Alpha);
        triangle(&mut builder);
        builder.set_blend_mode(BlendMode::Additive).set_blend_mode(BlendMode::Alpha);
        triangle(&mut builder);
        assert_eq!(builder.render.draw_call.len(), 1);

        builder.set_blend_mode(BlendMode::Additive);
        triangle(&mut builder);
        builder.rotate_z(AngleOf::from_degree(90.));
        triangle(&mut builder);
        let calls = &builder.render.draw_call;
        assert_eq!(calls.len(), 3);
        assert_eq!(calls[1].render_state.blend_mode, BlendMode::Additive);
        assert_eq!(calls[2].camera, builder.camera());
        let DrawGeometry::Immediate(geometry) = calls[0].geometry else {
            panic!("Expected immediate geometry");
        };
        assert_eq!((geometry.vertices.start, geometry.vertices.end), (0, 9));
    }

    #[cfg(feature = "gpu_backend_noop")]
    #[test]
    fn textured_geometry_joins_the_last_draw_call_while_its_textures_are_the_same() {
        hexga_wgpu::experimental::init_noop_gpu();
        let a = TextureSampled::from(crate::texture::Texture::<RgbaU8>::new(vec2i(2, 2)));
        let b = TextureSampled::from(crate::texture::Texture::<RgbaU8>::new(vec2i(3, 3)));
        let mut builder = <ImmediateRenderBuilder>::default();
        let quad = [Vertex::new(); 4];
        let index = [0, 1, 2, 0, 2, 3];
        for texture in [&a, &a, &b, &b, &a] {
            builder.geometry_indexed_with_textures([Some(texture), None, None, None], &quad, &index);
        }

        // a a | b b | a, and the textures of the next draws didn't change.
        let calls = &builder.render.draw_call;
        assert_eq!(calls.len(), 3);
        assert_eq!(calls[0].textures[0].as_ref(), Some(&a));
        assert_eq!(calls[1].textures[0].as_ref(), Some(&b));
        assert_eq!(calls[2].textures[0].as_ref(), Some(&a));
        let DrawGeometry::Immediate(geometry) = calls[0].geometry else {
            panic!("Expected immediate geometry");
        };
        assert_eq!((geometry.vertices.start, geometry.vertices.end), (0, 8));
        assert_eq!((geometry.indices.start, geometry.indices.end), (0, 12));
        assert_eq!(builder.textures(), SampledTextures::default());

        // The same textures as the last draw call: geometry drawn with the textures of the next draws joins it too.
        builder.set_texture(a.clone());
        builder.geometry_indexed(&quad, &index);
        assert_eq!(builder.render.draw_call.len(), 3);
        builder.set_texture(b.clone());
        builder.geometry_indexed(&quad, &index);
        assert_eq!(builder.render.draw_call.len(), 4);
    }
}
