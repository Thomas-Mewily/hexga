use super::*;

#[derive(Debug)]
pub struct ImmediateRenderBuilder<F: Float = float, const N: usize = 3> {
    pub render: ImmediateRender<F, N>,
    pub params: NonEmptyStack<DrawParam<F>>,
    /// The size of the window: the one of the viewport when drawing on it again, see [`SetRenderTarget`].
    pub window_size: Vec2i,

    pub(crate) matrix_stack: NonEmptyStack<Matrix<F, 4, 4>>,
    pub(crate) viewports_stack: NonEmptyStack<Viewport<F>>,
    pub(crate) scissor_stack: NonEmptyStack<Rect2i>,
}

impl<F: Float, const N: usize> Default for ImmediateRenderBuilder<F, N> {
    fn default() -> Self {
        Self {
            render: ___(),
            params: ___(),
            window_size: ___(),
            matrix_stack: NonEmptyStack::new(Matrix::IDENTITY),
            viewports_stack: NonEmptyStack::new(Viewport::default()),
            scissor_stack: NonEmptyStack::new(Rect2i::default()),
        }
    }
}

impl<F: Float, const N: usize> MeshExtend<N> for ImmediateRenderBuilder<F, N> {
    fn extend_indexed(&mut self, vertex: impl IntoIterator<Item = VertexOf<N>>, index: impl IntoIterator<Item = VertexIndex>) {
        self.ensure_immediate_draw_call();
        self.render.geometry.extend_indexed(vertex, index);
        self.update_last_draw_call();
    }
    fn geometry_indexed(&mut self, vertex: &[VertexOf<N>], index: &[VertexIndex]) {
        self.ensure_immediate_draw_call();
        self.render.geometry.geometry_indexed(vertex, index);
        self.update_last_draw_call();
    }
}

impl<F: Float, const N: usize> GetMatrix<F, 4, 4> for ImmediateRenderBuilder<F, N> {
    fn matrix(&self) -> Matrix<F, 4, 4> {
        self.params.camera.matrix()
    }
}
impl<F: Float, const N: usize> SetMatrix<F, 4, 4> for ImmediateRenderBuilder<F, N> {
    fn set_matrix(&mut self, matrix: Matrix<F, 4, 4>) -> &mut Self {
        self.map_draw_param(|p| p.camera.matrix = matrix);
        *self.matrix_stack.last_mut() = matrix;
        self
    }
}

impl<F: Float, const N: usize> GetCamera<F> for ImmediateRenderBuilder<F, N> {
    fn have_depth(&self) -> bool {
        self.params.camera.have_depth()
    }
}
impl<F: Float, const N: usize> SetCamera<F> for ImmediateRenderBuilder<F, N> {
    fn set_camera(&mut self, camera: Camera<F>) -> &mut Self {
        self.map_draw_param(|p| p.camera = camera);
        *self.matrix_stack.last_mut() = camera.matrix;
        self
    }
}

impl<F: Float, const N: usize> GetPosition<F, 3> for ImmediateRenderBuilder<F, N> {
    fn pos(&self) -> Vector3<F> {
        self.params.camera.pos()
    }
}
impl<F: Float, const N: usize> SetPosition<F, 3> for ImmediateRenderBuilder<F, N> {
    fn set_pos(&mut self, pos: Vector3<F>) -> bool {
        let mut applied = false;
        self.map_draw_param(|p| {
            applied = p.camera.set_pos(pos);
        });
        *self.matrix_stack.last_mut() = self.params.camera.matrix;
        applied
    }
}
impl<F: Float, const N: usize> GetScale<F, 3> for ImmediateRenderBuilder<F, N> {
    fn scale(&self) -> Vector3<F> {
        self.params.camera.scale()
    }
}
impl<F: Float, const N: usize> SetScale<F, 3> for ImmediateRenderBuilder<F, N> {
    fn set_scale(&mut self, scale: Vector3<F>) -> &mut Self {
        self.map_draw_param(|p| {
            p.camera.set_scale(scale);
        });
        *self.matrix_stack.last_mut() = self.params.camera.matrix;
        self
    }
}
impl<F: Float, const N: usize> RotateX<F> for ImmediateRenderBuilder<F, N> {
    fn rotate_x(&mut self, angle: AngleOf<F>) -> &mut Self {
        self.map_draw_param(|p| {
            p.camera.rotate_x(angle);
        });
        *self.matrix_stack.last_mut() = self.params.camera.matrix;
        self
    }
}
impl<F: Float, const N: usize> RotateY<F> for ImmediateRenderBuilder<F, N> {
    fn rotate_y(&mut self, angle: AngleOf<F>) -> &mut Self {
        self.map_draw_param(|p| {
            p.camera.rotate_y(angle);
        });
        *self.matrix_stack.last_mut() = self.params.camera.matrix;
        self
    }
}
impl<F: Float, const N: usize> RotateZ<F> for ImmediateRenderBuilder<F, N> {
    fn rotate_z(&mut self, angle: AngleOf<F>) -> &mut Self {
        self.map_draw_param(|p| {
            p.camera.rotate_z(angle);
        });
        *self.matrix_stack.last_mut() = self.params.camera.matrix;
        self
    }
}

impl<F: Float, const N: usize> GetViewport<F> for ImmediateRenderBuilder<F, N> {
    fn viewport(&self) -> Viewport<F> {
        self.params.viewport
    }
}
impl<F: Float, const N: usize> SetViewport<F> for ImmediateRenderBuilder<F, N> {
    fn set_viewport(&mut self, viewport: Viewport<F>) -> &mut Self {
        self.map_draw_param(|p| p.viewport = viewport);
        *self.viewports_stack.last_mut() = viewport;
        self
    }
}
impl<F: Float, const N: usize> GetScissor for ImmediateRenderBuilder<F, N> {
    fn scissor(&self) -> Rect2i {
        self.params.scissor
    }
}
impl<F: Float, const N: usize> SetScissor for ImmediateRenderBuilder<F, N> {
    fn set_scissor(&mut self, scissor: Rect2i) -> &mut Self {
        self.map_draw_param(|p| p.scissor = scissor);
        *self.scissor_stack.last_mut() = scissor;
        self
    }
}
impl<F: Float, const N: usize> GetRenderState for ImmediateRenderBuilder<F, N> {
    fn render_state(&self) -> RenderState { self.params.render_state }
}
impl<F: Float, const N: usize> SetRenderState for ImmediateRenderBuilder<F, N> {
    fn set_render_state(&mut self, state: RenderState) -> &mut Self {
        self.map_draw_param(|p| p.render_state = state); self
    }
    fn set_blend_mode(&mut self, mode: BlendMode) -> &mut Self {
        self.map_draw_param(|p| p.render_state.blend_mode = mode); self
    }
    fn set_depth_test(&mut self, test: DepthTest) -> &mut Self {
        self.map_draw_param(|p| p.render_state.depth_test = test); self
    }
    fn set_cull_mode(&mut self, mode: CullMode) -> &mut Self {
        self.map_draw_param(|p| p.render_state.cull_mode = mode); self
    }
}

impl<F: Float, const N: usize> GetOptionalSampler for ImmediateRenderBuilder<F, N> {
    fn sampler(&self) -> Option<Sampler> {
        self.params.sampler
    }
}
impl<F: Float, const N: usize> SetOptionalSampler for ImmediateRenderBuilder<F, N> {
    fn set_sampler(&mut self, sampler: impl Into<Option<Sampler>>) -> &mut Self {
        self.map_draw_param(|p| p.sampler = sampler.into());
        self
    }
}

impl<F: Float, const N: usize> GetOptionalTexture for ImmediateRenderBuilder<F, N> {
    fn textures(&self) -> SampledTextures {
        self.params.textures.clone()
    }
}
impl<F: Float, const N: usize> SetOptionalTexture for ImmediateRenderBuilder<F, N> {
    fn set_textures(&mut self, textures: SampledTextures) -> &mut Self {
        self.map_draw_param(|p| p.textures = textures);
        self
    }
    fn set_texture_at(&mut self, index: usize, texture: impl Into<Option<TextureSampled>>) -> &mut Self {
        self.map_draw_param(|p| p.textures[index] = texture.into());
        self
    }
}

impl<F: Float, const N: usize> GetOptionalShader for ImmediateRenderBuilder<F, N> {
    fn shader(&self) -> Option<Shader> {
        self.params.shader.clone()
    }
    fn shader_params(&self) -> ShaderParams {
        self.params.shader_params
    }
}
impl<F: Float, const N: usize> SetOptionalShader for ImmediateRenderBuilder<F, N> {
    fn set_shader(&mut self, shader: impl Into<Option<Shader>>) -> &mut Self {
        self.map_draw_param(|p| p.shader = shader.into());
        self
    }
    fn set_shader_params(&mut self, params: ShaderParams) -> &mut Self {
        self.map_draw_param(|p| p.shader_params = params);
        self
    }
}

impl<F: Float, const N: usize> GetRenderTarget for ImmediateRenderBuilder<F, N> {
    fn render_target(&self) -> Option<RenderTarget> {
        self.params.target.clone()
    }
}
impl<F: Float, const N: usize> SetRenderTarget for ImmediateRenderBuilder<F, N> {
    fn set_render_target(&mut self, target: impl Into<Option<RenderTarget>>) -> &mut Self {
        let target = target.into();
        let area = target.as_ref().map_or(self.window_size, RenderTarget::size).to_rect();
        self.map_draw_param(|p| p.target = target);
        self.set_viewport(Viewport { area: Rectangle2::new(area.pos.map_into(F::cast_from), area.size.map_into(F::cast_from)), ..___() });
        self.set_scissor(area)
    }
}
impl<F: Float, const N: usize> ClearRenderTarget for ImmediateRenderBuilder<F, N> {
    fn clear_target(&mut self, color: Color) -> &mut Self {
        self.push_draw_call(DrawGeometry::Clear(color))
    }
}

impl<F: Float, const N: usize> SetDrawParam<F> for ImmediateRenderBuilder<F, N> {
    fn set_draw_param(&mut self, param: DrawParam<F>) -> &mut Self {
        if self.params.last() == &param {
            return self;
        }
        self.update_last_draw_call();
        *self.params.last_mut() = param;
        self
    }
}
impl<F: Float, const N: usize> GetDrawParam<F> for ImmediateRenderBuilder<F, N> {}

impl<F: Float, const N: usize> ImmediateRenderBuilder<F, N> {
    fn ensure_immediate_draw_call(&mut self) {
        let param = self.params.last().clone();
        if let Some(last) = self.render.draw_call.last_mut() {
            if let DrawGeometry::Immediate(immediate) = &last.geometry {
                if immediate.is_empty() {
                    last.param = param;
                    return;
                }
                if last.param == param {
                    return;
                }
            }
        }

        let start = self.render.geometry.nb_vertex();
        let index_start = self.render.geometry.nb_index();
        self.render.draw_call.push(DrawCall {
            geometry: DrawGeometry::Immediate(DrawGeometryImmediate {
                vertices: Range { start, end: start },
                indices: Range {
                    start: index_start,
                    end: index_start,
                },
            }),
            param,
        });
    }

    fn update_last_draw_call(&mut self) {
        if let Some(DrawCall {
            geometry: DrawGeometry::Immediate(immediate),
            ..
        }) = self.render.draw_call.last_mut()
        {
            immediate.indices.end = self.render.geometry.nb_index();
            immediate.vertices.end = self.render.geometry.nb_vertex();
        }
    }

    fn pop_immediate_if_empty(&mut self) {
        if matches!(self.render.draw_call.last(), Some(DrawCall { geometry: DrawGeometry::Immediate(immediate), .. }) if immediate.is_empty()) {
            self.render.draw_call.pop();
        }
    }

    fn push_draw_call(&mut self, geometry: DrawGeometry<N>) -> &mut Self {
        self.update_last_draw_call();
        self.pop_immediate_if_empty();

        self.render.draw_call.push(DrawCall {
            geometry,
            param: self.params.last().clone(),
        });
        self
    }

    pub fn clear(&mut self) {
        self.render.clear();
        self.params = NonEmptyStack::new(___());
        self.matrix_stack = NonEmptyStack::new(Matrix::IDENTITY);
        self.viewports_stack = NonEmptyStack::new(___());
        self.scissor_stack = NonEmptyStack::new(___());
    }
}

impl<F: Float, const N: usize> MeshRenderer<F, N> for ImmediateRenderBuilder<F, N> {
    fn draw_mesh(&mut self, mesh: GMesh<N>) -> &mut Self {
        self.push_draw_call(DrawGeometry::Retain(mesh))
    }
}

/*
impl<const N: usize> DrawCallBuilder<N> for ImmediateRenderBuilder<N>
{
    fn set_param(&mut self, param: DrawParam)
    {
        if self.params.last() == &param
        {
            return;
        }

        self.update_last_draw_call();
        *self.params.last_mut() = param;
    }

    fn param(&self) -> DrawParam { self.params.last().clone() }
}
*/
/*
pub trait DrawCallBuilder<const N: usize = 3>: BuilderMesh<N> + DrawParamExtension + GetCamera
{
    fn param(&self) -> DrawParam { self.draw_param() }
    fn set_param(&mut self, param: DrawParam) -> &mut Self { self.set_draw_param(param) }
    fn map_draw_param<F, O>(&mut self, f: F) -> O where F: FnOnce(&mut DrawParam) -> O { self.map_draw_param(f) }
}
impl<S,const N: usize> DrawCallBuilder<N> for S where S: BuilderMesh<N> + DrawParamExtension + GetCamera {}
*/

/*
impl Builder for ImmediateRenderBuilder
{
    type Output = ImmediateRender;

    fn build(&self) -> Self::Output {

    }

    fn build_in(&self, dest: &mut Self::Output) {
        dest.draw_call.clear();
        dest.draw_call = self.draw_call
    }
}
*/
/*
impl RenderImmediate for ImmediateRenderBuilder
{

}

impl RenderImmediate for ImmediateRenderBuilder
{

}*/
