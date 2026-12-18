use super::*;
use hexga::image::ImageBaseOf;

/// A texture on the gpu, and its view: to read it with a sampler, see [`Sampled`].
///
/// Cheap to clone: it only holds handles. Two are equal when they are the same gpu texture.
///
/// Counted by [`GpuMemory::Textures`] until its last clone is dropped.
#[derive(Debug, Clone)]
pub struct GpuTexture {
    pub lib_wgpu: wgpu::Texture,
    /// On the whole texture, created with it: used to bind it.
    view: wgpu::TextureView,
    /// Shared by the clones.
    allocation: Arc<GpuAllocation>,
}
impl CloneHandle for GpuTexture {}
impl PartialEq for GpuTexture {
    fn eq(&self, other: &Self) -> bool {
        self.lib_wgpu == other.lib_wgpu
    }
}
impl Eq for GpuTexture {}
impl std::hash::Hash for GpuTexture {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.lib_wgpu.hash(state);
    }
}
impl GpuTexture {
    /// The view on the whole texture, to bind it with a sampler.
    pub fn lib_wgpu_view(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// The bytes of the texture on the gpu, estimated from its size, format, mip levels and samples (the gpu can pad it):
    /// what [`GpuMemory::Textures`] counts for it.
    pub fn gpu_bytes(&self) -> u64 {
        self.allocation.bytes() as u64
    }
}
/// The texture is counted by [`GpuMemory::Textures`] from then on, even when it was made before: a texture of the window
/// read back this way is counted while it is read.
impl From<wgpu::Texture> for GpuTexture {
    fn from(wgpu: wgpu::Texture) -> Self {
        let view = wgpu.create_view(&wgpu::TextureViewDescriptor::default());
        let allocation = Arc::new(GpuAllocation::new(GpuMemory::Textures, stats::texture_bytes(&wgpu)));
        Self { lib_wgpu: wgpu, view, allocation }
    }
}
/// The texture is no longer counted by [`GpuMemory::Textures`] once its last [`GpuTexture`] is dropped, even if the wgpu
/// texture lives on.
impl From<GpuTexture> for wgpu::Texture {
    fn from(value: GpuTexture) -> Self {
        value.lib_wgpu
    }
}

impl Load for GpuTexture {
    fn load_custom_extensions() -> impl Iterator<Item = &'static extension> {
        Image::load_custom_extensions()
    }

    fn load_from_reader_with_custom_extension<R>(reader: R, extension: Option<&extension>) -> EncodeResult<Self>
    where
        Self: Sized,
        R: std::io::Read,
    {
        if Gpu::is_not_init() {
            return Err(EncodeError::custom("The Gpu was not initialized"));
        }
        let img = Image::load_from_reader_with_custom_extension(reader, extension)?;
        Ok(Self::from(img))
    }
}
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for GpuTexture {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Ok(Image::deserialize(deserializer)?.into())
    }
}
impl<Idx> From<&ImageBaseOf<RgbaU8, Idx>> for GpuTexture
where
    Idx: Integer,
{
    fn from(value: &ImageBaseOf<RgbaU8, Idx>) -> Self {
        Self::from_image_with_format(value, TextureFormat::RgbaU8Srgb)
    }
}
/// Size in pixels.
impl GetSize<int, 2> for GpuTexture {
    fn size(&self) -> Vec2i {
        vec2i(self.lib_wgpu.width() as _, self.lib_wgpu.height() as _)
    }
}

impl GpuTexture {
    /// Overwrites the pixels of `rect`, the other ones are kept: updating a part of a texture costs the size of this part.
    ///
    /// Like the position of an image, the y of `rect` goes up. `pixels` are the ones of the rectangle, its top row first:
    /// the order of an image in memory. They are converted to texels first when they are not ones (see [`GpuPixel`]), then
    /// written by [`Self::write_texels`], which tells what the texture needs and when nothing is written.
    pub fn write_pixels<C: GpuPixel>(&self, rect: Rect2i, pixels: &[C]) -> bool {
        self.write_texels(rect, &C::to_texels(pixels))
    }

    /// Overwrites the texels of `rect`, the other ones are kept: [`Self::write_pixels`] without a conversion.
    ///
    /// The texture must have the format of the texel (see [`GpuTexel`]), or one with the same size for a texel (ex: `Rgba8Unorm`
    /// for [`RgbaU8`]), and [`wgpu::TextureUsages::COPY_DST`]: like the ones created from an image.
    ///
    /// Nothing is written and `false` is returned when `rect` is not inside the texture, or when `texels` doesn't have
    /// exactly one texel for each position of `rect`, or when the texel is not the size of a texel of the texture, or when the
    /// texture can't be written (it has no [`wgpu::TextureUsages::COPY_DST`], like the one of a [`RenderTarget`]).
    pub fn write_texels<T: GpuTexel>(&self, rect: Rect2i, texels: &[T]) -> bool {
        let size = self.size();
        let end = rect.pos + rect.size;
        let inside = rect.pos.x >= 0 && rect.pos.y >= 0 && rect.size.x >= 0 && rect.size.y >= 0 && end.x <= size.x && end.y <= size.y;
        let texel = self.lib_wgpu.format().block_copy_size(None);
        let writable = self.lib_wgpu.usage().contains(wgpu::TextureUsages::COPY_DST);
        if !inside || !writable || texels.len() != rect.size.area_usize() || texel != Some(core::mem::size_of::<T>() as u32) {
            return false;
        }
        if texels.is_empty() {
            return true;
        }
        let (width, height) = (rect.size.x as u32, rect.size.y as u32);
        count_upload(core::mem::size_of_val(texels));
        Gpu.queue().write_texture(
            wgpu::TexelCopyTextureInfo {
                aspect: wgpu::TextureAspect::All,
                texture: &self.lib_wgpu,
                mip_level: 0,
                // The memory starts with the top row.
                origin: wgpu::Origin3d {
                    x: rect.pos.x as u32,
                    y: (size.y - end.y) as u32,
                    z: 0,
                },
            },
            bit::transmute_slice(texels),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(core::mem::size_of::<T>() as u32 * width),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        true
    }

    /// A transparent texture of `size` pixels, that can be sampled, read, written and copied from. `size` is clamped between one
    /// and the largest size of the gpu.
    ///
    /// # Panics
    /// When the gpu device can't create a texture of `format`: see [`TextureFormat::assert_supported`].
    pub fn new(size: Vec2i, format: TextureFormat) -> Self {
        format.assert_supported();
        let max = Gpu.device().limits().max_texture_dimension_2d as int;
        let size = size.max(one()).min(Vec2i::splat(max));
        Self::from(Gpu.device().create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: size.x as u32, height: size.y as u32, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: format.into(),
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        }))
    }

    fn from_image_with_format<Idx: Integer>(value: &ImageBaseOf<RgbaU8, Idx>, format: TextureFormat) -> Self {
        let dimensions = value.size();
        let dimensions_u32 = dimensions.map_into(|v| v.to_u32());

        let size = wgpu::Extent3d {
            width: dimensions_u32.x,
            height: dimensions_u32.y,
            depth_or_array_layers: 1,
        };
        let texture = Self::new(dimensions.map_into(|v| v.to_u32() as int), format);

        let pixels = bit::transmute_slice(value.pixels());
        count_upload(pixels.len());
        Gpu.queue().write_texture(
            wgpu::TexelCopyTextureInfo {
                aspect: wgpu::TextureAspect::All,
                texture: &texture.lib_wgpu,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
            },
            pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * dimensions_u32.x),
                rows_per_image: Some(dimensions_u32.y),
            },
            size,
        );
        texture
    }
}

impl<C, Idx> From<ImageBaseOf<C, Idx>> for GpuTexture
where
    C: IColor<ToRgba<u8> = RgbaU8>,
    Idx: Integer,
    u8: CastRangeFrom<C::Component>,
{
    fn from(value: ImageBaseOf<C, Idx>) -> Self {
        let rgba8 = value.to_rgba_u8();
        Self::from(&rgba8)
    }
}

/// A copy of a texture in a buffer, sent to the gpu: what [`TryFrom<&GpuTexture> for Image`] and [`GpuTexture::read_back_then`]
/// read once the gpu did it.
struct ReadBack {
    buffer: wgpu::Buffer,
    width: u32,
    height: u32,
    swap_red_blue: bool,
}

impl ReadBack {
    /// Asks the gpu to copy the texture in a buffer that can be read.
    fn start(texture: &GpuTexture) -> EncodeResult<Self> {
        if Gpu::is_not_init() {
            return Err(EncodeError::custom("The Gpu was not initialized"));
        }
        let texture = &texture.lib_wgpu;
        let swap_red_blue = match texture.format() {
            wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Rgba8UnormSrgb => false,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb => true,
            format => return Err(EncodeError::custom(format!("can't read back a texture of format {format:?}"))),
        };
        if !texture.usage().contains(wgpu::TextureUsages::COPY_SRC) {
            return Err(EncodeError::custom("the texture can't be read back: it was created without `COPY_SRC`"));
        }
        let (width, height) = (texture.width(), texture.height());
        let row_bytes = 4 * width;
        // A row of the copy must be aligned.
        let padded_row_bytes = row_bytes.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);

        let buffer = Gpu.device().create_buffer(&wgpu::BufferDescriptor {
            label: Some("texture read back"),
            size: padded_row_bytes as u64 * height as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = Gpu.device().create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("texture read back"),
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row_bytes),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        Gpu.queue().submit(Some(encoder.finish()));

        Ok(Self { buffer, width, height, swap_red_blue })
    }

    /// The bytes of a row in the buffer: aligned.
    fn padded_row_bytes(&self) -> u32 {
        (4 * self.width).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
    }

    /// The pixels, once the buffer is mapped.
    fn finish(self) -> EncodeResult<Image> {
        let row_bytes = 4 * self.width as usize;
        let mapped = self.buffer.slice(..).get_mapped_range();
        count_download(mapped.len());
        let mut pixels = Vec::with_capacity(self.width as usize * self.height as usize);
        for row in mapped.chunks_exact(self.padded_row_bytes() as usize) {
            for p in row[..row_bytes].chunks_exact(4) {
                pixels.push(if self.swap_red_blue { RgbaU8::new(p[2], p[1], p[0], p[3]) } else { RgbaU8::new(p[0], p[1], p[2], p[3]) });
            }
        }
        drop(mapped);
        self.buffer.unmap();
        Image::try_from_vec(vec2i(self.width as int, self.height as int), pixels).map_err(|e| EncodeError::custom(e.to_string()))
    }
}

impl GpuTexture {
    /// Reads the pixels back from the gpu without waiting: `done` gets them once the gpu copied them (in a browser, during a
    /// later frame), or right away with the error when the texture can't be read back. The same conditions as
    /// [`TryFrom<&GpuTexture> for Image`], but it works in a browser.
    pub fn read_back_then(&self, done: impl FnOnce(EncodeResult<Image>) + wgpu::WasmNotSend + 'static) {
        let read_back = match ReadBack::start(self) {
            Ok(read_back) => read_back,
            Err(err) => return done(Err(err)),
        };
        let buffer = read_back.buffer.clone();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |result| {
            done(result.map_err(|e| EncodeError::custom(e.to_string())).and_then(|()| read_back.finish()));
        });
        // Out of a browser, the callbacks are only called when the device is polled.
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = Gpu.device().poll(wgpu::PollType::Poll);
        }
    }
}

/// Reads the pixels back from the gpu (blocking): the texture needs [`wgpu::TextureUsages::COPY_SRC`], and an 8 bits rgba
/// or bgra format. The pixels are the stored bytes: not converted between linear and sRGB.
///
/// Always an error in a browser: its page can't wait for the gpu (it would wait forever). See [`GpuTexture::read_back_then`].
impl TryFrom<&GpuTexture> for Image {
    type Error = EncodeError;

    fn try_from(texture: &GpuTexture) -> Result<Self, Self::Error> {
        if cfg!(target_arch = "wasm32") {
            return Err(EncodeError::custom("the pixels of a texture can't be read back in a browser: its page can't wait for the gpu"));
        }
        let read_back = ReadBack::start(texture)?;
        let (sender, receiver) = std::sync::mpsc::channel();
        read_back.buffer.slice(..).map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
        Gpu.wait();
        receiver
            .recv()
            .map_err(|e| EncodeError::custom(e.to_string()))?
            .map_err(|e| EncodeError::custom(e.to_string()))?;
        read_back.finish()
    }
}
impl TryFrom<GpuTexture> for Image {
    type Error = EncodeError;
    fn try_from(texture: GpuTexture) -> Result<Self, Self::Error> {
        Self::try_from(&texture)
    }
}

/// Serialized as its [`Image`], like the deserialization.
#[cfg(feature = "serde")]
impl Serialize for GpuTexture {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        Image::try_from(self).map_err(serde::ser::Error::custom)?.serialize(serializer)
    }
}
/// Saved as the [`Image`] read back from the gpu: it fails when the texture can't be read back (see [`Image::try_from`]).
impl Save for GpuTexture {
    fn save_custom_extensions() -> impl Iterator<Item = &'static extension> {
        Image::save_custom_extensions()
    }
    fn save_to_writer_with_custom_extension<'ext, W>(&self, writer: W, extension: Option<&'ext extension>) -> EncodeResult<hexga::encoding::DeducedExtension<'ext>>
    where
        W: std::io::Write,
    {
        Image::try_from(self)?.save_to_writer_with_custom_extension(writer, extension)
    }
}

#[cfg(all(test, feature = "gpu_backend_noop"))]
mod tests {
    use super::*;
    use crate::buffer::buffer::tests::init_gpu;

    #[test]
    fn read_back_keeps_the_size_of_a_texture_with_unaligned_rows() {
        init_gpu();
        // 3 pixels per row: 12 bytes, not a multiple of `COPY_BYTES_PER_ROW_ALIGNMENT`.
        let image = Image::from_fn(vec2i(3, 2), |_| RgbaU8::new(1, 2, 3, 4));
        let read = Image::try_from(GpuTexture::from(&image)).unwrap();
        assert_eq!(read.size(), vec2i(3, 2));
    }
    #[test]
    fn read_back_fails_without_copy_src() {
        init_gpu();
        let texture = Gpu.device().create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: 2, height: 2, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        assert!(Image::try_from(GpuTexture::from(texture)).is_err());
    }
}
