use hexga_graphics::gpu::{GpuSampler, experimental::WgpuSliceable};

use super::*;

/// The size of the uniform of a draw call, in bytes: 5 matrices (see [`GpuRender::draw_uniform_matrices`]).
const DRAW_UNIFORM_SIZE: u64 = 5 * size_of::<GMat4>() as u64;

fn shader_param_matrices(params: ShaderParams) -> [GMat4; 2] {
    let [p0, p1, p2, p3, p4, p5] = params;
    [
        GMat4::from_col([p0, p1, p2, p3].into()),
        GMat4::from_col([p4, p5, GVec4::ZERO, GVec4::ZERO].into()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_params_fill_two_matrices_with_zero_padding() {
        let params = std::array::from_fn(|i| GVec4::splat(i as Gfloat));
        let [first, second] = shader_param_matrices(params);
        assert_eq!(first, GMat4::from_col([params[0], params[1], params[2], params[3]].into()));
        assert_eq!(second, GMat4::from_col([params[4], params[5], GVec4::ZERO, GVec4::ZERO].into()));
        assert_eq!(DRAW_UNIFORM_SIZE, 5 * size_of::<GMat4>() as u64);
    }
}

/// The textures of a draw call, with the ones it doesn't have replaced by a white pixel, each with the sampler used to read it.
type BoundTextures = [TextureSampled; MAX_TEXTURES];

/// What is bound for the textures of a draw call: the gpu texture of each one (that can have several textures, see [`Texture`]), and
/// how it is filtered. The part of the gpu texture, and the address, are in the uniform: so two draw calls that read other
/// textures of the same gpu textures share the bind group.
type BoundGpuTextures = [(GpuTexture, SamplerFilter); MAX_TEXTURES];

/// The gpu state used to render the draw calls: the pipeline, its bind groups and their layouts.
#[derive(Debug)]
pub(crate) struct GpuRender {
    pipelines: HashMap<(RenderState, Shader, wgpu::TextureFormat), RenderPipeline>,
    /// Used by the draw calls without shader.
    default_shader: Shader,
    pipeline_layout: wgpu::PipelineLayout,

    /// Layout of the uniform of a draw call (group 1): its camera, then the parameters of its shader. Bound at the offset of
    /// the draw call in [`Self::draw_uniforms`].
    pub(crate) draw_layout: wgpu::BindGroupLayout,
    /// The uniform of each draw call of the frame, one after the other ([`Self::draw_uniform_stride`] matrices each): one
    /// buffer for every frame, that only grows.
    draw_uniforms: GVec<GMat4>,
    /// The uniforms of the frame, before they are written in [`Self::draw_uniforms`]: kept to not allocate them each frame.
    draw_uniforms_data: Vec<GMat4>,
    /// The bind group of [`Self::draw_uniforms`], and the buffer it binds: made again when the buffer grows.
    draw_uniforms_bind_group: Option<(wgpu::Buffer, wgpu::BindGroup)>,
    /// The matrices from a uniform to the next one: the gpu needs aligned offsets.
    draw_uniform_stride: usize,

    /// Layout of the texture bind group (group 0): the textures, then their samplers.
    pub(crate) texture_bind_group_layout: wgpu::BindGroupLayout,
    /// Bind group of the textures of each draw call of the current frame.
    texture_bind_groups: HashMap<BoundGpuTextures, wgpu::BindGroup>,
    /// Bind group of the textures of each draw call of the last frame, moved to [`Self::texture_bind_groups`] when drawn again.
    last_texture_bind_groups: HashMap<BoundGpuTextures, wgpu::BindGroup>,

    /// A single white pixel, in the atlas.
    /// Used by the draw calls without texture: sampling it gives the vertex color. Being in the atlas, the draws without
    /// texture can share their bind group with the textured draws of the same page.
    pub(crate) white_pixel: TextureSampled,
}

impl GpuRender {
    pub(crate) fn new() -> Self {
        let entry = |binding: usize, ty| wgpu::BindGroupLayoutEntry { binding: binding as u32, visibility: wgpu::ShaderStages::FRAGMENT, ty, count: None };
        let textures = (0..MAX_TEXTURES).map(|i| {
            entry(i, wgpu::BindingType::Texture {
                multisampled: false,
                view_dimension: wgpu::TextureViewDimension::D2,
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
            })
        });
        let samplers = (0..MAX_TEXTURES).map(|i| entry(MAX_TEXTURES + i, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)));
        let texture_bind_group_layout = Gpu.device().create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &textures.chain(samplers).collect::<Vec<_>>(),
            label: Some("texture_bind_group_layout"),
        });

        let draw_layout = Gpu.device().create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(DRAW_UNIFORM_SIZE),
                },
                count: None,
            }],
            label: Some("draw_layout"),
        });

        let render_pipeline_layout = Gpu.device().create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Render Pipeline Layout"),
            bind_group_layouts: &[&texture_bind_group_layout, &draw_layout],
            push_constant_ranges: &[],
        });

        // The offsets of the uniforms are aligned: at most 256 bytes, the size of a uniform.
        let alignment = Gpu.device().limits().min_uniform_buffer_offset_alignment as u64;
        let draw_uniform_stride = (DRAW_UNIFORM_SIZE.next_multiple_of(alignment) / size_of::<GMat4>() as u64) as usize;

        Self {
            pipelines: HashMap::new(),
            default_shader: Shader::default(),
            pipeline_layout: render_pipeline_layout,
            draw_layout,
            draw_uniforms: GVec::with_capacity_and_param(draw_uniform_stride * 64, GBufferUsageFlags::Uniform | GBufferUsageFlags::CopyDest),
            draw_uniforms_data: Vec::new(),
            draw_uniforms_bind_group: None,
            draw_uniform_stride,
            texture_bind_group_layout,
            texture_bind_groups: ___(),
            last_texture_bind_groups: ___(),
            white_pixel: TextureSampled::from(Texture::from(&Image::sized_one(ColorU8::WHITE))),
        }
    }


    /// Creates a pipeline only when a draw uses a new combination of states.
    pub(crate) fn pipeline(&mut self, state: RenderState, shader: Option<&Shader>, format: wgpu::TextureFormat) -> RenderPipeline {
        let shader = shader.unwrap_or(&self.default_shader).clone_handle();
        let key = (state, shader.clone_handle(), format);
        if let Some(pipeline) = self.pipelines.get(&key) {
            return pipeline.clone();
        }
        let pipeline = Gpu.device().create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(&self.pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader.lib_wgpu,
                entry_point: Some("vs_main"),
                buffers: &[Vertex::lib_wgpu_vertex_description()],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader.lib_wgpu,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: match state.blend_mode {
                        BlendMode::Opaque => None,
                        BlendMode::Alpha => Some(wgpu::BlendState::ALPHA_BLENDING),
                        BlendMode::Additive => Some(wgpu::BlendState {
                            color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::SrcAlpha, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
                            alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
                        }),
                    },
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: match state.cull_mode {
                    CullMode::None => None,
                    CullMode::Front => Some(wgpu::Face::Front),
                    CullMode::Back => Some(wgpu::Face::Back),
                },
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: RenderTarget::DEPTH_FORMAT,
                depth_write_enabled: state.depth_test != DepthTest::Disabled,
                depth_compare: match state.depth_test {
                    DepthTest::Disabled => wgpu::CompareFunction::Always,
                    DepthTest::Less => wgpu::CompareFunction::Less,
                    DepthTest::LessEqual => wgpu::CompareFunction::LessEqual,
                },
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            cache: None,
            multiview: None,
        });
        self.pipelines.insert(key, pipeline.clone());
        pipeline
    }

    /// Starts a frame: the bind groups of the last frame can be reused by [`Self::texture_bind_group`].
    pub(crate) fn begin_frame(&mut self) {
        self.last_texture_bind_groups.clear();
        std::mem::swap(&mut self.texture_bind_groups, &mut self.last_texture_bind_groups);
    }

    /// Ends a frame: drops the bind groups of the textures that were not drawn again.
    pub(crate) fn end_frame(&mut self) {
        self.last_texture_bind_groups.clear();
    }

    /// The textures of a draw call, with [`Self::white_pixel`] for the missing ones, and the sampler override on all of them when
    /// present.
    fn bound_textures(&self, textures: &SampledTextures, sampler: Option<Sampler>) -> BoundTextures {
        std::array::from_fn(|i| {
            let texture = textures[i].as_ref().unwrap_or(&self.white_pixel).clone_handle();
            match sampler {
                Some(sampler) => texture.with_sampler(sampler),
                None => texture,
            }
        })
    }

    /// The bind group of the textures, with [`Self::white_pixel`] for the missing ones.
    ///
    /// Reuses the bind group of the last frame when the textures are drawn again.
    /// The cache key includes the sampler override, when present.
    pub(crate) fn texture_bind_group(&mut self, textures: &SampledTextures, sampler: Option<Sampler>) -> &wgpu::BindGroup {
        let bound = self.bound_textures(textures, sampler);
        let key: BoundGpuTextures = std::array::from_fn(|i| (bound[i].raw().clone_handle(), bound[i].sampler.filter));
        if !self.texture_bind_groups.contains_key(&key) {
            let bind_group = self
                .last_texture_bind_groups
                .remove(&key)
                .unwrap_or_else(|| Self::create_texture_bind_group(&self.texture_bind_group_layout, &key));
            self.texture_bind_groups.insert(key.clone(), bind_group);
        }
        &self.texture_bind_groups[&key]
    }

    /// Writes the uniform of each draw call in one buffer, kept between the frames: see [`Self::draw_uniform`].
    pub(crate) fn write_draw_uniforms(&mut self, draw_calls: &[DrawCall]) {
        let mut data = std::mem::take(&mut self.draw_uniforms_data);
        data.clear();
        // The same time for every draw call of the frame.
        let time = TimeOf::<f64>::since_launch().secs() as Gfloat;
        for dc in draw_calls {
            data.extend(self.draw_uniform_matrices(dc, time));
            data.resize(data.len().next_multiple_of(self.draw_uniform_stride), GMat4::ZERO);
        }
        self.draw_uniforms.reset(&data);
        self.draw_uniforms_data = data;

        let buffer = self.draw_uniforms.lib_wgpu_buffer_ref();
        if self.draw_uniforms_bind_group.as_ref().is_none_or(|(bound, _)| bound != buffer) {
            let bind_group = Gpu.device().create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("draw uniforms"),
                layout: &self.draw_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer, offset: 0, size: wgpu::BufferSize::new(DRAW_UNIFORM_SIZE) }),
                }],
            });
            self.draw_uniforms_bind_group = Some((buffer.clone(), bind_group));
        }
    }

    /// The bind group of the uniforms (group 1), and the offset of the one of the draw call `index`, written by
    /// [`Self::write_draw_uniforms`].
    pub(crate) fn draw_uniform(&self, index: usize) -> (&wgpu::BindGroup, u32) {
        let (_, bind_group) = self.draw_uniforms_bind_group.as_ref().expect("the uniforms of the frame are written first");
        (bind_group, (index * self.draw_uniform_stride * size_of::<GMat4>()) as u32)
    }

    /// The uniform of a draw call (group 1): its camera, the parameters of its shader, then where each texture is in its gpu
    /// texture, how it is read outside of it (the shader does it, see `shader_base.wgsl`), and the time (`time()` in a shader).
    fn draw_uniform_matrices(&self, dc: &DrawCall, time: Gfloat) -> [GMat4; 5] {
        let bound = self.bound_textures(&dc.textures, dc.sampler);
        let rects: [GVec4; MAX_TEXTURES] = std::array::from_fn(|i| {
            let rect = bound[i].uv_rect();
            gvec4(rect.pos.x, rect.pos.y, rect.size.x, rect.size.y)
        });
        let addresses: [Gfloat; MAX_TEXTURES] = std::array::from_fn(|i| match bound[i].sampler.address {
            SamplerAddress::ClampToEdge => 0.,
            SamplerAddress::Repeat => 1.,
            SamplerAddress::MirrorRepeat => 2.,
        });
        let [params_0, params_1] = shader_param_matrices(dc.shader_params);
        let uv_rects = GMat4::from_col(rects.into());
        let uv_addresses = GMat4::from_col([gvec4(addresses[0], addresses[1], addresses[2], addresses[3]), gvec4(time, 0., 0., 0.), GVec4::ZERO, GVec4::ZERO].into());
        // A distinct uniform per draw preserves each camera when several views share a frame.
        [dc.camera.matrix, params_0, params_1, uv_rects, uv_addresses]
    }

    fn create_texture_bind_group(layout: &wgpu::BindGroupLayout, textures: &BoundGpuTextures) -> wgpu::BindGroup {
        let views = textures.iter().enumerate().map(|(i, (texture, _))| wgpu::BindGroupEntry {
            binding: i as u32,
            resource: wgpu::BindingResource::TextureView(texture.lib_wgpu_view()),
        });
        // Kept alive until the bind group is created: the entries borrow them. The address is the one of the shader: the gpu
        // texture can have other textures, so the sampler clamps.
        let gpu_samplers: [GpuSampler; MAX_TEXTURES] = std::array::from_fn(|i| GpuSampler::from(Sampler::new(textures[i].1, SamplerAddress::ClampToEdge)));
        let samplers = gpu_samplers.iter().enumerate().map(|(i, sampler)| wgpu::BindGroupEntry {
            binding: (MAX_TEXTURES + i) as u32,
            resource: wgpu::BindingResource::Sampler(&sampler.lib_wgpu),
        });
        Gpu.device().create_bind_group(&wgpu::BindGroupDescriptor {
            layout,
            entries: &views.chain(samplers).collect::<Vec<_>>(),
            label: Some("texture_bind_group"),
        })
    }
}
