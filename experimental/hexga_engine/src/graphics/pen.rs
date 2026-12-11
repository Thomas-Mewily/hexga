use super::*;

singleton_zst!(
    /// Draws in the current frame, in immediate mode: meshes, with a camera, matrix, viewport, scissor, texture...
    pub struct Draw;
);

impl Draw {
    /// Draws a value using the current immediate renderer.
    pub fn draw<D: Drawable + ?Sized>(&mut self, drawable: &D) {
        drawable.draw_in(self);
    }
}

impl SingletonEmptyStruct for Draw {
    fn is_init() -> bool {
        GRAPHICS.try_get_mut().is_ok()
    }
}

impl MeshExtend for Draw {
    fn extend_indexed(&mut self, vertex: impl IntoIterator<Item = Vertex>, index: impl IntoIterator<Item = VertexIndex>) {
        GRAPHICS.get_mut().extend_indexed(vertex, index)
    }
    fn geometry_indexed(&mut self, vertex: &[vertex::VertexOf<3>], index: &[VertexIndex]) {
        GRAPHICS.get_mut().geometry_indexed(vertex, index);
    }
}

impl MeshRenderer for Draw {
    fn draw_mesh(&mut self, mesh: GMesh) -> &mut Self {
        GRAPHICS.get_mut().draw_mesh(mesh);
        self
    }
}

impl SetDrawParam for Draw {
    fn set_draw_param(&mut self, param: DrawParam) -> &mut Self {
        GRAPHICS.get_mut().set_draw_param(param);
        self
    }
}
impl GetDrawParam for Draw {
    fn draw_param(&self) -> DrawParam {
        GRAPHICS.get_mut().draw_param()
    }
}

impl GetMatrix<float, 4, 4> for Draw {
    fn matrix(&self) -> Matrix<float, 4, 4> {
        GRAPHICS.get_mut().matrix()
    }
}
impl SetMatrix<float, 4, 4> for Draw {
    fn set_matrix(&mut self, matrix: Matrix<float, 4, 4>) -> &mut Self {
        GRAPHICS.get_mut().set_matrix(matrix);
        self
    }
}

impl GetCamera for Draw {
    fn have_depth(&self) -> bool {
        GRAPHICS.get_mut().have_depth()
    }
}
impl SetCamera for Draw {
    fn set_camera(&mut self, camera: Camera) -> &mut Self {
        GRAPHICS.get_mut().set_camera(camera);
        self
    }
}

impl GetPosition for Draw {
    fn pos(&self) -> Vec3 {
        GRAPHICS.get_mut().pos()
    }
}
impl SetPosition for Draw {
    fn set_pos(&mut self, pos: Vec3) -> bool {
        GRAPHICS.get_mut().set_pos(pos)
    }
}
impl GetScale for Draw {
    fn scale(&self) -> Vec3 {
        GRAPHICS.get_mut().scale()
    }
}
impl SetScale for Draw {
    fn set_scale(&mut self, scale: Vec3) -> &mut Self {
        GRAPHICS.get_mut().set_scale(scale);
        self
    }
}

impl<T> Push<T> for Draw
where
    Graphics: Push<T>,
{
    type Output = <Graphics as Push<T>>::Output;
    fn push(&mut self, value: T) -> Self::Output {
        GRAPHICS.get_mut().push(value)
    }
}
impl<Output: ?Sized> Collection<Output> for Draw
where
    Graphics: Collection<Output>,
{
    type Ref<'a>
        = <Graphics as Collection<Output>>::Ref<'a>
    where
        Self: 'a,
        Output: 'a;
}

impl<Idx> CollectionIndex<Idx> for Draw
where
    Graphics: CollectionIndex<Idx>,
{
    type Output = <Graphics as CollectionIndex<Idx>>::Output;
    type Ref<'a>
        = <Graphics as CollectionIndex<Idx>>::Ref<'a>
    where
        Self: 'a,
        Self::Output: 'a;
}
impl Dup<Matrix<float, 4, 4>> for Draw {
    fn dup(&mut self) -> bool {
        Dup::<Matrix<float, 4, 4>>::dup(&mut *GRAPHICS.get_mut())
    }
}

impl Dup<Scissor> for Draw {
    fn dup(&mut self) -> bool {
        Dup::<Scissor>::dup(&mut *GRAPHICS.get_mut())
    }
}

impl Dup<Viewport> for Draw {
    fn dup(&mut self) -> bool {
        Dup::<Viewport>::dup(&mut *GRAPHICS.get_mut())
    }
}

impl<T> Pop<T> for Draw
where
    Graphics: Pop<T>,
{
    fn pop(&mut self) -> Option<T> {
        GRAPHICS.get_mut().pop()
    }
}

impl RotateX for Draw {
    fn rotate_x(&mut self, angle: Angle) -> &mut Self {
        GRAPHICS.get_mut().rotate_x(angle);
        self
    }
}
impl RotateY for Draw {
    fn rotate_y(&mut self, angle: Angle) -> &mut Self {
        GRAPHICS.get_mut().rotate_y(angle);
        self
    }
}
impl RotateZ for Draw {
    fn rotate_z(&mut self, angle: Angle) -> &mut Self {
        GRAPHICS.get_mut().rotate_z(angle);
        self
    }
}

impl GetViewport for Draw {
    fn viewport(&self) -> Viewport {
        GRAPHICS.get_mut().viewport()
    }
}
impl SetViewport for Draw {
    fn set_viewport(&mut self, viewport: Viewport) -> &mut Self {
        GRAPHICS.get_mut().set_viewport(viewport);
        self
    }
}
impl GetScissor for Draw {
    fn scissor(&self) -> Scissor {
        GRAPHICS.get_mut().scissor()
    }
}
impl SetScissor for Draw {
    fn set_scissor(&mut self, scissor: Scissor) -> &mut Self {
        GRAPHICS.get_mut().set_scissor(scissor);
        self
    }
}
impl GetOptionalTexture for Draw {
    fn textures(&self) -> SampledTextures {
        GRAPHICS.get_mut().textures()
    }
}
impl SetOptionalTexture for Draw {
    fn set_textures(&mut self, textures: SampledTextures) -> &mut Self {
        GRAPHICS.get_mut().set_textures(textures);
        self
    }
    fn set_texture_at(&mut self, index: usize, texture: impl Into<Option<TextureSampled>>) -> &mut Self {
        GRAPHICS.get_mut().set_texture_at(index, texture);
        self
    }
}

/*
impl SetBackgroundColor for Draw
{
    fn set_background_color(&mut self, color: Color) -> &mut Self
    {
        GRAPHICS.get_mut().set_background_color(color);
        self
    }
}
*/

impl GetOptionalSampler for Draw {
    fn sampler(&self) -> Option<Sampler> {
        GRAPHICS.get_mut().sampler()
    }
}
impl SetOptionalSampler for Draw {
    fn set_sampler(&mut self, sampler: impl Into<Option<Sampler>>) -> &mut Self {
        GRAPHICS.get_mut().set_sampler(sampler);
        self
    }
}

impl GetOptionalShader for Draw {
    fn shader(&self) -> Option<Shader> {
        GRAPHICS.get_mut().shader()
    }
    fn shader_params(&self) -> ShaderParams {
        GRAPHICS.get_mut().shader_params()
    }
}
impl SetOptionalShader for Draw {
    fn set_shader(&mut self, shader: impl Into<Option<Shader>>) -> &mut Self {
        GRAPHICS.get_mut().set_shader(shader);
        self
    }
    fn set_shader_params(&mut self, params: ShaderParams) -> &mut Self {
        GRAPHICS.get_mut().set_shader_params(params);
        self
    }
}

impl GetRenderTarget for Draw {
    fn render_target(&self) -> Option<RenderTarget> {
        GRAPHICS.get_mut().render_target()
    }
}
impl SetRenderTarget for Draw {
    fn set_render_target(&mut self, target: impl Into<Option<RenderTarget>>) -> &mut Self {
        GRAPHICS.get_mut().set_render_target(target);
        self
    }
}
impl ClearRenderTarget for Draw {
    fn clear_target(&mut self, color: Color) -> &mut Self {
        GRAPHICS.get_mut().clear_target(color);
        self
    }
}

impl GetRenderState for Draw {
    fn render_state(&self) -> RenderState { GRAPHICS.get_mut().render_state() }
}
impl SetRenderState for Draw {
    fn set_render_state(&mut self, state: RenderState) -> &mut Self { GRAPHICS.get_mut().set_render_state(state); self }
    fn set_blend_mode(&mut self, mode: BlendMode) -> &mut Self { GRAPHICS.get_mut().set_blend_mode(mode); self }
    fn set_depth_test(&mut self, test: DepthTest) -> &mut Self { GRAPHICS.get_mut().set_depth_test(test); self }
    fn set_cull_mode(&mut self, mode: CullMode) -> &mut Self { GRAPHICS.get_mut().set_cull_mode(mode); self }
}
