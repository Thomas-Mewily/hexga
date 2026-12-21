use super::*;

#[derive(Debug)]
pub struct ImmediateRenderBuilder<F: Float = float, const N: usize = 3> {
    pub render: ImmediateRender<F, N>,
    /// The parameters of the next draws that have no stack (the textures, the render state, the target...).
    ///
    /// The ones with a stack (the matrix, the viewport, the scissor, the sampler, the shader and the blend mode) are the tops of
    /// [`Self::stacks`]: their fields here are not read. See [`Self::param`].
    params: DrawParam<F>,
    /// The size of the window: the one of the viewport when drawing on it again, see [`SetRenderTarget`].
    pub window_size: Vec2i,
    /// The parameters (apart from the textures) may differ from the ones of the last draw call.
    ///
    /// While it is `false`, a geometry joins the last draw call after only comparing its textures: nothing is cloned.
    param_changed: bool,
    /// The top of each stack is its current value, see [`impl_stack!`].
    stacks: DrawStacks<F>,
}

/// The stacks of the renderer. The top of each one is the current value, and it is never empty: a pop never removes the
/// first value.
#[derive(Debug, Clone)]
struct DrawStacks<F: Float> {
    matrix: NonEmptyStack<Matrix<F, 4, 4>>,
    viewport: NonEmptyStack<Viewport<F>>,
    scissor: NonEmptyStack<Scissor>,
    sampler: NonEmptyStack<Option<Sampler>>,
    shader: NonEmptyStack<ShaderState>,
    blend_mode: NonEmptyStack<BlendMode>,
    /// The color and the thickness of the next shapes: they don't change the draw call.
    /// The wished color, without `color_mix`.
    color: NonEmptyStack<Color>,
    /// What is done to the color of the next shapes. A pushed mix is already added to the previous one.
    color_mix: NonEmptyStack<ColorMix>,
    thickness: NonEmptyStack<LineThickness<F>>,
    /// The font of the next texts: it doesn't change the draw call.
    font: NonEmptyStack<Font>,
}
impl<F: Float> Default for DrawStacks<F> {
    /// The values of [`DrawParam::default`], white, and [`LineThickness::default`].
    fn default() -> Self {
        let param = DrawParam::<F>::default();
        Self {
            matrix: NonEmptyStack::new(param.camera.matrix),
            viewport: NonEmptyStack::new(param.viewport),
            scissor: NonEmptyStack::new(param.scissor),
            sampler: NonEmptyStack::new(param.sampler),
            shader: NonEmptyStack::new(param.shader_state()),
            blend_mode: NonEmptyStack::new(param.render_state.blend_mode),
            color: NonEmptyStack::new(Color::WHITE),
            color_mix: ___(),
            thickness: ___(),
            font: NonEmptyStack::new(Font::default()),
        }
    }
}

/// A stack of values of the renderer, in `self.stacks.$stack`: its top is the current value, the same as the one of the getter
/// and of the setter. `$draw_call`: the value is a parameter of the draw calls, so changing it may need a new one.
macro_rules! impl_stack {
    ($value:ty, $stack:ident, $draw_call:literal, $mix:ident) => {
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
            #[inline]
            fn last<'a>(&'a self) -> Option<Self::Ref<'a>>
            where
                Self::Output: 'a,
            {
                Some(self.stacks.$stack.last())
            }
        }
        /// The current value.
        impl<F: Float, const N: usize> LastMut<$value> for ImmediateRenderBuilder<F, N> {
            #[inline]
            fn last_mut<'a>(&'a mut self) -> Option<Self::RefMut<'a>>
            where
                Self::OutputMut: 'a,
            {
                self.param_changed |= $draw_call;
                Some(self.stacks.$stack.last_mut())
            }
        }
        /// The value becomes the current one, until it is popped.
        impl<F: Float, const N: usize> Push<$value> for ImmediateRenderBuilder<F, N> {
            type Output = ();
            #[inline]
            fn push(&mut self, value: $value) {
                self.param_changed |= $draw_call;
                let value = self.$mix(value);
                self.stacks.$stack.push(value);
            }
            #[inline]
            fn push_dup(&mut self, copy: $value) {
                debug_assert!(
                    is_same(self.stacks.$stack.last(), &copy),
                    "push_dup: the copy must be the same as the last value"
                );
                self.param_changed |= $draw_call;
                self.stacks.$stack.push(copy);
            }
            #[inline]
            fn push_or_replace(&mut self, value: $value) -> Option<$value> {
                self.param_changed |= $draw_call;
                let value = self.$mix(value);
                self.stacks.$stack.push_or_replace(value)
            }
            #[inline]
            fn pop_or_restore(&mut self, replaced: Option<$value>) {
                self.param_changed |= $draw_call;
                self.stacks.$stack.pop_or_restore(replaced);
            }
        }
        impl<F: Float, const N: usize> DrawStack<$value> for ImmediateRenderBuilder<F, N> {
            #[inline]
            fn update_current<Func>(&mut self, f: Func) -> $value
            where
                Func: FnOnce(&$value) -> $value,
            {
                self.param_changed |= $draw_call;
                let current = self.stacks.$stack.last_mut();
                let value = f(current);
                std::mem::replace(current, value)
            }
        }
        /// Removes the current value and restores the previous one. `None` (and nothing changes) when only the first one is left.
        impl<F: Float, const N: usize> Pop<$value> for ImmediateRenderBuilder<F, N> {
            #[inline]
            fn pop(&mut self) -> Option<$value> {
                let value = self.stacks.$stack.pop()?;
                self.param_changed |= $draw_call;
                Some(value)
            }
        }
    };
}

/// Equal, or not comparable with itself (it contains a NaN).
fn is_same<T: PartialEq>(last: &T, copy: &T) -> bool {
    last == copy || !copy.eq(copy)
}

impl_stack!(Matrix<F, 4, 4>, matrix, true, unmixed);
impl_stack!(Viewport<F>, viewport, true, unmixed);
impl_stack!(Scissor, scissor, true, unmixed);
impl_stack!(Option<Sampler>, sampler, true, unmixed);
impl_stack!(ShaderState, shader, true, unmixed);
impl_stack!(BlendMode, blend_mode, true, unmixed);
impl_stack!(Color, color, false, unmixed);
impl_stack!(ColorMix, color_mix, false, added_mix);
impl_stack!(LineThickness<F>, thickness, false, unmixed);
impl_stack!(Font, font, false, unmixed);

impl<F: Float, const N: usize> ImmediateRenderBuilder<F, N> {
    /// What is pushed for a value: itself.
    fn unmixed<T>(&self, value: T) -> T {
        value
    }
    /// What is pushed for a mix: added to the current one.
    fn added_mix(&self, mix: ColorMix) -> ColorMix {
        self.color_mix().mix(mix)
    }
}

impl<F: Float, const N: usize> GetColorMix for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn color_mix(&self) -> ColorMix {
        *self.stacks.color_mix
    }
}
impl<F: Float, const N: usize> SetColorMix for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn set_color_mix(&mut self, mix: ColorMix) -> &mut Self {
        *self.stacks.color_mix = mix;
        self
    }
}
impl<F: Float, const N: usize> GetDrawColor for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn color(&self) -> Color {
        *self.stacks.color
    }
}
impl<F: Float, const N: usize> SetDrawColor for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn set_color(&mut self, color: Color) -> &mut Self {
        *self.stacks.color = color;
        self
    }
}
impl<F: Float, const N: usize> GetLineThickness<F> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn thickness(&self) -> F {
        self.stacks.thickness.0
    }
}
impl<F: Float, const N: usize> SetLineThickness<F> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn set_thickness(&mut self, thickness: F) -> &mut Self {
        *self.stacks.thickness = LineThickness(thickness);
        self
    }
}
impl<F: Float, const N: usize> GetFont for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn font(&self) -> Font {
        self.stacks.font.last().clone_handle()
    }
}
impl<F: Float, const N: usize> SetFont for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn set_font(&mut self, font: Font) -> &mut Self {
        *self.stacks.font.last_mut() = font;
        self
    }
}

impl<F: Float, const N: usize> Default for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn default() -> Self {
        Self {
            render: ___(),
            params: ___(),
            window_size: ___(),
            param_changed: true,
            stacks: ___(),
        }
    }
}

impl<F: Float, const N: usize> MeshExtend<N> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn extend_indexed(&mut self, vertex: impl IntoIterator<Item = VertexOf<N>>, index: impl IntoIterator<Item = VertexIndex>) {
        self.ensure_immediate_draw_call(None);
        self.render.geometry.extend_indexed(vertex, index);
        self.update_last_draw_call();
    }
    #[inline]
    fn geometry_indexed(&mut self, vertex: &[VertexOf<N>], index: &[VertexIndex]) {
        self.ensure_immediate_draw_call(None);
        self.render.geometry.geometry_indexed(vertex, index);
        self.update_last_draw_call();
    }
}

impl TexturedMeshExtend for ImmediateRenderBuilder {
    type Texture = TextureSampled;
    #[inline]
    fn geometry_indexed_with_textures(&mut self, textures: SampledTexturesRef<'_>, vertex: &[Vertex], index: &[VertexIndex]) {
        self.ensure_immediate_draw_call(Some(textures));
        self.render.geometry.geometry_indexed(vertex, index);
        self.update_last_draw_call();
    }
}
impl DrawerState for ImmediateRenderBuilder {
    type Sampler = Option<Sampler>;
    type Shader = ShaderState;
    type Mesh = GMesh;
    type Font = Font;
}
impl Drawer for ImmediateRenderBuilder {
    #[inline]
    fn draw_mesh(&mut self, mesh: GMesh) -> &mut Self {
        self.push_draw_call(DrawGeometry::Retain(mesh))
    }
}
impl DrawerText for ImmediateRenderBuilder {
    fn text_size(&self, text: &str, size: float) -> Vec2 {
        crate::draw::text_size(self, text, size)
    }
    fn draw_text(&mut self, text: &str, pos: Vec2, size: float) -> &mut Self {
        crate::draw::draw_text(self, text, pos, size);
        self
    }
}

/// Without a window: the window and the monitor are the size of the viewport.
impl<F: Float, const N: usize> GetUiResolution<F> for ImmediateRenderBuilder<F, N> {
    fn ui_resolution(&self) -> UiResolution<F> {
        UiResolution::from_viewport(self.viewport().rect.size, &self.matrix())
    }
}
impl<F: Float, const N: usize> GetMatrix<F, 4, 4> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn matrix(&self) -> Matrix<F, 4, 4> {
        *self.stacks.matrix
    }
}
impl<F: Float, const N: usize> SetMatrix<F, 4, 4> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn set_matrix(&mut self, matrix: Matrix<F, 4, 4>) -> &mut Self {
        self.set_top(|s| s.matrix.last_mut(), matrix);
        self
    }
}

impl<F: Float, const N: usize> GetCamera<F> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn have_depth(&self) -> bool {
        self.params.camera.depth
    }
}
impl<F: Float, const N: usize> SetCamera<F> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn set_camera(&mut self, camera: Camera<F>) -> &mut Self {
        self.change_camera(|c| *c = camera);
        self
    }
}

impl<F: Float, const N: usize> GetPosition<F, 3> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn pos(&self) -> Vector3<F> {
        self.stacks.matrix.pos()
    }
}
impl<F: Float, const N: usize> SetPosition<F, 3> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn set_pos(&mut self, pos: Vector3<F>) -> bool {
        self.change_camera(|c| c.set_pos(pos))
    }
}
impl<F: Float, const N: usize> GetScale<F, 3> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn scale(&self) -> Vector3<F> {
        self.stacks.matrix.scale()
    }
}
impl<F: Float, const N: usize> SetScale<F, 3> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn set_scale(&mut self, scale: Vector3<F>) -> &mut Self {
        self.change_camera(|c| {
            c.set_scale(scale);
        });
        self
    }
}
impl<F: Float, const N: usize> RotateX<F> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn rotate_x(&mut self, angle: AngleOf<F>) -> &mut Self {
        self.change_camera(|c| {
            c.rotate_x(angle);
        });
        self
    }
}
impl<F: Float, const N: usize> RotateY<F> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn rotate_y(&mut self, angle: AngleOf<F>) -> &mut Self {
        self.change_camera(|c| {
            c.rotate_y(angle);
        });
        self
    }
}
impl<F: Float, const N: usize> RotateZ<F> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn rotate_z(&mut self, angle: AngleOf<F>) -> &mut Self {
        self.change_camera(|c| {
            c.rotate_z(angle);
        });
        self
    }
}

impl<F: Float, const N: usize> GetViewport<F> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn viewport(&self) -> Viewport<F> {
        *self.stacks.viewport
    }
}
impl<F: Float, const N: usize> SetViewport<F> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn set_viewport(&mut self, viewport: Viewport<F>) -> &mut Self {
        self.set_top(|s| s.viewport.last_mut(), viewport);
        self
    }
}
impl<F: Float, const N: usize> GetScissor for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn scissor(&self) -> Rect2i {
        *self.stacks.scissor
    }
}
impl<F: Float, const N: usize> SetScissor for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn set_scissor(&mut self, scissor: Rect2i) -> &mut Self {
        self.set_top(|s| s.scissor.last_mut(), scissor);
        self
    }
}
impl<F: Float, const N: usize> GetRenderState for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn render_state(&self) -> RenderState { RenderState { blend_mode: *self.stacks.blend_mode, ..self.params.render_state } }
}
impl<F: Float, const N: usize> SetRenderState for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn set_render_state(&mut self, state: RenderState) -> &mut Self {
        // The blend mode has a stack: the field of `params` is not read.
        let blend_mode = self.params.render_state.blend_mode;
        self.set_param(|p| &mut p.render_state, RenderState { blend_mode, ..state });
        self.set_blend_mode(state.blend_mode)
    }
    #[inline]
    fn set_blend_mode(&mut self, mode: BlendMode) -> &mut Self {
        self.set_top(|s| s.blend_mode.last_mut(), mode);
        self
    }
    #[inline]
    fn set_depth_test(&mut self, test: DepthTest) -> &mut Self {
        self.set_param(|p| &mut p.render_state.depth_test, test);
        self
    }
    #[inline]
    fn set_cull_mode(&mut self, mode: CullMode) -> &mut Self {
        self.set_param(|p| &mut p.render_state.cull_mode, mode);
        self
    }
}

impl<F: Float, const N: usize> GetOptionalSampler for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn sampler(&self) -> Option<Sampler> {
        *self.stacks.sampler
    }
}
impl<F: Float, const N: usize> SetOptionalSampler for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn set_sampler(&mut self, sampler: impl Into<Option<Sampler>>) -> &mut Self {
        self.set_top(|s| s.sampler.last_mut(), sampler.into());
        self
    }
}

impl<F: Float, const N: usize> GetOptionalTexture for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn textures(&self) -> SampledTextures {
        self.params.textures.each_ref().map(CloneHandle::clone_handle)
    }
}
/// The textures don't mark the parameters as changed: the next geometry compares them with the ones of the last draw call.
impl<F: Float, const N: usize> SetOptionalTexture for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn set_textures(&mut self, textures: SampledTextures) -> &mut Self {
        self.params.textures = textures;
        self
    }
    #[inline]
    fn set_texture_at(&mut self, index: usize, texture: impl Into<Option<TextureSampled>>) -> &mut Self {
        self.params.textures[index] = texture.into();
        self
    }
}

impl<F: Float, const N: usize> GetOptionalShader for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn shader(&self) -> Option<Shader> {
        self.stacks.shader.shader.clone_handle()
    }
    #[inline]
    fn shader_params(&self) -> ShaderParams {
        self.stacks.shader.params
    }
}
impl<F: Float, const N: usize> SetOptionalShader for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn set_shader(&mut self, shader: impl Into<Option<Shader>>) -> &mut Self {
        self.set_top(|s| &mut s.shader.last_mut().shader, shader.into());
        self
    }
    #[inline]
    fn set_shader_params(&mut self, params: ShaderParams) -> &mut Self {
        self.set_top(|s| &mut s.shader.last_mut().params, params);
        self
    }
}

impl<F: Float, const N: usize> GetRenderTarget for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn render_target(&self) -> Option<RenderTarget> {
        self.params.target.clone_handle()
    }
}
impl<F: Float, const N: usize> SetRenderTarget for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn set_render_target(&mut self, target: impl Into<Option<RenderTarget>>) -> &mut Self {
        let target = target.into();
        let area = target.as_ref().map_or(self.window_size, RenderTarget::size).to_rect();
        self.set_param(|p| &mut p.target, target);
        self.set_viewport(Viewport { rect: Rectangle2::new(area.pos.map_into(F::cast_from), area.size.map_into(F::cast_from)), ..___() });
        self.set_scissor(area)
    }
}
impl<F: Float, const N: usize> ClearRenderTarget for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn clear_target(&mut self, color: Color) -> &mut Self {
        self.push_draw_call(DrawGeometry::Clear(color))
    }
}

impl<F: Float, const N: usize> SetDrawParam<F> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn set_draw_param(&mut self, param: DrawParam<F>) -> &mut Self {
        if self.param() != param {
            let stacks = &mut self.stacks;
            *stacks.matrix = param.camera.matrix;
            *stacks.viewport = param.viewport;
            *stacks.scissor = param.scissor;
            *stacks.sampler = param.sampler;
            *stacks.shader = param.shader_state();
            *stacks.blend_mode = param.render_state.blend_mode;
            self.params = param;
            self.param_changed = true;
        }
        self
    }
}
impl<F: Float, const N: usize> GetDrawParam<F> for ImmediateRenderBuilder<F, N> {
    #[inline]
    fn draw_param(&self) -> DrawParam<F> {
        self.param()
    }
}

impl<F: Float, const N: usize> ImmediateRenderBuilder<F, N> {
    /// The parameters of the next draws: the ones without stack, and the top of each stack.
    fn param(&self) -> DrawParam<F> {
        let stacks = &self.stacks;
        let shader = stacks.shader.last();
        DrawParam {
            camera: Camera { matrix: *stacks.matrix, depth: self.params.camera.depth },
            viewport: *stacks.viewport,
            scissor: *stacks.scissor,
            sampler: *stacks.sampler,
            shader: shader.shader.clone_handle(),
            shader_params: shader.params,
            render_state: self.render_state(),
            ..self.params.clone()
        }
    }

    /// Sets a parameter of the next draws that has no stack: nothing changes if it already has this value.
    fn set_param<T: PartialEq>(&mut self, field: impl FnOnce(&mut DrawParam<F>) -> &mut T, value: T) {
        let field = field(&mut self.params);
        if *field != value {
            *field = value;
            self.param_changed = true;
        }
    }

    /// Replaces the current value of a stack of a parameter of the draw calls: nothing changes if it already has this value.
    fn set_top<T: PartialEq>(&mut self, top: impl FnOnce(&mut DrawStacks<F>) -> &mut T, value: T) {
        let top = top(&mut self.stacks);
        if *top != value {
            *top = value;
            self.param_changed = true;
        }
    }

    /// Changes the camera of the next draws: its matrix is the top of the matrix stack.
    fn change_camera<O>(&mut self, change: impl FnOnce(&mut Camera<F>) -> O) -> O {
        let before = Camera { matrix: *self.stacks.matrix, depth: self.params.camera.depth };
        let mut camera = before;
        let output = change(&mut camera);
        if camera != before {
            *self.stacks.matrix = camera.matrix;
            self.params.camera.depth = camera.depth;
            self.param_changed = true;
        }
        output
    }

    /// Makes the last draw call the one of the next geometry: immediate, with the parameters of the next draws, and with
    /// `textures` (`None`: the textures of the next draws).
    ///
    /// While the parameters don't change (see [`Self::param_changed`]), only the textures are compared: nothing is cloned.
    fn ensure_immediate_draw_call(&mut self, textures: Option<SampledTexturesRef<'_>>) {
        let current = self.params.textures.each_ref().map(Option::as_ref);
        if !self.param_changed
            && let Some(DrawCall { geometry: DrawGeometry::Immediate(_), param }) = self.render.draw_call.last()
            && match textures {
                Some(textures) => same_textures(&param.textures, textures),
                None => same_textures(&param.textures, current),
            }
        {
            return;
        }

        // The parameters changed: once for each draw call.
        let mut param = self.param();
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
            param: self.param(),
        });
        self
    }

    pub fn clear(&mut self) {
        self.render.clear();
        self.params = ___();
        self.param_changed = true;
        self.stacks = ___();
    }
}

/// The same textures, compared without cloning them.
fn same_textures(textures: &SampledTextures, other: SampledTexturesRef<'_>) -> bool {
    textures.iter().zip(other).all(|(texture, other)| texture.as_ref() == other)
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

/// Pushes a value of a stack (a color, a matrix, a [`LineThickness`]...) for the scope: `builder.scope_fn_with(Color::RED, |pen| ...)`,
/// or with a guard: `builder.scope_with(&Color::RED)`.
impl<T: Clone, F: Float, const N: usize> hexga::log::ScopeWith<T> for ImmediateRenderBuilder<F, N>
where
    Self: Push<T> + Pop<T>,
{
    type Scope<'a>
        = ScopePush<&'a mut Self, Self, T>
    where
        Self: 'a;

    #[inline]
    fn scope_with(&mut self, value: &T) -> Self::Scope<'_> {
        ScopePush::new(self, value.clone())
    }
}
