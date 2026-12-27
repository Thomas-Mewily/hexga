//use std::ops::Range;
//use std::range::Range;

use super::*;

mod immediate_render;
pub use immediate_render::*;

mod immediate_render_builder;
pub use immediate_render_builder::*;

mod draw_stats;
pub use draw_stats::*;

mod blend;
pub use blend::{BlendComponent, BlendFactor, BlendMode, BlendOperation};

/// The textures of a draw call. The default shader only uses the first one.
pub type SampledTextures = [Option<TextureSampled>; MAX_TEXTURES];
/// The textures of some geometry, borrowed: see [`TexturedMeshExtend::geometry_indexed_with_textures`].
pub type SampledTexturesRef<'a> = [Option<&'a TextureSampled>; MAX_TEXTURES];

stack_extension! {
    /// The stack of [`SetRenderState::set_blend_mode`]: how the next draws combine with what is already drawn.
    ///
    /// ```ignore
    /// let _glow = Draw.scope_blend_mode(BlendMode::ADDITIVE);
    /// ```
    pub stack(BlendMode) {
        BlendModeStackPush::push_blend_mode(mode: BlendMode => mode);
        BlendModeStackDup::dup_blend_mode;
        BlendModeStackPop::pop_blend_mode -> BlendMode;
        BlendModeStackScope::{scope_blend_mode, scope_blend_mode_fn, with_blend_mode};
        BlendModeStackExtension;
    }
}

/// When a pixel is drawn, from its depth and the one already in the target: the smallest is the nearest.
///
/// A pixel that is drawn also writes its depth, except with [`Self::Disabled`] (or [`RenderState::keep_depth`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum DepthTest {
    /// Always drawn, and the depth of the target doesn't change.
    Disabled,
    /// Never drawn.
    Never,
    /// Drawn when it is nearer.
    Less,
    /// Drawn when it is at the same depth: to draw the same geometry again.
    Equal,
    /// Drawn when it is nearer, or at the same depth.
    #[default]
    LessEqual,
    /// Drawn when it is farther.
    Greater,
    /// Drawn when it is not at the same depth.
    NotEqual,
    /// Drawn when it is farther, or at the same depth.
    GreaterEqual,
    /// Always drawn, and replaces the depth of the target (unlike [`Self::Disabled`]).
    Always,
}
/// Which triangle winding is discarded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CullMode { None, Front, #[default] Back }

/// Pipeline settings captured by each draw call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct RenderState {
    pub blend_mode: BlendMode,
    pub depth_test: DepthTest,
    /// The pixels drawn are tested with [`Self::depth_test`], but keep the depth of the target: what is drawn after them isn't hidden
    /// by them (the transparent things, the hidden lines of a wireframe...).
    pub keep_depth: bool,
    pub cull_mode: CullMode,
}

pub mod prelude {
    pub use super::traits::*;
    pub use super::{
        BlendComponent, BlendFactor, BlendMode, BlendOperation, CullMode, DepthTest, DrawCall, DrawParam, RenderState,
        draw_stats::DrawStats, SampledTextures, SampledTexturesRef,
        immediate_render::{DrawGeometry, DrawGeometryImmediate, ImmediateRender},
        immediate_render_builder::ImmediateRenderBuilder,
        shader::{
            IntoEffectPasses, BlurPass, Rainbow, Stars, Iridescence, CoverageDither, Glass, ShaderClip, scalar_field_params, waveform_params,
            Bloom, Blur, ChromaticAberration, ColorGrade, ColorShift, Dither, EdgeDetect, FilmGrain, Fisheye, FrostedGlass, Glow, GradientMap, Halftone,
            Hologram, Holographic, LightRays, MAX_SHADER_PARAMS, Pixelate, Posterize, Shader, ShaderEffect, ShaderError, ShaderLanguage, ShaderParams, ShaderResult, ShaderState, ShaderStr, Shockwave,
            Toon, Vignette, Voronoi, Wireframe, Wobble,
        },
    };
}

pub mod traits {
    pub use super::{
        BlendModeStackDup, BlendModeStackExtension, BlendModeStackPop, BlendModeStackPush, BlendModeStackScope,
        //DrawCallBuilder,
        DrawParamExt,

        DrawStackExt,

        GetDrawParam,
        draw_stats::GetDrawStats,
        GetOptionalTexture,
        GetOptionalSampler,
        GetRenderState,
        ImmediateRendering,
        ImmediateStackableRendering,
        MeshRenderer,

        SetDrawParam,
        SetOptionalTexture,
        SetOptionalSampler,
        SetRenderState,

        shader::{
            ClearRenderTarget, GetOptionalShader, GetRenderTarget, IShaderEffect, SetOptionalShader, SetRenderTarget, ShaderLanguageExt, ShaderStackDup, ShaderStackExtension,
            ShaderStackPop, ShaderStackPush, ShaderStackScope,
        },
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

impl<F: Float> GetViewport<F> for DrawParam<F> {
    fn viewport(&self) -> Viewport<F> {
        self.viewport
    }
}
impl<F: Float> SetViewport<F> for DrawParam<F> {
    fn set_viewport(&mut self, viewport: Viewport<F>) -> &mut Self {
        self.viewport = viewport;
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
        self.textures.each_ref().map(CloneHandle::clone_handle)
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
    /// See [`RenderState::keep_depth`].
    fn keep_depth(&self) -> bool { self.render_state().keep_depth }
    fn cull_mode(&self) -> CullMode { self.render_state().cull_mode }
}
/// Changes blend, depth and culling settings for subsequent draw calls.
pub trait SetRenderState {
    fn set_render_state(&mut self, state: RenderState) -> &mut Self;
    fn set_blend_mode(&mut self, mode: BlendMode) -> &mut Self;
    fn set_depth_test(&mut self, test: DepthTest) -> &mut Self;
    /// See [`RenderState::keep_depth`].
    fn set_keep_depth(&mut self, keep: bool) -> &mut Self;
    fn set_cull_mode(&mut self, mode: CullMode) -> &mut Self;
}
impl<F: Float> GetRenderState for DrawParam<F> {
    fn render_state(&self) -> RenderState { self.render_state }
}
impl<F: Float> SetRenderState for DrawParam<F> {
    fn set_render_state(&mut self, state: RenderState) -> &mut Self { self.render_state = state; self }
    fn set_blend_mode(&mut self, mode: BlendMode) -> &mut Self { self.render_state.blend_mode = mode; self }
    fn set_depth_test(&mut self, test: DepthTest) -> &mut Self { self.render_state.depth_test = test; self }
    fn set_keep_depth(&mut self, keep: bool) -> &mut Self { self.render_state.keep_depth = keep; self }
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

/// Every stack of an immediate renderer. The last value of each one is the current one, used by the next draws:
/// pushing a value makes it the current one, and popping it restores the previous one.
///
/// [`push_mul`](PushFromLast::push_mul) and [`push_add`](PushFromLast::push_add) push a value relative to the current one:
/// `push_mul(local)` is `push_matrix(matrix() * local)`. The stack is the one of the type of the value.
///
/// # The stacks
///
/// | Stack | Value | Current | Replace | Push | Pop | Duplicate | Guard | Function | New draw call |
/// |---|---|---|---|---|---|---|---|---|---|
/// | Matrix | [`Matrix<F, 4, 4>`](Matrix) | `matrix()` | `set_matrix` | `push_matrix` | `pop_matrix` | `dup_matrix` | `scope_matrix` | `scope_matrix_fn` | yes |
/// | Viewport | [`Viewport`] | `viewport()` | `set_viewport` | `push_viewport` | `pop_viewport` | `dup_viewport` | `scope_viewport` | `scope_viewport_fn` | yes |
/// | Scissor | [`Scissor`] | `scissor()` | `set_scissor` | `push_scissor` | `pop_scissor` | `dup_scissor` | `scope_scissor` | `scope_scissor_fn` | yes |
/// | Sampler | [`Option<Sampler>`](Sampler) | `sampler()` | `set_sampler` | `push_sampler` | `pop_sampler` | `dup_sampler` | `scope_sampler` | `scope_sampler_fn` | yes |
/// | Shader, with its parameters | [`ShaderState`] | `shader()` | `set_shader` | `push_shader` | `pop_shader` | `dup_shader` | `scope_shader` | `scope_shader_fn` | yes |
/// | Color | [`Color`] | `color()` | `set_color` | `push_color` | `pop_color` | `dup_color` | `scope_color` | `scope_color_fn` | no |
/// | Blend mode | [`BlendMode`] | `blend_mode()` | `set_blend_mode` | `push_blend_mode` | `pop_blend_mode` | `dup_blend_mode` | `scope_blend_mode` | `scope_blend_mode_fn` | yes |
/// | What is done to the colors (opacity, tint, hue, saturation, contrast, brightness, white, black) | [`ColorMix`] | `color_mix()` | `set_color_mix` | `push_color_mix` | `pop_color_mix` | `dup_color_mix` | `scope_color_mix` | `scope_color_mix_fn` | no |
/// | Line thickness | [`LineThickness`] | `thickness()` | `set_thickness` | `push_thickness` | `pop_thickness` | `dup_thickness` | `scope_thickness` | `scope_thickness_fn` | no |
/// | Font | [`Font`] | `font()` | `set_font` | `push_font` | `pop_font` | `dup_font` | `scope_font` | `scope_font_fn` | no |
///
/// New draw call: changing the value may split the draw call in two. The color, the thickness and the font don't, so they are
/// cheap to change for each shape.
///
/// # The methods
///
/// For the color, the same for every stack:
///
/// - `push_color(color)`: the color becomes the current one, until it is popped. Only a [`ColorMix`] is added to
///   the previous one instead of hiding it.
/// - `pop_color()`: removes the current color and returns it. The first value of a stack is never removed: `None`.
/// - `dup_color()`: pushes a copy of the current color, to change it with `set_color` and pop it after.
/// - `set_color(color)`: replaces the current color, without pushing.
/// - `scope_color(color)`: pushes the color, popped when the returned guard is dropped. The guard derefs to the renderer.
/// - `scope_color_fn(color, |pen| ..)`: pushes the color during the function. The color, the thickness, the sampler, the font
///   and the blend mode have a shorter name for it: `with_color`, `with_thickness`, `with_sampler`, `with_font`, `with_blend_mode`.
///
/// Prefer the scopes: they always pop, even after a `return`, a `?` or a panic.
///
/// ```ignore
/// // Pushed and popped by hand
/// Draw.push_color(Color::RED);
/// Draw.circle().center(vec2(0., 0.)).radius(0.5); // red
/// Draw.pop_color();
///
/// // With a guard
/// {
///     let _red = Draw.scope_color(Color::RED);
///     let _moved = Draw.scope_matrix(Draw.matrix() * local);
///     Draw.circle().center(vec2(0., 0.)).radius(0.5); // red, and moved
/// } // both are popped here
///
/// // With a function
/// Draw.with_color(Color::RED, |pen| { pen.circle().center(vec2(0., 0.)).radius(0.5); });
/// ```
///
/// The value gives the stack, so the general traits also work on any of them: [`Push`], [`Pop`], [`Dup`] and `ScopeWith`
/// (ex: `Draw.push(Color::RED)`, `Draw.scope_with(&Color::RED)`).
///
/// # Not on a stack
///
/// The textures ([`ImmediateRendering::with_texture`]), the render target ([`ImmediateRendering::with_render_target`]) and the
/// depth test and cull mode of the [`RenderState`] ([`SetRenderState`]).
pub trait DrawStackExt<F: Float = float>:
    MatrixStackExt<F>
    + ViewportStackExtension<F>
    + ScissorStackExtension
    + ColorStackExtension
    + ColorMixStackExtension
    + BlendModeStackExtension
    + LineThicknessStackExtension<F>
    + SamplerStackExtension
    + ShaderStackExtension
    + FontStackExtension
{
}
impl<T, F: Float> DrawStackExt<F> for T where
    T: MatrixStackExt<F>
        + ViewportStackExtension<F>
        + ScissorStackExtension
        + ColorStackExtension
        + ColorMixStackExtension
        + BlendModeStackExtension
        + LineThicknessStackExtension<F>
        + SamplerStackExtension
        + ShaderStackExtension
        + FontStackExtension
{
}

/// The combined interface for building immediate geometry and setting its draw parameters.
///
/// The geometry is drawn with the current texture (see [`SetOptionalTexture::set_texture`]), sampled at the [`UV`] of each vertex
/// and multiplied by the vertex color. Without texture, the vertex color is used as is.
/// [`SetOptionalSampler::set_sampler`] overrides the texture's sampler for subsequent draw calls.
/// Passing `None` restores the use of each texture's sampler. The engine resets draw state each frame.
pub trait ImmediateRendering<F: Float = float, const N: usize = 3>: MeshExtend<N> + GetDrawParam<F> + SetDrawParam<F> {
    /// Draws with the texture inside `f`, then restores the previous texture.
    ///
    /// ```ignore
    /// Draw.with_texture(texture.clone_handle(), |pen| pen.geometry_indexed(&quad, &[0, 1, 2, 0, 2, 3]));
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
    /// Draw.with_render_target(target.clone_handle(), |pen| {
    ///     pen.clear_target(Color::BLACK);
    ///     pen.circle().center(vec2(0., 0.)).radius(0.5).color(Color::RED);
    /// });
    /// Draw.quad().rect(Rect2::NDC).with(Texture::from(&target));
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

/// Builds a reusable GPU mesh, to draw with [`Drawer::draw_mesh`].
pub trait MeshRenderer: GraphicsDrawer {
    /// Captures only the vertices and indices drawn inside `draw`, which starts with the current matrix, color (and its [`ColorMix`]) and thickness.
    /// Camera, texture, shader and other parameters are chosen when [`Drawer::draw_mesh`] is called.
    fn capture_mesh(&mut self, draw: impl FnOnce(&mut ImmediateRenderBuilder)) -> GMesh {
        let mut builder = ImmediateRenderBuilder::default();
        builder.set_matrix(self.matrix()).set_color(self.color()).set_color_mix(self.color_mix()).set_thickness(self.thickness()).set_font(self.font());
        draw(&mut builder);
        GMesh::from(&builder.render.geometry)
    }
}
impl<D: GraphicsDrawer> MeshRenderer for D {}

/// Immediate rendering with support for scoped draw parameter changes.
pub trait ImmediateStackableRendering<F: Float = float, const N: usize = 3>: ImmediateRendering<F, N> + DrawStackExt<F> {}
impl<T, F: Float, const N: usize> ImmediateStackableRendering<F, N> for T where T: ImmediateRendering<F, N> + DrawStackExt<F> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iterators_give_the_same_geometry_as_slices() {
        let vertices: Vec<Vertex> = (0..9).map(|i| Vertex::new().with_position(GVec3::new(i as Gfloat, 0., 0.))).collect();
        let indices: Vec<VertexIndex> = (0..9).collect();
        let mut builders: [ImmediateRenderBuilder; 3] = std::array::from_fn(|_| {
            let mut builder = ImmediateRenderBuilder::default();
            // The next indices are after these vertices.
            builder.geometry_indexed(&[Vertex::new(); 3], &[0, 1, 2]);
            builder
        });
        builders[0].geometry_indexed_with_textures([None; MAX_TEXTURES], &vertices, &indices);
        builders[1].extend_indexed_with_textures([None; MAX_TEXTURES], vertices.iter().copied(), 0..9);
        // Their number isn't known before they are read.
        let triangles = vertices.chunks_exact(3).map(|v| Triangle::new(v[0], v[1], v[2])).filter(|_| true);
        builders[2].triangles_with_textures([None; MAX_TEXTURES], triangles);
        for builder in &builders {
            assert_eq!(builder.render.geometry.vertices(), builders[0].render.geometry.vertices());
            assert_eq!(builder.render.geometry.indices(), (0..12).collect::<Vec<VertexIndex>>());
            assert_eq!(builder.render.draw_call.len(), builders[0].render.draw_call.len());
        }
    }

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
            rect: vec2(640., 480.).to_rect(),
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
    fn a_pushed_value_is_the_current_one_until_it_is_popped() {
        let mut builder = <ImmediateRenderBuilder>::default();
        let triangle = |builder: &mut ImmediateRenderBuilder| builder.geometry_indexed(&[Vertex::new(); 3], &[0, 1, 2]);
        let before = builder.matrix();
        let moved = before * 2.;

        triangle(&mut builder);
        builder.push_matrix(moved);
        assert_eq!(builder.matrix(), moved);
        triangle(&mut builder);
        assert_eq!(builder.pop_matrix(), Some(moved));
        assert_eq!(builder.matrix(), before);
        triangle(&mut builder);
        let matrices: Vec<_> = builder.render.draw_call.iter().map(|call| call.camera.matrix).collect();
        assert_eq!(matrices, [before, moved, before]);

        // Relative to the current one, in the order of the multiplication.
        let mut turn = Matrix::ZERO;
        turn[0][1] = 1.;
        let mut scale = Matrix::IDENTITY;
        scale[0][0] = 3.;
        builder.push_matrix(turn);
        PushFromLast::<_, Mat4>::push_mul(&mut builder, scale);
        assert_ne!(turn * scale, scale * turn);
        assert_eq!(builder.pop_matrix(), Some(turn * scale));
        assert_eq!(builder.pop_matrix(), Some(turn));

        // A setter replaces the last value: the one below it isn't changed.
        assert!(builder.dup_matrix());
        builder.set_matrix(moved);
        assert_eq!(builder.pop_matrix(), Some(moved));
        assert_eq!(builder.matrix(), before);
        assert_eq!(builder.pop_matrix(), None);
        assert_eq!(builder.matrix(), before);

        builder.push_sampler(Sampler::NEAREST);
        assert_eq!(builder.sampler(), Some(Sampler::NEAREST));
        assert_eq!(builder.pop_sampler(), Some(Some(Sampler::NEAREST)));
        assert_eq!(builder.sampler(), None);
    }

    #[test]
    fn the_color_and_the_thickness_are_stacks_that_never_split_a_draw_call() {
        let mut builder = <ImmediateRenderBuilder>::default();
        let triangle = |builder: &mut ImmediateRenderBuilder| builder.geometry_indexed(&[Vertex::new(); 3], &[0, 1, 2]);
        assert_eq!(builder.color(), Color::WHITE);
        triangle(&mut builder);
        builder.push_color(Color::RED);
        builder.push_thickness(0.5);
        triangle(&mut builder);
        assert_eq!((builder.color(), builder.thickness()), (Color::RED, 0.5));

        builder.set_color(Color::BLUE);
        builder.with_color(Color::GREEN, |b| assert_eq!(b.color(), Color::GREEN));
        // A guard pops when dropped, and derefs to the builder.
        {
            let mut pen = builder.scope_color(Color::YELLOW);
            assert_eq!(pen.color(), Color::YELLOW);
            let pen = pen.scope_thickness(2.);
            assert_eq!((pen.color(), pen.thickness()), (Color::YELLOW, 2.));
        }
        // The same with a function: any stack.
        hexga::log::ScopeWith::scope_fn_with(&mut builder, Color::CYAN, |pen| assert_eq!(pen.color(), Color::CYAN));
        builder.scope_color_fn(Color::CYAN, |pen| assert_eq!(pen.color(), Color::CYAN));
        let scissor = builder.scissor();
        builder.scope_scissor_fn(Rect2i::new(vector2(1, 2), vector2(3, 4)), |pen| assert_eq!(pen.scissor(), Rect2i::new(vector2(1, 2), vector2(3, 4))));
        assert_eq!(builder.scissor(), scissor);
        assert_eq!((builder.color(), builder.thickness()), (Color::BLUE, 0.5));
        assert_eq!(builder.pop_color(), Some(Color::BLUE));
        assert_eq!(builder.pop_thickness(), Some(0.5));
        assert_eq!((builder.color(), LineThickness(builder.thickness())), (Color::WHITE, LineThickness::initial()));
        triangle(&mut builder);
        assert_eq!(builder.render.draw_call.len(), 1);

        builder.push_color(Color::RED);
        builder.clear();
        assert_eq!(builder.color(), Color::WHITE);
        assert_eq!(builder.pop_color(), None);
    }

    #[test]
    fn a_parameter_set_to_its_value_or_restored_keeps_the_draw_call() {
        let mut builder = <ImmediateRenderBuilder>::default();
        let triangle = |builder: &mut ImmediateRenderBuilder| builder.geometry_indexed(&[Vertex::new(); 3], &[0, 1, 2]);
        triangle(&mut builder);
        builder.set_blend_mode(BlendMode::ALPHA);
        triangle(&mut builder);
        builder.set_blend_mode(BlendMode::ADDITIVE).set_blend_mode(BlendMode::ALPHA);
        triangle(&mut builder);
        assert_eq!(builder.render.draw_call.len(), 1);

        builder.set_blend_mode(BlendMode::ADDITIVE);
        triangle(&mut builder);
        builder.rotate_z(AngleOf::from_degree(90.));
        triangle(&mut builder);
        let calls = &builder.render.draw_call;
        assert_eq!(calls.len(), 3);
        assert_eq!(calls[1].render_state.blend_mode, BlendMode::ADDITIVE);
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
