use hexga_graphics::gpu::experimental::WgpuSliceable;

use super::*;

/// The gpu state used to render the draw calls: the pipeline, its bind groups and their layouts.
#[derive(Debug)]
pub(crate) struct GpuRender {
    /// Shared by all geometry: depth writes and LessEqual depth testing are always enabled.
    pub(crate) pipeline: RenderPipeline,

    pub(crate) camera_layout: wgpu::BindGroupLayout,

    /// Layout of the texture bind group (group 0): the texture, then its sampler.
    pub(crate) texture_bind_group_layout: wgpu::BindGroupLayout,
    /// Bind group of each texture drawn during the current frame.
    texture_bind_groups: HashMap<TextureSampled, wgpu::BindGroup>,
    /// Bind group of each texture drawn during the last frame, moved to [`Self::texture_bind_groups`] when drawn again.
    last_texture_bind_groups: HashMap<TextureSampled, wgpu::BindGroup>,

    /// Used by the draw calls without texture: sampling it gives the vertex color.
    pub(crate) white_pixel: Texture,
}

impl GpuRender {
    pub(crate) fn new(surface_format: wgpu::TextureFormat) -> Self {
        let shader = Gpu.device().create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        let texture_bind_group_layout = Gpu.device().create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
            label: Some("texture_bind_group_layout"),
        });

        let camera_layout = Gpu.device().create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
            label: Some("camera_layout"),
        });

        let render_pipeline_layout = Gpu.device().create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Render Pipeline Layout"),
            bind_group_layouts: &[&texture_bind_group_layout, &camera_layout],
            push_constant_ranges: &[],
        });

        let pipeline = Gpu.device().create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(&render_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Vertex::lib_wgpu_vertex_description()],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    // Transparent texels (and vertex colors) blend with what is behind them.
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None, //Some(VertexIndex::GPU_INDEX_FORMAT),
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                // Setting this to anything other than Fill requires Features::POLYGON_MODE_LINE
                // or Features::POLYGON_MODE_POINT
                polygon_mode: wgpu::PolygonMode::Fill,
                // Requires Features::DEPTH_CLIP_CONTROL
                unclipped_depth: false,
                // Requires Features::CONSERVATIVE_RASTERIZATION
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            // Useful for optimizing shader compilation on Android
            cache: None,
            multiview: None,
        });

        Self {
            pipeline,
            camera_layout,
            texture_bind_group_layout,
            texture_bind_groups: ___(),
            last_texture_bind_groups: ___(),
            white_pixel: Texture::from(Image::sized_one(ColorU8::WHITE)),
        }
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

    /// The bind group of the texture, or of [`Self::white_pixel`] without texture.
    ///
    /// Reuses the bind group of the last frame when the texture is drawn again.
    /// The cache key includes the sampler override, when present.
    pub(crate) fn texture_bind_group(&mut self, texture: Option<&Texture>, sampler: Option<&GpuSampler>) -> &wgpu::BindGroup {
        let mut texture = TextureSampled::from(texture.unwrap_or(&self.white_pixel).clone());
        if let Some(sampler) = sampler {
            texture.sampler = sampler.clone();
        }
        if !self.texture_bind_groups.contains_key(&texture) {
            let bind_group = self
                .last_texture_bind_groups
                .remove(&texture)
                .unwrap_or_else(|| Self::create_texture_bind_group(&self.texture_bind_group_layout, &texture));
            self.texture_bind_groups.insert(texture.clone(), bind_group);
        }
        &self.texture_bind_groups[&texture]
    }

    fn create_texture_bind_group(layout: &wgpu::BindGroupLayout, texture: &TextureSampled) -> wgpu::BindGroup {
        Gpu.device().create_bind_group(&wgpu::BindGroupDescriptor {
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(texture.texture.lib_wgpu_view()),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&texture.sampler.lib_wgpu),
                },
            ],
            label: Some("texture_bind_group"),
        })
    }
}
