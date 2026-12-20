use super::*;
use crate::guard::GuardedMut;
use std::cell::RefCell;

singleton_zst!(
    /// Draws in the current frame, in immediate mode: meshes, with a camera, matrix, viewport, scissor, texture...
    ///
    /// The draw of a frame is in a [`Draw::batch`] by default (`batch_draw` in the `GpuParam`): the graphics are locked once.
    /// Outside of a batch, each call locks them.
    pub struct Draw;
);

/// The graphics, locked.
type GraphicsGuard = <SingletonOptionMutex<Graphics> as GuardedMut<Graphics>>::GuardMut<'static>;

thread_local! {
    /// The graphics locked by the [`Draw::batch`] running on this thread: the [`Draw`] calls of this thread use them.
    static BATCH: RefCell<Option<GraphicsGuard>> = const { RefCell::new(None) };
}

/// Scoped stacks: the guard holds `Draw` itself (no borrow), so `let _red = Draw.scope_color(Color::RED);` lives until
/// the end of the block.
impl Draw {
    /// Pushes a color until the guard is dropped. With a function instead: [`SetDrawColor::with_color`].
    ///
    /// ```ignore
    /// {
    ///     let _red = Draw.scope_color(Color::RED);
    ///     Draw.circle(vec2(0., 0.), 0.5); // red
    /// } // popped here
    /// ```
    #[must_use = "the color is popped when the guard is dropped"]
    pub fn scope_color(self, color: Color) -> StackScope<Draw, Draw, Color> {
        StackScope::new(self, color)
    }
    /// Pushes a thickness until the guard is dropped.
    #[must_use = "the thickness is popped when the guard is dropped"]
    pub fn scope_thickness(self, thickness: float) -> StackScope<Draw, Draw, LineThickness> {
        StackScope::new(self, LineThickness(thickness))
    }
    /// Pushes a value of any stack (a matrix, a sampler, a font...) until the guard is dropped.
    #[must_use = "the value is popped when the guard is dropped"]
    pub fn scope_push<T>(self, value: T) -> StackScope<Draw, Draw, T>
    where
        Graphics: Push<T> + Pop<T>,
    {
        StackScope::new(self, value)
    }

    /// Draws a value using the current immediate renderer, in a [`Self::batch`]: the graphics are locked once.
    pub fn draw<D: Drawable + ?Sized>(&mut self, drawable: &D) {
        self.batch(|draw| drawable.draw_in(draw));
    }

    /// Draws with the graphics locked once for the whole closure, instead of once for each call: for many draws.
    ///
    /// Inside, `draw` and [`Draw`] are the same: both draw in the batch.
    ///
    /// ```ignore
    /// Draw.batch(|draw| {
    ///     for bunny in &bunnies {
    ///         bunny.rect.with(&texture).with(bunny.color).draw_in(draw);
    ///     }
    /// });
    /// ```
    ///
    /// The other threads that draw wait for the end of the batch.
    pub fn batch<O>(&mut self, f: impl FnOnce(&mut Draw) -> O) -> O {
        if BATCH.with_borrow(Option::is_some) {
            // Already in a batch.
            return f(self);
        }
        /// Unlocks the graphics at the end of the batch, even if it panics.
        struct EndBatch;
        impl Drop for EndBatch {
            fn drop(&mut self) {
                drop(BATCH.take());
            }
        }
        BATCH.set(Some(GRAPHICS.get_mut()));
        let _end = EndBatch;
        f(self)
    }

    /// Runs `f` with the graphics: the ones of the running [`Self::batch`], else locked for the call.
    fn with<O>(f: impl FnOnce(&mut Graphics) -> O) -> O {
        BATCH.with_borrow_mut(|batch| match batch {
            Some(graphics) => f(graphics),
            None => f(&mut GRAPHICS.get_mut()),
        })
    }
}

impl SingletonIsInit for Draw {
    fn is_init() -> bool {
        // Locked by this thread when it is in a batch.
        BATCH.with_borrow(Option::is_some) || GRAPHICS.try_get_mut().is_ok()
    }
}

impl MeshExtend for Draw {
    fn extend_indexed(&mut self, vertex: impl IntoIterator<Item = Vertex>, index: impl IntoIterator<Item = VertexIndex>) {
        Self::with(|g| g.extend_indexed(vertex, index))
    }
    fn geometry_indexed(&mut self, vertex: &[vertex::VertexOf<3>], index: &[VertexIndex]) {
        Self::with(|g| g.geometry_indexed(vertex, index))
    }
}

impl MeshExtendTextured for Draw {
    fn geometry_indexed_with_textures(&mut self, textures: SampledTexturesRef<'_>, vertex: &[Vertex], index: &[VertexIndex]) {
        Self::with(|g| g.geometry_indexed_with_textures(textures, vertex, index))
    }
}

impl MeshRenderer for Draw {
    fn draw_mesh(&mut self, mesh: GMesh) -> &mut Self {
        Self::with(|g| {
            g.draw_mesh(mesh);
        });
        self
    }
}

impl SetDrawParam for Draw {
    fn set_draw_param(&mut self, param: DrawParam) -> &mut Self {
        Self::with(|g| {
            g.set_draw_param(param);
        });
        self
    }
}
impl GetDrawParam for Draw {
    fn draw_param(&self) -> DrawParam {
        Self::with(|g| g.draw_param())
    }
}

impl GetMatrix<float, 4, 4> for Draw {
    fn matrix(&self) -> Matrix<float, 4, 4> {
        Self::with(|g| g.matrix())
    }
}
impl SetMatrix<float, 4, 4> for Draw {
    fn set_matrix(&mut self, matrix: Matrix<float, 4, 4>) -> &mut Self {
        Self::with(|g| {
            g.set_matrix(matrix);
        });
        self
    }
}

impl GetCamera for Draw {
    fn have_depth(&self) -> bool {
        Self::with(|g| g.have_depth())
    }
}
impl SetCamera for Draw {
    fn set_camera(&mut self, camera: Camera) -> &mut Self {
        Self::with(|g| {
            g.set_camera(camera);
        });
        self
    }
}

impl GetPosition for Draw {
    fn pos(&self) -> Vec3 {
        Self::with(|g| g.pos())
    }
}
impl SetPosition for Draw {
    fn set_pos(&mut self, pos: Vec3) -> bool {
        Self::with(|g| g.set_pos(pos))
    }
}
impl GetScale for Draw {
    fn scale(&self) -> Vec3 {
        Self::with(|g| g.scale())
    }
}
impl SetScale for Draw {
    fn set_scale(&mut self, scale: Vec3) -> &mut Self {
        Self::with(|g| {
            g.set_scale(scale);
        });
        self
    }
}

impl<T> Push<T> for Draw
where
    Graphics: Push<T>,
{
    type Output = <Graphics as Push<T>>::Output;
    fn push(&mut self, value: T) -> Self::Output {
        Self::with(|g| g.push(value))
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
macro_rules! impl_dup {
    ($($value:ty),* $(,)?) => {
        $(
            impl Dup<$value> for Draw {
                fn dup(&mut self) -> bool {
                    Self::with(|g| Dup::<$value>::dup(g))
                }
            }
        )*
    };
}
impl_dup!(Matrix<float, 4, 4>, Scissor, Viewport, Option<Sampler>, ShaderState, Color, LineThickness, Font);

impl<T> Pop<T> for Draw
where
    Graphics: Pop<T>,
{
    fn pop(&mut self) -> Option<T> {
        Self::with(|g| g.pop())
    }
}

impl RotateX for Draw {
    fn rotate_x(&mut self, angle: Angle) -> &mut Self {
        Self::with(|g| {
            g.rotate_x(angle);
        });
        self
    }
}
impl RotateY for Draw {
    fn rotate_y(&mut self, angle: Angle) -> &mut Self {
        Self::with(|g| {
            g.rotate_y(angle);
        });
        self
    }
}
impl RotateZ for Draw {
    fn rotate_z(&mut self, angle: Angle) -> &mut Self {
        Self::with(|g| {
            g.rotate_z(angle);
        });
        self
    }
}

impl GetViewport for Draw {
    fn viewport(&self) -> Viewport {
        Self::with(|g| g.viewport())
    }
}
impl SetViewport for Draw {
    fn set_viewport(&mut self, viewport: Viewport) -> &mut Self {
        Self::with(|g| {
            g.set_viewport(viewport);
        });
        self
    }
}
impl GetScissor for Draw {
    fn scissor(&self) -> Scissor {
        Self::with(|g| g.scissor())
    }
}
impl SetScissor for Draw {
    fn set_scissor(&mut self, scissor: Scissor) -> &mut Self {
        Self::with(|g| {
            g.set_scissor(scissor);
        });
        self
    }
}
impl GetOptionalTexture for Draw {
    fn textures(&self) -> SampledTextures {
        Self::with(|g| g.textures())
    }
}
impl SetOptionalTexture for Draw {
    fn set_textures(&mut self, textures: SampledTextures) -> &mut Self {
        Self::with(|g| {
            g.set_textures(textures);
        });
        self
    }
    fn set_texture_at(&mut self, index: usize, texture: impl Into<Option<TextureSampled>>) -> &mut Self {
        Self::with(|g| {
            g.set_texture_at(index, texture);
        });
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
        Self::with(|g| g.sampler())
    }
}
impl SetOptionalSampler for Draw {
    fn set_sampler(&mut self, sampler: impl Into<Option<Sampler>>) -> &mut Self {
        Self::with(|g| {
            g.set_sampler(sampler);
        });
        self
    }
}

impl GetDrawColor for Draw {
    fn color(&self) -> Color {
        Self::with(|g| g.color())
    }
}
impl SetDrawColor for Draw {
    fn set_color(&mut self, color: Color) -> &mut Self {
        Self::with(|g| {
            g.set_color(color);
        });
        self
    }
}
impl GetLineThickness for Draw {
    fn thickness(&self) -> float {
        Self::with(|g| g.thickness())
    }
}
impl SetLineThickness for Draw {
    fn set_thickness(&mut self, thickness: float) -> &mut Self {
        Self::with(|g| {
            g.set_thickness(thickness);
        });
        self
    }
}
impl GetFont for Draw {
    fn font(&self) -> Font {
        Self::with(|g| g.font())
    }
}
impl SetFont for Draw {
    fn set_font(&mut self, font: Font) -> &mut Self {
        Self::with(|g| {
            g.set_font(font);
        });
        self
    }
}

/// The draw calls of the current frame so far: see [`crate::app::last_frame_draw_stats`] for the whole last frame.
impl GetDrawStats for Draw {
    fn draw_stats(&self) -> DrawStats {
        Self::with(|g| g.draw_stats())
    }
}

impl GetOptionalShader for Draw {
    fn shader(&self) -> Option<Shader> {
        Self::with(|g| g.shader())
    }
    fn shader_params(&self) -> ShaderParams {
        Self::with(|g| g.shader_params())
    }
}
impl SetOptionalShader for Draw {
    fn set_shader(&mut self, shader: impl Into<Option<Shader>>) -> &mut Self {
        Self::with(|g| {
            g.set_shader(shader);
        });
        self
    }
    fn set_shader_params(&mut self, params: ShaderParams) -> &mut Self {
        Self::with(|g| {
            g.set_shader_params(params);
        });
        self
    }
}

impl GetRenderTarget for Draw {
    fn render_target(&self) -> Option<RenderTarget> {
        Self::with(|g| g.render_target())
    }
}
impl SetRenderTarget for Draw {
    fn set_render_target(&mut self, target: impl Into<Option<RenderTarget>>) -> &mut Self {
        Self::with(|g| {
            g.set_render_target(target);
        });
        self
    }
}
impl ClearRenderTarget for Draw {
    fn clear_target(&mut self, color: Color) -> &mut Self {
        Self::with(|g| {
            g.clear_target(color);
        });
        self
    }
}

impl GetRenderState for Draw {
    fn render_state(&self) -> RenderState {
        Self::with(|g| g.render_state())
    }
}
impl SetRenderState for Draw {
    fn set_render_state(&mut self, state: RenderState) -> &mut Self {
        Self::with(|g| {
            g.set_render_state(state);
        });
        self
    }
    fn set_blend_mode(&mut self, mode: BlendMode) -> &mut Self {
        Self::with(|g| {
            g.set_blend_mode(mode);
        });
        self
    }
    fn set_depth_test(&mut self, test: DepthTest) -> &mut Self {
        Self::with(|g| {
            g.set_depth_test(test);
        });
        self
    }
    fn set_cull_mode(&mut self, mode: CullMode) -> &mut Self {
        Self::with(|g| {
            g.set_cull_mode(mode);
        });
        self
    }
}

/// Pushes a value of a stack (a color, a matrix, a [`LineThickness`]...) for the scope:
/// `Draw.scope_with(Color::RED, |pen| pen.circle(vec2(0., 0.), 0.5))`, or with a guard: [`Draw::scope_push`].
impl<T: Clone> hexga_profiler::traits::ScopeWith<T> for Draw
where
    Graphics: Push<T> + Pop<T>,
{
    type Guard<'a>
        = StackScope<Draw, Draw, T>
    where
        Self: 'a;

    fn scope_guard_with(&mut self, value: &T) -> Self::Guard<'_> {
        StackScope::new(Draw, value.clone())
    }
}
