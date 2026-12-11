use hexga_graphics::gpu::{GpuSampler, experimental::WgpuSliceable};

use super::*;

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
    surface_format: wgpu::TextureFormat,

    /// Layout of the uniform of a draw call (group 1): its camera, then the parameters of its shader.
    pub(crate) draw_layout: wgpu::BindGroupLayout,

    /// Layout of the texture bind group (group 0): the textures, then their samplers.
    pub(crate) texture_bind_group_layout: wgpu::BindGroupLayout,
    /// Bind group of the textures of each draw call of the current frame.
    texture_bind_groups: HashMap<BoundGpuTextures, wgpu::BindGroup>,
    /// Bind group of the textures of each draw call of the last frame, moved to [`Self::texture_bind_groups`] when drawn again.
    last_texture_bind_groups: HashMap<BoundGpuTextures, wgpu::BindGroup>,

    /// Used by the draw calls without texture: sampling it gives the vertex color. It has its own gpu texture, not a place in the
    /// atlas: the size of the pages of the atlas can still change.
    pub(crate) white_pixel: TextureSampled,
}

impl GpuRender {
    pub(crate) fn new(surface_format: wgpu::TextureFormat) -> Self {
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
                    has_dynamic_offset: false,
                    min_binding_size: None,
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

        Self {
            pipelines: HashMap::new(),
            default_shader: Shader::default(),
            pipeline_layout: render_pipeline_layout,
            surface_format,
            draw_layout,
            texture_bind_group_layout,
            texture_bind_groups: ___(),
            last_texture_bind_groups: ___(),
            white_pixel: TextureSampled::from(Texture::from(GpuTexture::from(&Image::sized_one(ColorU8::WHITE)))),
        }
    }

    /// The format the frames are drawn with.
    pub(crate) fn surface_format(&self) -> wgpu::TextureFormat {
        self.surface_format
    }

    /// Creates a pipeline only when a draw uses a new combination of states.
    pub(crate) fn pipeline(&mut self, state: RenderState, shader: Option<&Shader>, format: wgpu::TextureFormat) -> RenderPipeline {
        let shader = shader.unwrap_or(&self.default_shader).clone();
        let key = (state, shader.clone(), format);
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
            let texture = textures[i].as_ref().unwrap_or(&self.white_pixel).clone();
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

    /// The uniform of a draw call (group 1): its camera, the parameters of its shader, then where each texture is in its gpu
    /// texture, and how it is read outside of it (the shader does it, see `shader_base.wgsl`).
    pub(crate) fn draw_uniform(&self, dc: &DrawCall) -> wgpu::BindGroup {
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
        let params = GMat4::from_col(dc.shader_params.into());
        let uv_rects = GMat4::from_col(rects.into());
        let uv_addresses = GMat4::from_col([gvec4(addresses[0], addresses[1], addresses[2], addresses[3]), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO].into());
        // A distinct uniform per draw preserves each camera when several views share a frame.
        let buffer = GBuffer::<GMat4>::new(&[dc.camera.matrix, params, uv_rects, uv_addresses], GBufferUsageFlags::Uniform);
        Gpu.device().create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("draw uniform"),
            layout: &self.draw_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: buffer.lib_wgpu_buffer_ref().as_entire_binding() }],
        })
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
