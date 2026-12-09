use super::*;

/// A texture that can be drawn on, then drawn like any other texture (see [`Self::texture`]). It has its own depth.
///
/// Cheap to clone: it only holds handles. Two targets are equal when they share the same gpu texture.
/// Transparent black until something is drawn on it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RenderTarget {
    texture: Texture,
    depth: wgpu::TextureView,
}
impl CloneHandle for RenderTarget {}

impl RenderTarget {
    pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
    pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

    /// `size` is in pixels, clamped between one and the largest size of the gpu.
    pub fn new(size: Vec2i) -> Self {
        let max = Gpu.device().limits().max_texture_dimension_2d as int;
        let size = size.max(one()).min(Vec2i::splat(max));
        let color = Self::create(size, Self::FORMAT, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC);
        Self {
            texture: GpuTexture::from(color).into(),
            depth: Self::create_depth(size),
        }
    }

    /// What was drawn on the target. It can't be drawn on the target itself.
    pub fn texture(&self) -> &Texture {
        &self.texture
    }
    pub fn lib_wgpu_depth_view(&self) -> &wgpu::TextureView {
        &self.depth
    }

    /// The depth needed to draw on a color of this size.
    pub fn create_depth(size: Vec2i) -> wgpu::TextureView {
        Self::create(size, Self::DEPTH_FORMAT, wgpu::TextureUsages::RENDER_ATTACHMENT).create_view(&Default::default())
    }

    fn create(size: Vec2i, format: wgpu::TextureFormat, usage: wgpu::TextureUsages) -> wgpu::Texture {
        Gpu.device().create_texture(&wgpu::TextureDescriptor {
            label: Some("render target"),
            size: wgpu::Extent3d { width: size.x as u32, height: size.y as u32, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
    }
}
/// Size in pixels.
impl GetSize<int, 2> for RenderTarget {
    fn size(&self) -> Vec2i {
        self.texture.size()
    }
}

impl From<RenderTarget> for Texture {
    fn from(target: RenderTarget) -> Self {
        target.texture
    }
}
