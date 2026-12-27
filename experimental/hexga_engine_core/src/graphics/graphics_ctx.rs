use hexga_graphics::gpu::experimental::WgpuSliceable;

use super::*;
use std::collections::HashSet;

#[derive(Debug)]
pub struct Graphics {
    pub(crate) background_color: Color,
    pub(crate) immediate: ImmediateRenderBuilder,
    pub(crate) immediate_mesh: Option<GMesh>,

    //pub(crate) binding: GpuBinding,
    pub(crate) render: GpuRender,
    //pub(crate) immediate_mesh: Option<Mesh>,
    //pub(crate) background_color : Option<Color>,

    /// The depth of the window, and its size: kept while the surface has the same size.
    depth: Option<(Vec2i, GpuTexture)>,

    /// How detailed the curves are (see [`Drawer::detail`]): chosen from the time of the frames, see [`Graphics::adapt_detail`].
    detail: float,
    /// The detail set by [`Graphics::set_detail`]: `None`, chosen by the engine.
    fixed_detail: Option<float>,

    /// See [`Graphics::capture_next_frame`].
    capture: FrameCapture,
}

/// The read back of a frame, see [`Graphics::capture_next_frame`].
#[derive(Debug, Default)]
enum FrameCapture {
    #[default]
    None,
    Requested,
    Done(EncodeResult<Image>),
}

/*
pub trait IGraphics
{
    //fn background_color(&mut self) ->
}*/

impl Graphics {
    /// Draws on any window: each frame in the format of its surface (see [`GpuSurfaceConfigured::formats`]).
    pub fn new() -> Self {
        Graphics {
            background_color: Color::WHITE,
            immediate: { let mut immediate = ImmediateRenderBuilder::default(); immediate.set_page_batching(true); immediate },
            immediate_mesh: None,
            render: GpuRender::new(),
            depth: None,
            capture: FrameCapture::None,
            detail: 1.,
            fixed_detail: None,
        }
    }

    /// The lowest detail [`Self::adapt_detail`] gives: the curves are still smooth (a segment is at most a pixel away from
    /// the true curve).
    pub const MIN_DETAIL: float = 0.25;
    /// The part of the frame budget the work of a frame aims at: [`Self::adapt_detail`] lowers the detail above it.
    pub const DETAIL_BUDGET: float = 0.8;

    /// How detailed the curves are with [`SegmentPrecision::AUTO`]: `Some` a fixed one (`1` by default for a drawer), `None` chosen
    /// by the engine from the time of the frames (see [`Self::adapt_detail`]).
    pub fn set_detail(&mut self, detail: Option<float>) {
        self.fixed_detail = detail;
        self.detail = detail.unwrap_or(1.);
    }

    /// Changes the detail chosen by the engine after a frame whose work took `work`, the screen showing a frame every `budget`:
    /// lowered while the work takes more than [`Self::DETAIL_BUDGET`] of it, raised back (up to `1`) when it is well under it.
    /// A frame much longer than the budget (a loading, a shader compiled...) isn't from the detail: it changes nothing.
    pub fn adapt_detail(&mut self, work: Time, budget: Time) {
        if self.fixed_detail.is_some() || budget.secs() <= 0. {
            return;
        }
        let load = work.secs() / budget.secs();
        if !load.is_finite() || load > 3. {
            return;
        }
        let detail = if load > Self::DETAIL_BUDGET {
            self.detail * 0.95
        } else if load < Self::DETAIL_BUDGET * 0.7 {
            self.detail * 1.02
        } else {
            self.detail
        };
        self.detail = detail.clamp(Self::MIN_DETAIL, 1.);
    }

    /// Reads back the next frame presented by [`Self::end_draw`], to get it with [`Self::take_captured_frame`].
    ///
    /// The surface must be readable, see [`GpuSurfaceConfigured::set_readable`].
    pub fn capture_next_frame(&mut self) {
        self.capture = FrameCapture::Requested;
    }

    /// The frame read back after [`Self::capture_next_frame`], once presented. `None` if there is none (yet).
    pub fn take_captured_frame(&mut self) -> Option<EncodeResult<Image>> {
        match std::mem::take(&mut self.capture) {
            FrameCapture::Done(frame) => Some(frame),
            capture => {
                self.capture = capture;
                None
            }
        }
    }

    /// The pixels of the window in the surface texture, opaque (the window can't show through the screen behind it).
    fn read_back_frame(surface: &GpuSurfaceConfigured<'_>, texture: &wgpu::Texture) -> EncodeResult<Image> {
        let mut image = Image::try_from(GpuTexture::from(texture.clone()))?;
        // The surface can be bigger than the window, see `GpuSurfaceConfigured::fit`.
        if surface.surface_size() != surface.size() {
            image = image.subimage(Rectangle2::new(surface.frame_origin(), surface.size()));
        }
        for pixel in image.pixels_mut() {
            pixel.a = u8::MAX;
        }
        Ok(image)
    }

    /// The number of draw calls of the frame so far: where [`Self::draw_wireframe_since`] starts.
    pub fn draw_call_count(&self) -> usize {
        self.immediate.render.draw_call.len()
    }
    /// Draws the edges of the triangles drawn since the draw call `first` (see [`Self::draw_call_count`]), over them: the
    /// wireframe of the frame (see [`ImmediateRenderBuilder::draw_wireframe_of_calls`]).
    pub fn draw_wireframe_since(&mut self, first: usize, wire: Wireframe) {
        self.immediate.draw_wireframe_of_calls(first, wire);
    }

    /// Starts a frame drawn on `surface`: the viewport and the scissor cover the whole surface.
    pub fn begin_draw(&mut self, surface: &GpuSurfaceConfigured<'_>) {
        self.immediate.clear();
        self.immediate.window_size = surface.size();

        let area = surface.size().to_rect();
        self.immediate.set_viewport(Viewport {
            rect: area.to_float(),
            ..Default::default()
        });
        self.immediate.set_scissor(area);
    }

    /// Ends the frame drawn on `surface`, and presents it.
    ///
    /// Returns the time spent waiting for the texture of the screen.
    pub fn end_draw(&mut self, surface: &GpuSurfaceConfigured<'_>) -> Time {
        let wait_begin = Time::since_launch();
        let get_texture = || surface.surface().lib_wgpu.get_current_texture();
        let surface_texture = match get_texture() {
            Err(wgpu::SurfaceError::Outdated | wgpu::SurfaceError::Lost) => {
                surface.reconfigure();
                get_texture()
            }
            result => result,
        };
        let wait = Time::since_launch() - wait_begin;
        let Ok(surface_texture) = surface_texture else {
            return wait;
        };
        // In the format of the surface, or its sRGB twin (see `GpuSurfaceConfigured::formats`).
        let surface_view = surface.create_frame_view(&surface_texture.texture);

        // The depth needs the size of the surface, which can be bigger than the window.
        let surface_size = surface.surface_size();
        if self.depth.as_ref().is_none_or(|(size, _)| *size != surface_size) {
            self.depth = Some((surface_size, RenderTarget::create_depth(surface_size)));
        }
        let surface_depth = self.depth.as_ref().unwrap().1.lib_wgpu_view().clone();

        self.render_frame(&Window { color: &surface_view, format: surface.lib_wgpu_format(), depth: &surface_depth, size: surface.size(), origin: surface.frame_origin() });
        if matches!(self.capture, FrameCapture::Requested) {
            self.capture = FrameCapture::Done(Self::read_back_frame(surface, &surface_texture.texture));
        }
        surface_texture.present();
        wait
    }

    /// Draws the draw calls of the frame: on the window, and on the targets that they ask for.
    fn render_frame(&mut self, window: &Window<'_>) {
        if !self.immediate.render.geometry.is_empty() {
            self.immediate.render.geometry.build_in_option(&mut self.immediate_mesh);
        }

        self.render.write_draw_uniforms(&self.immediate.render.draw_call);

        let mut encoder = Gpu.device().create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        self.render.begin_frame();

        // One pass each time the target changes or is cleared. The window is always cleared first.
        let mut target: Option<RenderTarget> = None;
        let mut clear = Some(self.background_color);
        let mut drawn: HashSet<Option<RenderTarget>> = HashSet::new();
        let draw_calls = &self.immediate.render.draw_call;
        let mut next = 0;
        loop {
            let (color, depth, size, origin, format) = match &target {
                Some(target) => (target.texture().lib_wgpu_view(), target.lib_wgpu_depth_view(), target.size(), zero(), RenderTarget::FORMAT),
                None => (window.color, window.depth, window.size, window.origin, window.format),
            };
            let first_pass = drawn.insert(target.clone_handle());
            let max_scissor = size.to_rect();
            let max_viewport = max_scissor.to_float();

            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: color,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: clear.map_or(wgpu::LoadOp::Load, |color| wgpu::LoadOp::Clear(color.convert())),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth,
                    depth_ops: Some(wgpu::Operations {
                        // The depth of a target isn't kept between two frames.
                        load: if clear.is_some() || first_pass { wgpu::LoadOp::Clear(1.0) } else { wgpu::LoadOp::Load },
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            while let Some(dc) = draw_calls.get(next) {
                if dc.is_geometry_empty() {
                    next += 1;
                    continue;
                }
                if dc.target != target || matches!(dc.geometry, DrawGeometry::Clear(_)) {
                    break;
                }
                let uniform = next;
                next += 1;

                let viewport = max_viewport.intersect_or_empty(dc.viewport.rect);
                let scissor = max_scissor.intersect_or_empty(dc.scissor);
                if viewport.size.is_empty() || scissor.size.is_empty() {
                    continue;
                }
                if let Some(target) = &target
                    && dc.textures.iter().flatten().any(|texture| texture.raw() == target.texture())
                {
                    warn!("a render target can't be drawn on itself: draw call skipped");
                    continue;
                }

                rpass.set_pipeline(&self.render.pipeline(dc.render_state, dc.shader.as_ref(), format));
                rpass.set_bind_group(0, self.render.texture_bind_group(&dc.textures, dc.sampler), &[]);
                let (uniforms, offset) = self.render.draw_uniform(uniform);
                rpass.set_bind_group(1, uniforms, &[offset]);
                rpass.set_viewport(
                    viewport.pos.x as f32 + origin.x as f32,
                    viewport.pos.y as f32 + origin.y as f32,
                    viewport.size.x as _,
                    viewport.size.y as _,
                    dc.viewport.depth.start as _,
                    dc.viewport.depth.end as _,
                );
                rpass.set_scissor_rect((scissor.pos.x + origin.x) as _, (scissor.pos.y + origin.y) as _, scissor.size.x as _, scissor.size.y as _);

                match &dc.geometry {
                    DrawGeometry::Immediate(im) => {
                        let Some(mesh) = self.immediate_mesh.as_ref() else {
                            continue;
                        };
                        // Indices address the full immediate mesh. Keep that vertex origin so the
                        // base vertex stays zero, which also works on WebGL.
                        rpass.set_vertex_buffer(0, mesh.vertices.lib_wgpu_slice(..));
                        rpass.set_index_buffer(mesh.indices.lib_wgpu_slice(im.indices), VertexIndex::INDEX_FORMAT);
                        rpass.draw_indexed(0..((im.indices.end - im.indices.start) as _), 0, 0..1);
                    }
                    DrawGeometry::Retain(mesh) => {
                        rpass.set_vertex_buffer(0, mesh.vertices.lib_wgpu_slice(..));
                        rpass.set_index_buffer(mesh.indices.lib_wgpu_slice(..), VertexIndex::INDEX_FORMAT);
                        rpass.draw_indexed(0..(mesh.indices.len() as _), 0, 0..1);
                    }
                    // Starts another pass, see above.
                    DrawGeometry::Clear(_) => {}
                }
            }
            drop(rpass);

            let Some(dc) = draw_calls.get(next) else {
                break;
            };
            target = dc.target.clone_handle();
            clear = None;
            if let DrawGeometry::Clear(color) = dc.geometry {
                clear = Some(color);
                next += 1;
            }
        }

        self.render.end_frame();
        Gpu.queue().submit(std::iter::once(encoder.finish()));
    }
}

#[cfg(test)]
pub(crate) mod tests;

/// Where the window is drawn: the color and the depth of the frame, and the part of them that is the window.
struct Window<'a> {
    color: &'a wgpu::TextureView,
    /// The format of [`Self::color`].
    format: wgpu::TextureFormat,
    depth: &'a wgpu::TextureView,
    size: Vec2i,
    origin: Vec2i,
}

impl MeshExtend for Graphics {
    #[inline]
    fn extend_indexed(&mut self, vertex: impl IntoIterator<Item = Vertex>, index: impl IntoIterator<Item = VertexIndex>) {
        self.immediate.extend_indexed(vertex, index);
    }
    #[inline]
    fn geometry_indexed(&mut self, vertex: &[vertex::VertexOf<3>], index: &[VertexIndex]) {
        self.immediate.geometry_indexed(vertex, index);
    }
}

impl TexturedMeshExtend for Graphics {
    type Texture = TextureSampled;
    #[inline]
    fn extend_indexed_with_textures(&mut self, textures: SampledTexturesRef<'_>, vertex: impl IntoIterator<Item = Vertex>, index: impl IntoIterator<Item = VertexIndex>) {
        self.immediate.extend_indexed_with_textures(textures, vertex, index);
    }
    #[inline]
    fn geometry_indexed_with_textures(&mut self, textures: SampledTexturesRef<'_>, vertex: &[Vertex], index: &[VertexIndex]) {
        self.immediate.geometry_indexed_with_textures(textures, vertex, index);
    }
}
impl DrawerState for Graphics {
    type Sampler = Option<Sampler>;
    type Shader = ShaderState;
    type Mesh = GMesh;
    type Font = Font;
}
impl Drawer for Graphics {
    #[inline]
    fn draw_mesh(&mut self, mesh: GMesh) -> &mut Self {
        self.immediate.draw_mesh(mesh);
        self
    }
    /// Chosen by the engine from the time of the frames, see [`Graphics::adapt_detail`] and [`Graphics::set_detail`].
    #[inline]
    fn detail(&self) -> float {
        self.detail
    }
}
impl DrawerText for Graphics {
    fn text_size(&self, text: &str, size: float) -> Vec2 {
        self.immediate.text_size(text, size)
    }
    fn draw_text(&mut self, text: &str, pos: Vec2, size: float) -> &mut Self {
        self.immediate.draw_text(text, pos, size);
        self
    }
}
impl<T> DrawStack<T> for Graphics
where
    ImmediateRenderBuilder: DrawStack<T>,
    Self: Push<T, Output = ()> + Pop<T> + Dup<T>,
{
    #[inline]
    fn update_current<F>(&mut self, f: F) -> T
    where
        F: FnOnce(&T) -> T,
    {
        self.immediate.update_current(f)
    }
}

impl SetDrawParam for Graphics {}
impl GetDrawParam for Graphics {}

impl SetOptionalTexture for Graphics {
    #[inline]
    fn set_textures(&mut self, textures: SampledTextures) -> &mut Self {
        self.immediate.set_textures(textures);
        self
    }
    #[inline]
    fn set_texture_at(&mut self, index: usize, texture: impl Into<Option<TextureSampled>>) -> &mut Self {
        self.immediate.set_texture_at(index, texture);
        self
    }
}
impl GetOptionalTexture for Graphics {
    #[inline]
    fn textures(&self) -> SampledTextures {
        self.immediate.textures()
    }
}

/// The one of its renderer: see `Draw` in `hexga_engine` for the one of the window.
impl GetUiResolution for Graphics {
    #[inline]
    fn ui_resolution(&self) -> UiResolution {
        self.immediate.ui_resolution()
    }
}
impl GetViewport for Graphics {
    #[inline]
    fn viewport(&self) -> Viewport {
        self.immediate.viewport()
    }
}
impl SetViewport for Graphics {
    #[inline]
    fn set_viewport(&mut self, viewport: Viewport) -> &mut Self {
        self.immediate.set_viewport(viewport);
        self
    }
}

impl GetScissor for Graphics {
    #[inline]
    fn scissor(&self) -> Scissor {
        self.immediate.scissor()
    }
}
impl SetScissor for Graphics {
    #[inline]
    fn set_scissor(&mut self, scissor: Scissor) -> &mut Self {
        self.immediate.set_scissor(scissor);
        self
    }
}

impl GetMatrix<float, 4, 4> for Graphics {
    #[inline]
    fn matrix(&self) -> Matrix<float, 4, 4> {
        self.immediate.matrix()
    }
}
impl SetMatrix<float, 4, 4> for Graphics {
    #[inline]
    fn set_matrix(&mut self, matrix: Matrix<float, 4, 4>) -> &mut Self {
        self.immediate.set_matrix(matrix);
        self
    }
}

impl GetCamera for Graphics {
    #[inline]
    fn have_depth(&self) -> bool {
        self.immediate.have_depth()
    }
}
impl SetCamera for Graphics {
    #[inline]
    fn set_camera(&mut self, camera: Camera) -> &mut Self {
        self.immediate.set_camera(camera);
        self
    }
}

impl GetPosition for Graphics {
    #[inline]
    fn pos(&self) -> Vec3 {
        self.immediate.pos()
    }
}
impl SetPosition for Graphics {
    #[inline]
    fn set_pos(&mut self, pos: Vec3) -> bool {
        self.immediate.set_pos(pos)
    }
}
impl GetScale for Graphics {
    #[inline]
    fn scale(&self) -> Vec3 {
        self.immediate.scale()
    }
}
impl SetScale for Graphics {
    #[inline]
    fn set_scale(&mut self, scale: Vec3) -> &mut Self {
        self.immediate.set_scale(scale);
        self
    }
}
impl RotateX for Graphics {
    #[inline]
    fn rotate_x(&mut self, angle: Angle) -> &mut Self {
        self.immediate.rotate_x(angle);
        self
    }
}
impl RotateY for Graphics {
    #[inline]
    fn rotate_y(&mut self, angle: Angle) -> &mut Self {
        self.immediate.rotate_y(angle);
        self
    }
}
impl RotateZ for Graphics {
    #[inline]
    fn rotate_z(&mut self, angle: Angle) -> &mut Self {
        self.immediate.rotate_z(angle);
        self
    }
}

impl<Output: ?Sized> Collection<Output> for Graphics
where
    ImmediateRenderBuilder: Collection<Output>,
{
    type Ref<'a>
        = <ImmediateRenderBuilder as Collection<Output>>::Ref<'a>
    where
        Self: 'a,
        Output: 'a;
}
impl<Output: ?Sized> CollectionMut<Output> for Graphics
where
    ImmediateRenderBuilder: CollectionMut<Output>,
{
    type RefMut<'a>
        = <ImmediateRenderBuilder as CollectionMut<Output>>::RefMut<'a>
    where
        Self: 'a,
        Output: 'a;
}

impl<Idx> CollectionIndex<Idx> for Graphics
where
    ImmediateRenderBuilder: CollectionIndex<Idx>,
{
    type Output = <ImmediateRenderBuilder as CollectionIndex<Idx>>::Output;
    type Ref<'a>
        = <ImmediateRenderBuilder as CollectionIndex<Idx>>::Ref<'a>
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<Idx> CollectionIndexMut<Idx> for Graphics
where
    ImmediateRenderBuilder: CollectionIndexMut<Idx>,
{
    type OutputMut = <ImmediateRenderBuilder as CollectionIndexMut<Idx>>::OutputMut;
    type RefMut<'a>
        = <ImmediateRenderBuilder as CollectionIndexMut<Idx>>::RefMut<'a>
    where
        Self: 'a,
        Self::OutputMut: 'a;
}
impl<Idx> Last<Idx> for Graphics
where
    ImmediateRenderBuilder: Last<Idx>,
{
    #[inline]
    fn last<'a>(&'a self) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        Last::last(&self.immediate)
    }
}
impl<Idx> LastMut<Idx> for Graphics
where
    ImmediateRenderBuilder: LastMut<Idx>,
{
    #[inline]
    fn last_mut<'a>(&'a mut self) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        LastMut::last_mut(&mut self.immediate)
    }
}
impl<T> Push<T> for Graphics
where
    ImmediateRenderBuilder: Push<T>,
{
    type Output = <ImmediateRenderBuilder as Push<T>>::Output;
    #[inline]
    fn push(&mut self, value: T) -> Self::Output {
        Push::push(&mut self.immediate, value)
    }
    #[inline]
    fn push_dup(&mut self, copy: T) -> Self::Output {
        Push::push_dup(&mut self.immediate, copy)
    }
}
impl<T> Pop<T> for Graphics
where
    ImmediateRenderBuilder: Pop<T>,
{
    #[inline]
    fn pop(&mut self) -> Option<T> {
        Pop::pop(&mut self.immediate)
    }
}
/*
impl SetBackgroundColor for Graphics
{
    #[inline]
    fn set_background_color(&mut self, color: Color) -> &mut Self
    {
        self.background_color = color;
        self
    }
}
*/

impl GetOptionalSampler for Graphics {
    #[inline]
    fn sampler(&self) -> Option<Sampler> {
        self.immediate.sampler()
    }
}
impl SetOptionalSampler for Graphics {
    #[inline]
    fn set_sampler(&mut self, sampler: impl Into<Option<Sampler>>) -> &mut Self {
        self.immediate.set_sampler(sampler);
        self
    }
}

impl GetDrawColor for Graphics {
    #[inline]
    fn color(&self) -> Color {
        self.immediate.color()
    }
}
impl SetDrawColor for Graphics {
    #[inline]
    fn set_color(&mut self, color: Color) -> &mut Self {
        self.immediate.set_color(color);
        self
    }
}
impl GetColorMix for Graphics {
    #[inline]
    fn color_mix(&self) -> ColorMix {
        self.immediate.color_mix()
    }
}
impl SetColorMix for Graphics {
    #[inline]
    fn set_color_mix(&mut self, mix: ColorMix) -> &mut Self {
        self.immediate.set_color_mix(mix);
        self
    }
}
impl GetLineThickness for Graphics {
    #[inline]
    fn thickness(&self) -> float {
        self.immediate.thickness()
    }
}
impl SetLineThickness for Graphics {
    #[inline]
    fn set_thickness(&mut self, thickness: float) -> &mut Self {
        self.immediate.set_thickness(thickness);
        self
    }
}
impl GetFont for Graphics {
    #[inline]
    fn font(&self) -> Font {
        self.immediate.font()
    }
}
impl SetFont for Graphics {
    #[inline]
    fn set_font(&mut self, font: Font) -> &mut Self {
        self.immediate.set_font(font);
        self
    }
}

/// The draw calls of the current frame so far.
impl GetDrawStats for Graphics {
    #[inline]
    fn draw_stats(&self) -> DrawStats {
        self.immediate.draw_stats()
    }
}

impl GetOptionalShader for Graphics {
    #[inline]
    fn shader(&self) -> Option<Shader> {
        self.immediate.shader()
    }
    #[inline]
    fn shader_params(&self) -> ShaderParams {
        self.immediate.shader_params()
    }
}
impl SetOptionalShader for Graphics {
    #[inline]
    fn set_shader(&mut self, shader: impl Into<Option<Shader>>) -> &mut Self {
        self.immediate.set_shader(shader);
        self
    }
    #[inline]
    fn set_shader_params(&mut self, params: ShaderParams) -> &mut Self {
        self.immediate.set_shader_params(params);
        self
    }
}

impl GetRenderTarget for Graphics {
    #[inline]
    fn render_target(&self) -> Option<RenderTarget> {
        self.immediate.render_target()
    }
}
impl SetRenderTarget for Graphics {
    #[inline]
    fn set_render_target(&mut self, target: impl Into<Option<RenderTarget>>) -> &mut Self {
        self.immediate.set_render_target(target);
        self
    }
}
impl ClearRenderTarget for Graphics {
    #[inline]
    fn clear_target(&mut self, color: Color) -> &mut Self {
        self.immediate.clear_target(color);
        self
    }
}

impl GetRenderState for Graphics {
    #[inline]
    fn render_state(&self) -> RenderState { self.immediate.render_state() }
}
impl SetRenderState for Graphics {
    #[inline]
    fn set_render_state(&mut self, state: RenderState) -> &mut Self { self.immediate.set_render_state(state); self }
    #[inline]
    fn set_blend_mode(&mut self, mode: BlendMode) -> &mut Self { self.immediate.set_blend_mode(mode); self }
    #[inline]
    fn set_depth_test(&mut self, test: DepthTest) -> &mut Self { self.immediate.set_depth_test(test); self }
    #[inline]
    fn set_keep_depth(&mut self, keep: bool) -> &mut Self { self.immediate.set_keep_depth(keep); self }
    #[inline]
    fn set_cull_mode(&mut self, mode: CullMode) -> &mut Self { self.immediate.set_cull_mode(mode); self }
}

/// Pushes a value of a stack (a color, a matrix, a [`LineThickness`]...) for the scope, see [`ScopePush`].
impl<T: Clone> hexga::log::ScopeWith<T> for Graphics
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
