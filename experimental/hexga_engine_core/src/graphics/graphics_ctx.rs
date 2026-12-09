use hexga_graphics::gpu::experimental::WgpuSliceable;

use super::*;

#[derive(Debug)]
pub struct Graphics {
    pub(crate) background_color: Color,
    pub(crate) immediate: ImmediateRenderBuilder,
    pub(crate) immediate_mesh: Option<GMesh>,

    //pub(crate) binding: GpuBinding,
    pub(crate) render: GpuRender,
    //pub(crate) immediate_mesh: Option<Mesh>,
    //pub(crate) background_color : Option<Color>,

    /// Where the frames are drawn while the surface doesn't have the size of the window (the window is being resized).
    target: Option<RenderTarget>,
    /// The depth of the frames drawn directly on the surface, kept while the size of the surface is the same.
    depth: Option<(Vec2i, wgpu::TextureView)>,
    /// Shows the [`Self::target`] on the surface.
    blit: Option<GpuBlit>,
}

/// The color and the depth where a frame is drawn when the surface doesn't have the size of the window.
///
/// Recreating the surface at each resize of the window is slow, so it waits for the window to stop resizing.
/// In the meantime the frames are drawn on the top left of this target, which is only recreated when it is too small
/// (it is bigger than needed, to not be recreated at each growth), and then scaled on the surface.
#[derive(Debug)]
struct RenderTarget {
    /// The size of the textures, which can be bigger than the size of the frames.
    size: Vec2i,
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
}

impl RenderTarget {
    /// The granularity of the growth of the target.
    const GROWTH: int = 256;

    /// The size of the target for frames of `needed` size: the `current` one if it is big enough.
    fn capacity(needed: Vec2i, current: Option<Vec2i>) -> Vec2i {
        let current = current.unwrap_or(zero());
        if current.x >= needed.x && current.y >= needed.y {
            return current;
        }
        let max = Gpu.device().limits().max_texture_dimension_2d as int;
        let round_up = |v: int| (v + Self::GROWTH - 1) / Self::GROWTH * Self::GROWTH;
        let grown = vec2i(round_up(needed.x), round_up(needed.y));
        current.max(grown).min(Vec2i::splat(max)).max(needed)
    }

    fn create_depth(size: Vec2i) -> wgpu::Texture {
        Gpu.device().create_texture(&wgpu::TextureDescriptor {
            label: Some("frame depth"),
            size: wgpu::Extent3d { width: size.x as u32, height: size.y as u32, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
    }

    fn new(size: Vec2i, format: wgpu::TextureFormat) -> Self {
        let color = Gpu.device().create_texture(&wgpu::TextureDescriptor {
            label: Some("frame color"),
            size: wgpu::Extent3d { width: size.x as u32, height: size.y as u32, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        Self {
            size,
            color: color.create_view(&Default::default()),
            depth: Self::create_depth(size).create_view(&Default::default()),
        }
    }
}

/*
pub trait IGraphics
{
    //fn background_color(&mut self) ->
}*/

impl Graphics {
    pub fn new(surface: &GpuSurface, size: Vec2i) -> Self {
        let surface_caps = surface.lib_wgpu.get_capabilities(&Gpu.adapter());
        // Shader code in this tutorial assumes an Srgb surface texture. Using a different
        // one will result all the colors comming out darker. If you want to support non
        // Srgb surfaces, you'll need to account for that when drawing to the frame.
        let surface_format = surface_caps.formats.iter().copied().find(|f| f.is_srgb()).unwrap_or(surface_caps.formats[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.x as _,
            height: size.y as _,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };

        Graphics {
            background_color: Color::WHITE,
            immediate: ___(),
            immediate_mesh: None,
            render: GpuRender::new(config.format),
            target: None,
            depth: None,
            blit: None,
        }
    }

    /// Starts a frame drawn on `surface`: the viewport and the scissor cover the whole surface.
    pub fn begin_draw(&mut self, surface: &GpuSurfaceConfigured<'_>) {
        self.immediate.clear();

        let area = surface.size().to_rect();
        self.immediate.set_viewport(Viewport {
            area: area.to_float(),
            ..Default::default()
        });
        self.immediate.set_scissor(area);
    }

    /// Ends the frame drawn on `surface`, and presents it.
    pub fn end_draw(&mut self, surface: &GpuSurfaceConfigured<'_>) {
        let max_scissor = surface.size().to_rect();
        let max_viewport = max_scissor.to_float();

        let size = surface.size();
        // While the window is being resized, the surface keeps its size: see `RenderTarget`.
        let direct = surface.is_configured();

        let surface_texture = match surface.surface().lib_wgpu.get_current_texture() {
            Ok(s) => s,
            Err(wgpu::SurfaceError::Outdated | wgpu::SurfaceError::Lost) => {
                surface.reconfigure();
                return;
            }
            Err(_) => return,
        };
        let surface_view = surface_texture.texture.create_view(&wgpu::TextureViewDescriptor::default());

        let (texture_view, depth_view) = if direct {
            self.target = None;
            if self.depth.as_ref().is_none_or(|(depth_size, _)| *depth_size != size) {
                self.depth = Some((size, RenderTarget::create_depth(size).create_view(&Default::default())));
            }
            (surface_view.clone(), self.depth.as_ref().unwrap().1.clone())
        } else {
            self.depth = None;
            let capacity = RenderTarget::capacity(size, self.target.as_ref().map(|t| t.size));
            if self.target.as_ref().is_none_or(|t| t.size != capacity) {
                self.target = Some(RenderTarget::new(capacity, self.render.surface_format()));
            }
            let target = self.target.as_ref().unwrap();
            (target.color.clone(), target.depth.clone())
        };

        // A distinct uniform per draw preserves each camera when several views share a frame.
        let cameras: Vec<_> = self.immediate.render.draw_call.iter().map(|dc| {
            let buffer = GBuffer::<GMat4>::new(&[dc.camera.matrix], GBufferUsageFlags::Uniform);
            let binding = Gpu.device().create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("draw camera"),
                layout: &self.render.camera_layout,
                entries: &[wgpu::BindGroupEntry { binding: 0, resource: buffer.lib_wgpu_buffer_ref().as_entire_binding() }],
            });
            (buffer, binding)
        }).collect();
        let pipelines: Vec<_> = self.immediate.render.draw_call.iter()
            .map(|dc| self.render.pipeline(dc.render_state)).collect();

        let mut encoder = Gpu.device().create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });

        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &texture_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(self.background_color.convert()),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            self.render.begin_frame();

            if !self.immediate.render.draw_call.is_empty() {
                if !self.immediate.render.geometry.is_empty() {
                    self.immediate.render.geometry.build_in_option(&mut self.immediate_mesh);
                }

                for ((dc, (_, camera_binding)), pipeline) in self.immediate.render.draw_call.iter().zip(&cameras).zip(&pipelines) {
                    rpass.set_pipeline(pipeline);
                    rpass.set_bind_group(1, camera_binding, &[]);
                    //dbg!(&dc);

                    let Viewport { area: mut viewport, mut depth } = dc.viewport;
                    let (viewport_min_depth, viewport_max_depth) = (dc.viewport.depth.start, dc.viewport.depth.end);
                    let mut scissor: math::rectangle::Rectangle<Vector<i32, 2>> = dc.scissor;

                    viewport = max_viewport.intersect_or_empty(viewport);
                    scissor = max_scissor.intersect_or_empty(scissor);

                    if viewport.size.is_empty() || scissor.size.is_empty() {
                        continue;
                    }

                    /*
                    let viewport : Rect2i = viewport.cast_into();
                    let scissor : Rect2i = scissor.cast_into();
                    dbg!(viewport);

                    if viewport.width().is_zero() { continue; }
                    if scissor.width().is_zero() { continue; }
                    */

                    rpass.set_viewport(
                        viewport.pos.x as _,
                        viewport.pos.y as _,
                        viewport.size.x as _,
                        viewport.size.y as _,
                        viewport_min_depth,
                        viewport_max_depth,
                    );
                    rpass.set_scissor_rect(scissor.pos.x as _, scissor.pos.y as _, scissor.size.x as _, scissor.size.y as _);

                    rpass.set_bind_group(0, self.render.texture_bind_group(dc.texture.as_ref(), dc.sampler.as_ref()), &[]);

                    match &dc.geometry {
                        DrawGeometry::Immediate(im) => {
                            let Some(mesh) = self.immediate_mesh.as_ref() else {
                                continue;
                            };
                            if im.is_empty() {
                                continue;
                            }

                            rpass.set_vertex_buffer(0, mesh.vertices.lib_wgpu_slice(im.vertices));
                            rpass.set_index_buffer(mesh.indices.lib_wgpu_slice(im.indices), VertexIndex::INDEX_FORMAT);
                            //rpass.draw_indexed(0 ..(indices_len as _), 0, 0..1);
                            // Indice are relative to global big mesh, not relative to the current vertices slice passed to wgpu, hence the -(vertices_begin as i32)
                            rpass.draw_indexed(0..((im.indices.end - im.indices.start) as _), -(im.vertices.start as i32), 0..1);
                        }
                        DrawGeometry::Retain(mesh) => {
                            rpass.set_vertex_buffer(0, mesh.vertices.lib_wgpu_slice(..));
                            rpass.set_index_buffer(mesh.indices.lib_wgpu_slice(..), VertexIndex::INDEX_FORMAT);
                            rpass.draw_indexed(0..(mesh.indices.len() as _), 0, 0..1);
                        }
                    }
                }
            }
            self.render.end_frame();
        }

        if !direct {
            // The frame is on the top left of the render target: scale it on the whole surface.
            let target_size = self.target.as_ref().map(|t| t.size).unwrap_or(size);
            let format = surface_texture.texture.format();
            if self.blit.as_ref().is_none_or(|blit| blit.format != format) {
                self.blit = Some(GpuBlit::new(format));
            }
            self.blit.as_ref().unwrap().draw(&mut encoder, &texture_view, target_size, size, &surface_view);
        }

        Gpu.queue().submit(std::iter::once(encoder.finish()));
        surface_texture.present();
    }
}

impl MeshExtend for Graphics {
    fn extend_indexed(&mut self, vertex: impl IntoIterator<Item = Vertex>, index: impl IntoIterator<Item = VertexIndex>) {
        self.immediate.extend_indexed(vertex, index);
    }
    fn geometry_indexed(&mut self, vertex: &[vertex::VertexOf<3>], index: &[VertexIndex]) {
        self.immediate.geometry_indexed(vertex, index);
    }
}

impl SetDrawParam for Graphics {}
impl GetDrawParam for Graphics {}

impl SetOptionalTexture for Graphics {
    fn set_texture(&mut self, texture: impl Into<Option<Texture>>) -> &mut Self {
        self.immediate.set_texture(texture);
        self
    }
}
impl GetOptionalTexture for Graphics {
    fn texture(&self) -> Option<Texture> {
        self.immediate.texture()
    }
}

impl GetViewport for Graphics {
    fn viewport(&self) -> Viewport {
        self.immediate.viewport()
    }
}
impl SetViewport for Graphics {
    fn set_viewport(&mut self, viewport: Viewport) -> &mut Self {
        self.immediate.set_viewport(viewport);
        self
    }
}

impl GetScissor for Graphics {
    fn scissor(&self) -> Scissor {
        self.immediate.scissor()
    }
}
impl SetScissor for Graphics {
    fn set_scissor(&mut self, scissor: Scissor) -> &mut Self {
        self.immediate.set_scissor(scissor);
        self
    }
}

impl GetMatrix<float, 4, 4> for Graphics {
    fn matrix(&self) -> Matrix<float, 4, 4> {
        self.immediate.matrix()
    }
}
impl SetMatrix<float, 4, 4> for Graphics {
    fn set_matrix(&mut self, matrix: Matrix<float, 4, 4>) -> &mut Self {
        self.immediate.set_matrix(matrix);
        self
    }
}

impl GetCamera for Graphics {
    fn have_depth(&self) -> bool {
        self.immediate.have_depth()
    }
}
impl SetCamera for Graphics {
    fn set_camera(&mut self, camera: Camera) -> &mut Self {
        self.immediate.set_camera(camera);
        self
    }
}

impl GetPosition for Graphics {
    fn pos(&self) -> Vec3 {
        self.immediate.pos()
    }
}
impl SetPosition for Graphics {
    fn set_pos(&mut self, pos: Vec3) -> bool {
        self.immediate.set_pos(pos)
    }
}
impl GetScale for Graphics {
    fn scale(&self) -> Vec3 {
        self.immediate.scale()
    }
}
impl SetScale for Graphics {
    fn set_scale(&mut self, scale: Vec3) -> &mut Self {
        self.immediate.set_scale(scale);
        self
    }
}
impl RotateX for Graphics {
    fn rotate_x(&mut self, angle: Angle) -> &mut Self {
        self.immediate.rotate_x(angle);
        self
    }
}
impl RotateY for Graphics {
    fn rotate_y(&mut self, angle: Angle) -> &mut Self {
        self.immediate.rotate_y(angle);
        self
    }
}
impl RotateZ for Graphics {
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
    fn push(&mut self, value: T) -> Self::Output {
        Push::push(&mut self.immediate, value)
    }
}
impl<T> Pop<T> for Graphics
where
    ImmediateRenderBuilder: Pop<T>,
{
    fn pop(&mut self) -> Option<T> {
        Pop::pop(&mut self.immediate)
    }
}
/*
impl SetBackgroundColor for Graphics
{
    fn set_background_color(&mut self, color: Color) -> &mut Self
    {
        self.background_color = color;
        self
    }
}
*/

pub(crate) trait ExternLibConvert<Output> {
    fn convert(self) -> Output;
}
impl<T> ExternLibConvert<wgpu::Color> for T
where
    T: IColor,
    f64: CastRangeFrom<<T as IColor>::Component>,
{
    fn convert(self) -> wgpu::Color {
        let Rgba { r, g, b, a } = IColor::to_rgba_of::<f64>(self);
        wgpu::Color { r, g, b, a }
    }
}

impl GetOptionalSampler for Graphics {
    fn sampler(&self) -> Option<GpuSampler> {
        self.immediate.sampler()
    }
}
impl SetOptionalSampler for Graphics {
    fn set_sampler(&mut self, sampler: impl Into<Option<GpuSampler>>) -> &mut Self {
        self.immediate.set_sampler(sampler);
        self
    }
}

impl GetRenderState for Graphics {
    fn render_state(&self) -> RenderState { self.immediate.render_state() }
}
impl SetRenderState for Graphics {
    fn set_render_state(&mut self, state: RenderState) -> &mut Self { self.immediate.set_render_state(state); self }
    fn set_blend_mode(&mut self, mode: BlendMode) -> &mut Self { self.immediate.set_blend_mode(mode); self }
    fn set_depth_test(&mut self, test: DepthTest) -> &mut Self { self.immediate.set_depth_test(test); self }
    fn set_cull_mode(&mut self, mode: CullMode) -> &mut Self { self.immediate.set_cull_mode(mode); self }
}
