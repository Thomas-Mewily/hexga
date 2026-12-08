use super::*;
use hexga::image::ImageBaseOf;

/// A texture ready to be drawn: a [`GpuTexture`], and the [`GpuSampler`] that reads it.
///
/// Cheap to clone: it only holds handles. Two textures are equal when they share the same gpu texture and sampler.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Texture {
    texture: GpuTexture,
    sampler: GpuSampler,
    /// View on the whole texture, used to bind it.
    view: wgpu::TextureView,
}
impl CloneHandle for Texture {}

impl Texture {
    pub fn new(texture: GpuTexture, sampler: GpuSampler) -> Self {
        let view = texture.lib_wgpu.create_view(&wgpu::TextureViewDescriptor::default());
        Self { texture, sampler, view }
    }

    pub fn texture(&self) -> &GpuTexture {
        &self.texture
    }
    pub fn sampler(&self) -> &GpuSampler {
        &self.sampler
    }
    /// The view on the whole texture, to bind it with its sampler.
    pub fn lib_wgpu_view(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// Same texture, read with another sampler (ex: [`GpuSampler::new_pixel_art`]).
    pub fn with_sampler(self, sampler: GpuSampler) -> Self {
        Self { sampler, ..self }
    }
    pub fn set_sampler(&mut self, sampler: GpuSampler) -> &mut Self {
        self.sampler = sampler;
        self
    }

    /// Size in pixels.
    pub fn size(&self) -> Vec2i {
        let size = self.texture.lib_wgpu.size();
        Vec2i::new(size.width as _, size.height as _)
    }
}

/// Read with the default sampler ([`GpuSampler::default`]).
impl From<GpuTexture> for Texture {
    fn from(texture: GpuTexture) -> Self {
        Self::new(texture, GpuSampler::default())
    }
}
impl From<Texture> for GpuTexture {
    fn from(texture: Texture) -> Self {
        texture.texture
    }
}

/// Read with the default sampler ([`GpuSampler::default`]).
impl<Idx> From<&ImageBaseOf<RgbaU8, Idx>> for Texture
where
    Idx: Integer,
{
    fn from(image: &ImageBaseOf<RgbaU8, Idx>) -> Self {
        GpuTexture::from(image).into()
    }
}
/// Read with the default sampler ([`GpuSampler::default`]).
impl<C, Idx> From<ImageBaseOf<C, Idx>> for Texture
where
    C: IColor<ToRgba<u8> = RgbaU8>,
    Idx: Integer,
    u8: CastRangeFrom<C::Component>,
{
    fn from(image: ImageBaseOf<C, Idx>) -> Self {
        GpuTexture::from(image).into()
    }
}

impl Load for Texture {
    fn load_custom_extensions() -> impl Iterator<Item = &'static extension> {
        GpuTexture::load_custom_extensions()
    }

    fn load_from_reader_with_custom_extension<R>(reader: R, extension: Option<&extension>) -> EncodeResult<Self>
    where
        Self: Sized,
        R: std::io::Read,
    {
        GpuTexture::load_from_reader_with_custom_extension(reader, extension).map(Self::from)
    }
}
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Texture {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Ok(GpuTexture::deserialize(deserializer)?.into())
    }
}

/// A texture paired with an explicit sampler. `sampler` overrides the texture's default sampler.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TextureSampled {
    pub texture: Texture,
    pub sampler: GpuSampler,
}
impl CloneHandle for TextureSampled {}
impl TextureSampled {
    pub fn new(texture: Texture, sampler: GpuSampler) -> Self {
        Self { texture, sampler }
    }
}
impl From<Texture> for TextureSampled {
    fn from(texture: Texture) -> Self {
        let sampler = texture.sampler().clone();
        Self { texture, sampler }
    }
}
impl From<TextureSampled> for Texture {
    fn from(sampled: TextureSampled) -> Self {
        sampled.texture.with_sampler(sampled.sampler)
    }
}
