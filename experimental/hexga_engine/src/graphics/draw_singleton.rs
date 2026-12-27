use super::*;
use crate::guard::GuardedMut;
use std::cell::RefCell;

singleton_zst!(
    /// Draws in the current frame, in immediate mode: meshes, with a camera, matrix, viewport, scissor, texture...
    ///
    /// The draw of a frame is in a [`Draw::batch`] by default (`lock_draw` in the `GpuParam`): the graphics are locked once.
    /// Outside of a batch, each call locks them.
    pub struct Draw;
);

/// The graphics, locked.
type GraphicsGuard = <SingletonOptionMutex<Graphics> as GuardedMut<Graphics>>::GuardMut<'static>;

thread_local! {
    /// The graphics locked by the [`Draw::batch`] running on this thread: the [`Draw`] calls of this thread use them.
    /// It's much read it to query this than to lock a mutex for each operation.
    static BATCH: RefCell<Option<GraphicsGuard>> = const { RefCell::new(None) };
}

impl Draw {
    /// Draws a value using the current immediate renderer, in a [`Self::batch`]: the graphics are locked once.
    pub fn draw<T: Drawable<Draw> + ?Sized>(&mut self, drawable: &T) -> T::Output {
        self.batch(|draw| drawable.draw_in(draw))
    }

    /// Draws with the graphics locked once for the whole closure, instead of once for each call: for many draws.
    ///
    /// Inside, `draw` and [`Draw`] are the same: both draw in the batch.
    ///
    /// ```ignore
    /// Draw.batch(|draw| {
    ///     for bunny in &bunnies {
    ///         draw.quad().rect(bunny.rect).texture(&texture).color(bunny.color);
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

    /// How detailed the curves drawn with [`SegmentPrecision::AUTO`] are (circles, ellipses, trajectories...): `Some` a fixed one (`1`
    /// the default one, lower fewer segments), `None` chosen by the engine (the default): lowered while the frames take more than
    /// 80% of the time between two frames of the screen, raised back after. See [`Drawer::detail`].
    pub fn set_detail(&mut self, detail: Option<float>) {
        Self::with(|g| g.set_detail(detail))
    }

    /// The biggest font size rasterized for a text, in pixels ([`RasterSize::max`]): a text up to twice as big stretches the
    /// chars rasterized at this size (a new char is made fast), a bigger one is rasterized at its size (sharp). A font can have
    /// its own ([`FontSettings::max_raster`]). By default [`RasterSize::DEFAULT_MAX`].
    pub fn max_raster_size(&self) -> FontSize {
        RasterSize::max()
    }
    /// See [`Self::max_raster_size`]: lower, a new char is made faster and a big text is less sharp. For every font and every
    /// thread. The chars already rasterized are kept.
    pub fn set_max_raster_size(&mut self, max: FontSize) {
        RasterSize::set_max(max);
    }

    /// Runs `f` with the graphics: the ones of the running [`Self::batch`], else locked for the call.
    pub(crate) fn with<O>(f: impl FnOnce(&mut Graphics) -> O) -> O {
        BATCH.with_borrow_mut(|batch| match batch {
            Some(graphics) => f(graphics),
            None => f(&mut GRAPHICS.get_mut()),
        })
    }
}

impl SingletonIsInit for Draw {
    #[inline]
    fn is_init() -> bool {
        // Locked by this thread when it is in a batch.
        BATCH.with_borrow(Option::is_some) || GRAPHICS.try_get_mut().is_ok()
    }
}

impl MeshExtend for Draw {
    #[inline]
    fn extend_indexed(&mut self, vertex: impl IntoIterator<Item = Vertex>, index: impl IntoIterator<Item = VertexIndex>) {
        Self::with(|g| g.extend_indexed(vertex, index))
    }
    #[inline]
    fn geometry_indexed(&mut self, vertex: &[vertex::VertexOf<3>], index: &[VertexIndex]) {
        Self::with(|g| g.geometry_indexed(vertex, index))
    }
}

impl TexturedMeshExtend for Draw {
    type Texture = TextureSampled;
    #[inline]
    fn extend_indexed_with_textures(&mut self, textures: SampledTexturesRef<'_>, vertex: impl IntoIterator<Item = Vertex>, index: impl IntoIterator<Item = VertexIndex>) {
        Self::with(|g| g.extend_indexed_with_textures(textures, vertex, index))
    }
    #[inline]
    fn geometry_indexed_with_textures(&mut self, textures: SampledTexturesRef<'_>, vertex: &[Vertex], index: &[VertexIndex]) {
        Self::with(|g| g.geometry_indexed_with_textures(textures, vertex, index))
    }
}
impl DrawerState for Draw {
    type Sampler = Option<Sampler>;
    type Shader = ShaderState;
    type Mesh = GMesh;
    type Font = Font;
}
impl Drawer for Draw {
    #[inline]
    fn draw_mesh(&mut self, mesh: GMesh) -> &mut Self {
        Self::with(|g| {
            g.draw_mesh(mesh);
        });
        self
    }
    /// Chosen by the engine from the time of the frames, to keep them under 80% of the frame budget: see
    /// [`Draw::set_detail`].
    #[inline]
    fn detail(&self) -> float {
        Self::with(|g| g.detail())
    }
    /// See [`Draw::batch`].
    #[inline]
    fn batch<O>(&mut self, f: impl FnOnce(&mut Self) -> O) -> O {
        Draw::batch(self, f)
    }
}
impl DrawerText for Draw {
    fn text_size(&self, text: &str, size: float) -> Vec2 {
        Self::with(|g| g.text_size(text, size))
    }
    fn draw_text(&mut self, text: &str, pos: Vec2, size: float) -> &mut Self {
        Self::with(|g| {
            g.draw_text(text, pos, size);
        });
        self
    }
}
impl<T> DrawStack<T> for Draw
where
    Graphics: DrawStack<T>,
    Self: Push<T, Output = ()> + Pop<T> + Dup<T>,
{
    #[inline]
    fn update_current<F>(&mut self, f: F) -> T
    where
        F: FnOnce(&T) -> T,
    {
        Self::with(|g| g.update_current(f))
    }
}

impl SetDrawParam for Draw {
    #[inline]
    fn set_draw_param(&mut self, param: DrawParam) -> &mut Self {
        Self::with(|g| {
            g.set_draw_param(param);
        });
        self
    }
}
impl GetDrawParam for Draw {
    #[inline]
    fn draw_param(&self) -> DrawParam {
        Self::with(|g| g.draw_param())
    }
}

impl GetMatrix<float, 4, 4> for Draw {
    #[inline]
    fn matrix(&self) -> Matrix<float, 4, 4> {
        Self::with(|g| g.matrix())
    }
}
impl SetMatrix<float, 4, 4> for Draw {
    #[inline]
    fn set_matrix(&mut self, matrix: Matrix<float, 4, 4>) -> &mut Self {
        Self::with(|g| {
            g.set_matrix(matrix);
        });
        self
    }
}

impl GetCamera for Draw {
    #[inline]
    fn have_depth(&self) -> bool {
        Self::with(|g| g.have_depth())
    }
}
impl SetCamera for Draw {
    #[inline]
    fn set_camera(&mut self, camera: Camera) -> &mut Self {
        Self::with(|g| {
            g.set_camera(camera);
        });
        self
    }
}

impl GetPosition for Draw {
    #[inline]
    fn pos(&self) -> Vec3 {
        Self::with(|g| g.pos())
    }
}
impl SetPosition for Draw {
    #[inline]
    fn set_pos(&mut self, pos: Vec3) -> bool {
        Self::with(|g| g.set_pos(pos))
    }
}
impl GetScale for Draw {
    #[inline]
    fn scale(&self) -> Vec3 {
        Self::with(|g| g.scale())
    }
}
impl SetScale for Draw {
    #[inline]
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
    #[inline]
    fn push(&mut self, value: T) -> Self::Output {
        Self::with(|g| g.push(value))
    }
    #[inline]
    fn push_dup(&mut self, copy: T) -> Self::Output {
        Self::with(|g| g.push_dup(copy))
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
/// What reads the current value: `Draw` is a singleton, it has no [`Last`] to borrow it from.
macro_rules! impl_from_last {
    ($($value:ty),* $(,)?) => {
        $(
            impl Dup<$value> for Draw {
                #[inline]
                fn dup(&mut self) -> bool {
                    Self::with(|g| Dup::<$value>::dup(g))
                }
            }
            /// `Draw` can't be used inside the function of [`PushFromLast::push_from_last`].
            impl PushFromLast<$value, $value> for Draw {
                #[inline]
                fn push_from_last<F>(&mut self, f: F) -> <Self as Push<$value>>::Output
                where
                    F: FnOnce(Option<&$value>) -> $value,
                {
                    Self::with(|g| PushFromLast::<$value, $value>::push_from_last(g, f))
                }
            }
        )*
    };
}
impl_from_last!(Matrix<float, 4, 4>, Scissor, Viewport, Option<Sampler>, ShaderState, BlendMode, Color, ColorMix, LineThickness, Font);

impl<T> Pop<T> for Draw
where
    Graphics: Pop<T>,
{
    #[inline]
    fn pop(&mut self) -> Option<T> {
        Self::with(|g| g.pop())
    }
}

impl RotateX for Draw {
    #[inline]
    fn rotate_x(&mut self, angle: Angle) -> &mut Self {
        Self::with(|g| {
            g.rotate_x(angle);
        });
        self
    }
}
impl RotateY for Draw {
    #[inline]
    fn rotate_y(&mut self, angle: Angle) -> &mut Self {
        Self::with(|g| {
            g.rotate_y(angle);
        });
        self
    }
}
impl RotateZ for Draw {
    #[inline]
    fn rotate_z(&mut self, angle: Angle) -> &mut Self {
        Self::with(|g| {
            g.rotate_z(angle);
        });
        self
    }
}

impl GetViewport for Draw {
    #[inline]
    fn viewport(&self) -> Viewport {
        Self::with(|g| g.viewport())
    }
}
impl SetViewport for Draw {
    #[inline]
    fn set_viewport(&mut self, viewport: Viewport) -> &mut Self {
        Self::with(|g| {
            g.set_viewport(viewport);
        });
        self
    }
}
impl GetScissor for Draw {
    #[inline]
    fn scissor(&self) -> Scissor {
        Self::with(|g| g.scissor())
    }
}
impl SetScissor for Draw {
    #[inline]
    fn set_scissor(&mut self, scissor: Scissor) -> &mut Self {
        Self::with(|g| {
            g.set_scissor(scissor);
        });
        self
    }
}
impl GetOptionalTexture for Draw {
    #[inline]
    fn textures(&self) -> SampledTextures {
        Self::with(|g| g.textures())
    }
}
impl SetOptionalTexture for Draw {
    #[inline]
    fn set_textures(&mut self, textures: SampledTextures) -> &mut Self {
        Self::with(|g| {
            g.set_textures(textures);
        });
        self
    }
    #[inline]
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
    #[inline]
    fn set_background_color(&mut self, color: Color) -> &mut Self
    {
        GRAPHICS.get_mut().set_background_color(color);
        self
    }
}
*/

impl GetOptionalSampler for Draw {
    #[inline]
    fn sampler(&self) -> Option<Sampler> {
        Self::with(|g| g.sampler())
    }
}
impl SetOptionalSampler for Draw {
    #[inline]
    fn set_sampler(&mut self, sampler: impl Into<Option<Sampler>>) -> &mut Self {
        Self::with(|g| {
            g.set_sampler(sampler);
        });
        self
    }
}

impl GetDrawColor for Draw {
    #[inline]
    fn color(&self) -> Color {
        Self::with(|g| g.color())
    }
    #[inline]
    fn mixed_color(&self) -> Color {
        Self::with(|g| g.mixed_color())
    }
}
impl SetDrawColor for Draw {
    #[inline]
    fn set_color(&mut self, color: Color) -> &mut Self {
        Self::with(|g| {
            g.set_color(color);
        });
        self
    }
}
impl GetColorMix for Draw {
    #[inline]
    fn color_mix(&self) -> ColorMix {
        Self::with(|g| g.color_mix())
    }
}
impl SetColorMix for Draw {
    #[inline]
    fn set_color_mix(&mut self, mix: ColorMix) -> &mut Self {
        Self::with(|g| {
            g.set_color_mix(mix);
        });
        self
    }
}
impl GetLineThickness for Draw {
    #[inline]
    fn thickness(&self) -> float {
        Self::with(|g| g.thickness())
    }
}
impl SetLineThickness for Draw {
    #[inline]
    fn set_thickness(&mut self, thickness: float) -> &mut Self {
        Self::with(|g| {
            g.set_thickness(thickness);
        });
        self
    }
}
impl GetFont for Draw {
    #[inline]
    fn font(&self) -> Font {
        Self::with(|g| g.font())
    }
}
impl SetFont for Draw {
    #[inline]
    fn set_font(&mut self, font: Font) -> &mut Self {
        Self::with(|g| {
            g.set_font(font);
        });
        self
    }
}

/// The draw calls of the current frame so far: see [`crate::app::last_frame_draw_stats`] for the whole last frame.
impl GetDrawStats for Draw {
    #[inline]
    fn draw_stats(&self) -> DrawStats {
        Self::with(|g| g.draw_stats())
    }
}

impl GetOptionalShader for Draw {
    #[inline]
    fn shader(&self) -> Option<Shader> {
        Self::with(|g| g.shader())
    }
    #[inline]
    fn shader_params(&self) -> ShaderParams {
        Self::with(|g| g.shader_params())
    }
}
impl SetOptionalShader for Draw {
    #[inline]
    fn set_shader(&mut self, shader: impl Into<Option<Shader>>) -> &mut Self {
        Self::with(|g| {
            g.set_shader(shader);
        });
        self
    }
    #[inline]
    fn set_shader_params(&mut self, params: ShaderParams) -> &mut Self {
        Self::with(|g| {
            g.set_shader_params(params);
        });
        self
    }
}

impl GetRenderTarget for Draw {
    #[inline]
    fn render_target(&self) -> Option<RenderTarget> {
        Self::with(|g| g.render_target())
    }
}
impl SetRenderTarget for Draw {
    #[inline]
    fn set_render_target(&mut self, target: impl Into<Option<RenderTarget>>) -> &mut Self {
        Self::with(|g| {
            g.set_render_target(target);
        });
        self
    }
}
impl ClearRenderTarget for Draw {
    #[inline]
    fn clear_target(&mut self, color: Color) -> &mut Self {
        Self::with(|g| {
            g.clear_target(color);
        });
        self
    }
}

impl GetRenderState for Draw {
    #[inline]
    fn render_state(&self) -> RenderState {
        Self::with(|g| g.render_state())
    }
}
impl SetRenderState for Draw {
    #[inline]
    fn set_render_state(&mut self, state: RenderState) -> &mut Self {
        Self::with(|g| {
            g.set_render_state(state);
        });
        self
    }
    #[inline]
    fn set_blend_mode(&mut self, mode: BlendMode) -> &mut Self {
        Self::with(|g| {
            g.set_blend_mode(mode);
        });
        self
    }
    #[inline]
    fn set_depth_test(&mut self, test: DepthTest) -> &mut Self {
        Self::with(|g| {
            g.set_depth_test(test);
        });
        self
    }
    #[inline]
    fn set_keep_depth(&mut self, keep: bool) -> &mut Self {
        Self::with(|g| {
            g.set_keep_depth(keep);
        });
        self
    }
    #[inline]
    fn set_cull_mode(&mut self, mode: CullMode) -> &mut Self {
        Self::with(|g| {
            g.set_cull_mode(mode);
        });
        self
    }
}

/// Pushes a value of a stack (a color, a matrix, a [`LineThickness`]...) for the scope:
/// `Draw.scope_fn_with(Color::RED, |pen| { pen.circle().radius(0.5); })`, or with a guard: `let _red = Draw.scope_with(&Color::RED);`.
///
/// The guard holds `Draw` itself (no borrow), so it can live until the end of the block. It is also the one of
/// `Draw.scope_color(Color::RED)` (see [`ColorStackScope`]), `Draw.scope_matrix(..)`...
impl<T: Clone> hexga_profiler::traits::ScopeWith<T> for Draw
where
    Graphics: Push<T> + Pop<T>,
{
    type Scope<'a>
        = ScopePush<Draw, Draw, T>
    where
        Self: 'a;

    #[inline]
    fn scope_with(&mut self, value: &T) -> Self::Scope<'_> {
        ScopePush::new(Draw, value.clone())
    }
}
