use super::*;

#[derive(Debug)]
pub struct ImmediateRenderBuilder<F: Float = float, const N: usize = 3> {
    pub render: ImmediateRender<F, N>,
    /// The parameters of the next draws: changed with the setters, so that the next geometry knows if it needs a new draw call.
    pub(crate) params: NonEmptyStack<DrawParam<F>>,
    /// The size of the window: the one of the viewport when drawing on it again, see [`SetRenderTarget`].
    pub window_size: Vec2i,
    /// The parameters (apart from the textures) may differ from the ones of the last draw call.
    ///
    /// While it is `false`, a geometry joins the last draw call after only comparing its textures: nothing is cloned.
    param_changed: bool,

    /// The color and the thickness of the next shapes: they don't change the draw call.
    color: Color,
    thickness: LineThickness<F>,

    /// What each stack restores when its current value is popped. The current values are in [`Self::params`], [`Self::color`] and [`Self::thickness`].
    saved: SavedStacks<F>,
}

/// The values below the current one of each stack, see [`impl_stack!`].
#[derive(Debug)]
struct SavedStacks<F: Float> {
    matrix: Vec<Matrix<F, 4, 4>>,
    viewport: Vec<Viewport<F>>,
    scissor: Vec<Scissor>,
    sampler: Vec<Option<Sampler>>,
    color: Vec<Color>,
    thickness: Vec<LineThickness<F>>,
}
impl<F: Float> Default for SavedStacks<F> {
    fn default() -> Self {
        Self { matrix: ___(), viewport: ___(), scissor: ___(), sampler: ___(), color: ___(), thickness: ___() }
    }
}

/// A stack of values, whose last one is the current one of the renderer: `$current`, the same as the one of the getter and of the setter.
macro_rules! impl_stack {
    ($value:ty, $saved:ident, |$this:ident| $current:expr, |$this_mut:ident| $current_mut:expr) => {
        impl<F: Float, const N: usize> Collection<$value> for ImmediateRenderBuilder<F, N> {
            type Ref<'a>
                = &'a $value
            where
                Self: 'a,
                $value: 'a;
        }
        impl<F: Float, const N: usize> CollectionMut<$value> for ImmediateRenderBuilder<F, N> {
            type RefMut<'a>
                = &'a mut $value
            where
                Self: 'a,
                $value: 'a;
        }
        impl<F: Float, const N: usize> CollectionIndex<$value> for ImmediateRenderBuilder<F, N> {
            type Output = $value;
            type Ref<'a>
                = &'a $value
            where
                Self: 'a;
        }
        impl<F: Float, const N: usize> CollectionIndexMut<$value> for ImmediateRenderBuilder<F, N> {
            type OutputMut = $value;
            type RefMut<'a>
                = &'a mut $value
            where
                Self: 'a;
        }
        /// The current value.
        impl<F: Float, const N: usize> Last<$value> for ImmediateRenderBuilder<F, N> {
            fn last<'a>(&'a self) -> Option<Self::Ref<'a>>
            where
                Self::Output: 'a,
            {
                let $this = self;
                Some($current)
            }
        }
        /// The current value.
        impl<F: Float, const N: usize> LastMut<$value> for ImmediateRenderBuilder<F, N> {
            fn last_mut<'a>(&'a mut self) -> Option<Self::RefMut<'a>>
            where
                Self::OutputMut: 'a,
            {
                let $this_mut = self;
                Some($current_mut)
            }
        }
        /// The value becomes the current one, until it is popped.
        impl<F: Float, const N: usize> Push<$value> for ImmediateRenderBuilder<F, N> {
            type Output = ();
            fn push(&mut self, value: $value) {
                let $this_mut = &mut *self;
                let previous = std::mem::replace($current_mut, value);
                self.saved.$saved.push(previous);
            }
        }
        /// Removes the current value and restores the previous one. `None` (and nothing changes) when only the first one is left.
        impl<F: Float, const N: usize> Pop<$value> for ImmediateRenderBuilder<F, N> {
            fn pop(&mut self) -> Option<$value> {
                let previous = self.saved.$saved.pop()?;
                let $this_mut = &mut *self;
                Some(std::mem::replace($current_mut, previous))
            }
        }
    };
}
impl_stack!(Matrix<F, 4, 4>, matrix, |this| &this.params.last().camera.matrix, |this| &mut this.change_params().camera.matrix);
impl_stack!(Viewport<F>, viewport, |this| &this.params.last().viewport, |this| &mut this.change_params().viewport);
impl_stack!(Scissor, scissor, |this| &this.params.last().scissor, |this| &mut this.change_params().scissor);
impl_stack!(Option<Sampler>, sampler, |this| &this.params.last().sampler, |this| &mut this.change_params().sampler);
impl_stack!(Color, color, |this| &this.color, |this| &mut this.color);
impl_stack!(LineThickness<F>, thickness, |this| &this.thickness, |this| &mut this.thickness);

impl<F: Float, const N: usize> GetDrawColor for ImmediateRenderBuilder<F, N> {
    fn color(&self) -> Color {
        self.color
    }
}
impl<F: Float, const N: usize> SetDrawColor for ImmediateRenderBuilder<F, N> {
    fn set_color(&mut self, color: Color) -> &mut Self {
        self.color = color;
        self
    }
}
impl<F: Float, const N: usize> GetLineThickness<F> for ImmediateRenderBuilder<F, N> {
    fn thickness(&self) -> F {
        self.thickness.0
    }
}
impl<F: Float, const N: usize> SetLineThickness<F> for ImmediateRenderBuilder<F, N> {
    fn set_thickness(&mut self, thickness: F) -> &mut Self {
        self.thickness = LineThickness(thickness);
        self
    }
}

impl<F: Float, const N: usize> Default for ImmediateRenderBuilder<F, N> {
    fn default() -> Self {
        Self {
            render: ___(),
            params: ___(),
            window_size: ___(),
            param_changed: true,
            color: Color::WHITE,
            thickness: ___(),
            saved: ___(),
        }
    }
}

impl<F: Float, const N: usize> MeshExtend<N> for ImmediateRenderBuilder<F, N> {
    fn extend_indexed(&mut self, vertex: impl IntoIterator<Item = VertexOf<N>>, index: impl IntoIterator<Item = VertexIndex>) {
        self.ensure_immediate_draw_call(None);
        self.render.geometry.extend_indexed(vertex, index);
        self.update_last_draw_call();
    }
    fn geometry_indexed(&mut self, vertex: &[VertexOf<N>], index: &[VertexIndex]) {
        self.ensure_immediate_draw_call(None);
        self.render.geometry.geometry_indexed(vertex, index);
        self.update_last_draw_call();
    }
}

impl<F: Float, const N: usize> MeshExtendTextured<N> for ImmediateRenderBuilder<F, N> {
    fn geometry_indexed_with_textures(&mut self, textures: SampledTexturesRef<'_>, vertex: &[VertexOf<N>], index: &[VertexIndex]) {
        self.ensure_immediate_draw_call(Some(textures));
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
        self.set_param(|p| &mut p.camera.matrix, matrix);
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
        self.change_camera(|c| *c = camera);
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
        self.change_camera(|c| c.set_pos(pos))
    }
}
impl<F: Float, const N: usize> GetScale<F, 3> for ImmediateRenderBuilder<F, N> {
    fn scale(&self) -> Vector3<F> {
        self.params.camera.scale()
    }
}
impl<F: Float, const N: usize> SetScale<F, 3> for ImmediateRenderBuilder<F, N> {
    fn set_scale(&mut self, scale: Vector3<F>) -> &mut Self {
        self.change_camera(|c| {
            c.set_scale(scale);
        });
        self
    }
}
impl<F: Float, const N: usize> RotateX<F> for ImmediateRenderBuilder<F, N> {
    fn rotate_x(&mut self, angle: AngleOf<F>) -> &mut Self {
        self.change_camera(|c| {
            c.rotate_x(angle);
        });
        self
    }
}
impl<F: Float, const N: usize> RotateY<F> for ImmediateRenderBuilder<F, N> {
    fn rotate_y(&mut self, angle: AngleOf<F>) -> &mut Self {
        self.change_camera(|c| {
            c.rotate_y(angle);
        });
        self
    }
}
impl<F: Float, const N: usize> RotateZ<F> for ImmediateRenderBuilder<F, N> {
    fn rotate_z(&mut self, angle: AngleOf<F>) -> &mut Self {
        self.change_camera(|c| {
            c.rotate_z(angle);
        });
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
        self.set_param(|p| &mut p.viewport, viewport);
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
        self.set_param(|p| &mut p.scissor, scissor);
        self
    }
}
impl<F: Float, const N: usize> GetRenderState for ImmediateRenderBuilder<F, N> {
    fn render_state(&self) -> RenderState { self.params.render_state }
}
impl<F: Float, const N: usize> SetRenderState for ImmediateRenderBuilder<F, N> {
    fn set_render_state(&mut self, state: RenderState) -> &mut Self {
        self.set_param(|p| &mut p.render_state, state);
        self
    }
    fn set_blend_mode(&mut self, mode: BlendMode) -> &mut Self {
        self.set_param(|p| &mut p.render_state.blend_mode, mode);
        self
    }
    fn set_depth_test(&mut self, test: DepthTest) -> &mut Self {
        self.set_param(|p| &mut p.render_state.depth_test, test);
        self
    }
    fn set_cull_mode(&mut self, mode: CullMode) -> &mut Self {
        self.set_param(|p| &mut p.render_state.cull_mode, mode);
        self
    }
}

impl<F: Float, const N: usize> GetOptionalSampler for ImmediateRenderBuilder<F, N> {
    fn sampler(&self) -> Option<Sampler> {
        self.params.sampler
    }
}
impl<F: Float, const N: usize> SetOptionalSampler for ImmediateRenderBuilder<F, N> {
    fn set_sampler(&mut self, sampler: impl Into<Option<Sampler>>) -> &mut Self {
        self.set_param(|p| &mut p.sampler, sampler.into());
        self
    }
}

impl<F: Float, const N: usize> GetOptionalTexture for ImmediateRenderBuilder<F, N> {
    fn textures(&self) -> SampledTextures {
        self.params.textures.clone()
    }
}
/// The textures don't mark the parameters as changed: the next geometry compares them with the ones of the last draw call.
impl<F: Float, const N: usize> SetOptionalTexture for ImmediateRenderBuilder<F, N> {
    fn set_textures(&mut self, textures: SampledTextures) -> &mut Self {
        self.params.last_mut().textures = textures;
        self
    }
    fn set_texture_at(&mut self, index: usize, texture: impl Into<Option<TextureSampled>>) -> &mut Self {
        self.params.last_mut().textures[index] = texture.into();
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
        self.set_param(|p| &mut p.shader, shader.into());
        self
    }
    fn set_shader_params(&mut self, params: ShaderParams) -> &mut Self {
        self.set_param(|p| &mut p.shader_params, params);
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
        self.set_param(|p| &mut p.target, target);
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
        if self.params.last() != &param {
            *self.params.last_mut() = param;
            self.param_changed = true;
        }
        self
    }
}
impl<F: Float, const N: usize> GetDrawParam<F> for ImmediateRenderBuilder<F, N> {
    fn draw_param(&self) -> DrawParam<F> {
        self.params.last().clone()
    }
}

impl<F: Float, const N: usize> ImmediateRenderBuilder<F, N> {
    /// Sets a parameter of the next draws: nothing changes if it already has this value.
    fn set_param<T: PartialEq>(&mut self, field: impl FnOnce(&mut DrawParam<F>) -> &mut T, value: T) {
        let field = field(self.params.last_mut());
        if *field != value {
            *field = value;
            self.param_changed = true;
        }
    }

    /// The parameters of the next draws, to change them: the next geometry compares them with the ones of the last draw call.
    fn change_params(&mut self) -> &mut DrawParam<F> {
        self.param_changed = true;
        self.params.last_mut()
    }

    /// Changes the camera of the next draws.
    fn change_camera<O>(&mut self, change: impl FnOnce(&mut Camera<F>) -> O) -> O {
        let camera = &mut self.params.last_mut().camera;
        let before = *camera;
        let output = change(camera);
        if *camera != before {
            self.param_changed = true;
        }
        output
    }

    /// Makes the last draw call the one of the next geometry: immediate, with the parameters of the next draws, and with
    /// `textures` (`None`: the textures of the next draws).
    ///
    /// While the parameters don't change (see [`Self::param_changed`]), only the textures are compared: nothing is cloned.
    fn ensure_immediate_draw_call(&mut self, textures: Option<SampledTexturesRef<'_>>) {
        let current = self.params.last();
        if !self.param_changed
            && let Some(DrawCall { geometry: DrawGeometry::Immediate(_), param }) = self.render.draw_call.last()
            && match textures {
                Some(textures) => same_textures(&param.textures, textures),
                None => param.textures == current.textures,
            }
        {
            return;
        }

        // The parameters changed: once for each draw call.
        let mut param = current.clone();
        if let Some(textures) = textures {
            param.textures = textures.map(|texture| texture.map(CloneHandle::clone_handle));
        }
        self.param_changed = false;
        if let Some(DrawCall { geometry: DrawGeometry::Immediate(immediate), param: last }) = self.render.draw_call.last_mut()
            && (immediate.is_empty() || *last == param)
        {
            *last = param;
            return;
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
        self.param_changed = true;
        self.color = Color::WHITE;
        self.thickness = ___();
        self.saved = ___();
    }
}

/// The same textures, compared without cloning them.
fn same_textures(textures: &SampledTextures, other: SampledTexturesRef<'_>) -> bool {
    textures.iter().zip(other).all(|(texture, other)| texture.as_ref() == other)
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
