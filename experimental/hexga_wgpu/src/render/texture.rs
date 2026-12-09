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

    pub fn gpu_texture(&self) -> &GpuTexture {
        &self.texture
    }
    
    /// Reads another gpu texture with the same sampler.
    pub fn set_texture(&mut self, texture: GpuTexture) -> &mut Self {
        self.view = texture.lib_wgpu.create_view(&wgpu::TextureViewDescriptor::default());
        self.texture = texture;
        self
    }
    /// Same sampler, another gpu texture.
    pub fn with_texture(mut self, texture: GpuTexture) -> Self {
        self.set_texture(texture);
        self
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
}

/// Size in pixels.
impl GetSize<int, 2> for Texture {
    fn size(&self) -> Vec2i {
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

/// Reads the pixels back from the gpu (blocking), see [`GpuTexture`].
impl TryFrom<&Texture> for Image {
    type Error = EncodeError;
    fn try_from(texture: &Texture) -> Result<Self, Self::Error> {
        Self::try_from(texture.gpu_texture())
    }
}
impl TryFrom<Texture> for Image {
    type Error = EncodeError;
    fn try_from(texture: Texture) -> Result<Self, Self::Error> {
        Self::try_from(&texture)
    }
}

#[cfg(feature = "serde")]
impl Serialize for Texture {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.gpu_texture().serialize(serializer)
    }
}
/// Saved as the [`Image`] read back from the gpu, without its sampler.
impl Save for Texture {
    fn save_custom_extensions() -> impl Iterator<Item = &'static extension> {
        GpuTexture::save_custom_extensions()
    }
    fn save_to_writer_with_custom_extension<'ext, W>(&self, writer: W, extension: Option<&'ext extension>) -> EncodeResult<hexga::encoding::DeducedExtension<'ext>>
    where
        W: std::io::Write,
    {
        self.gpu_texture().save_to_writer_with_custom_extension(writer, extension)
    }
}
