use super::*;
use core::marker::PhantomData;
use hexga::image::ImageBaseOf;
use hexga::packing::PackID;

/// The pixels around an atlased texture, copied from its border (see [`Texture`]).
const MARGIN: int = 1;

/// Where an atlased texture is in the atlas: what to give back to the [`TexturePacker`], margin included.
#[derive(Debug)]
struct Slot {
    id: PackID,
    layout: TextureLayout,
}

#[derive(Debug)]
struct Inner<C> {
    raw: GpuTexture,
    rect: Rect2i,
    /// `None` when the texture has its own gpu texture.
    slot: Option<Slot>,
    /// The id of its own gpu texture, known by the [`TexturePacker`] to see it (see [`TexturePackerExt::snapshot`]).
    own: Option<TexturePageID>,
    pixel: PhantomData<fn() -> C>,
}
impl<C> Drop for Inner<C> {
    fn drop(&mut self) {
        if let Some(slot) = &self.slot {
            let given_back = TexturePacker.dealloc_layout(slot.id, slot.layout);
            debug_assert!(given_back.is_ok(), "the texture was allocated by the packer");
        }
        // Never panic in a drop. The gpu texture is dropped outside of the lock.
        if let Some(id) = self.own
            && let Ok(mut atlas) = super::atlas::TEXTURE_PACKER.try_get_mut()
        {
            let forgotten = atlas.forget_own(id);
            drop(atlas);
            drop(forgotten);
        }
    }
}

/// A texture on the gpu, that is automatically packed with the other ones in a few big gpu textures (an atlas): drawing
/// many small textures (pixel art...) doesn't need to switch from one gpu texture to another.
///
/// The color precision is its pixel `C` (a [`GpuPixel`], [`RgbaU8`] by default): the pixels are written as the texels that the
/// gpu stores (see [`GpuPixel`]), and the [`TexturePacker`] has an atlas for each format of texel, shared by the pixels that
/// are stored the same.
///
/// The packing is invisible:
/// - A new texture is put in the free place of an existing page of the atlas, else in a new page. One bigger than
///   half a page (its margin included), on any axis, has its own gpu texture (see [`Self::is_atlased`]).
/// - Its position never moves: [`Self::raw`] and its [`GetRectangle::rect`] stay the same until it is dropped.
/// - Its pixels can be updated ([`Self::write_pixels`], [`Self::update`]), but not its size.
/// - Dropping the last clone gives its place back to the atlas.
///
/// Cheap to clone: it only holds a handle. Two are equal when they are the same place of the same gpu texture.
///
/// A position is the one of an image: y goes up, the pixel `(0, 0)` is the bottom left one. As a [`GetRectangle`], it is the
/// place of the texture in [`Self::raw`].
///
/// A texture in the atlas has a margin of one pixel around it, copied from its border (not transparent), and kept up to date
/// by the writes: a linear filter reading a bit outside of it doesn't show the neighbors. A texture that has its own gpu
/// texture has no margin.
///
/// It is drawn through [`Self::raw`] and the part of it given by [`Self::uv_rect`]: the renderer does it, and applies the
/// address of the sampler (repeat, mirror...) to the texture, not to the gpu texture that has other ones. Pass a `Texture` (or a
/// [`TextureSampled`] to choose its sampler) to what draws.
pub struct Texture<C: GpuPixel = RgbaU8> {
    inner: Arc<Inner<C>>,
}
impl<C: GpuPixel> Clone for Texture<C> {
    fn clone(&self) -> Self {
        Self { inner: Arc::clone(&self.inner) }
    }
}
impl<C: GpuPixel> CloneHandle for Texture<C> {}

impl Texture {
    /// A single opaque white pixel, in the atlas: what is drawn without a texture. Made the first time it is asked, then shared.
    pub fn white_pixel() -> Self {
        Self::shared_pixel(&WHITE_PIXEL, RgbaU8::new(255, 255, 255, 255))
    }
    /// A single transparent pixel, in the atlas: draws nothing (ex: the texture of a [`Glyph`](crate::font::Glyph) without ink).
    /// Made the first time it is asked, then shared.
    pub fn transparent_pixel() -> Self {
        Self::shared_pixel(&TRANSPARENT_PIXEL, RgbaU8::new(255, 255, 255, 0))
    }

    fn shared_pixel(cell: &'static std::thread::LocalKey<std::cell::OnceCell<Texture>>, pixel: RgbaU8) -> Self {
        cell.with(|cell| {
            cell.get_or_init(|| {
                let texture = Texture::new(Vec2i::ONE);
                texture.write_pixels(Rect2i::new(Vec2i::ZERO, Vec2i::ONE), &[pixel]);
                texture
            })
            .clone_handle()
        })
    }
}
// A texture holds a gpu texture, which isn't `Send` on every target (ex: the web): one for each thread.
thread_local! {
    static WHITE_PIXEL: std::cell::OnceCell<Texture> = const { std::cell::OnceCell::new() };
    static TRANSPARENT_PIXEL: std::cell::OnceCell<Texture> = const { std::cell::OnceCell::new() };
}

impl<C: GpuPixel> Texture<C> {
    /// The format of its gpu texture: the one of the texel of the pixel.
    pub const FORMAT: TextureFormat = <C::Texel as GpuTexel>::FORMAT;

    /// A transparent texture of `size` pixels, clamped between one and the largest size of the gpu.
    pub fn new(size: Vec2i) -> Self {
        let max = Gpu.device().limits().max_texture_dimension_2d as int;
        let size = size.max(one()).min(Vec2i::splat(max));
        Self::from_texels(size, &vec![<C::Texel as GpuTexel>::TRANSPARENT; size.area_usize()])
    }

    /// `texels`, top row first, are all the texels of the texture: `size` is not empty.
    fn from_texels(size: Vec2i, texels: &[C::Texel]) -> Self {
        debug_assert!(size.x >= 1 && size.y >= 1 && texels.len() == size.area_usize());
        let layout = TextureLayout { size: size + Vec2i::splat(2 * MARGIN), format: Self::FORMAT };
        let (raw, rect, slot, own) = match TexturePacker.alloc_layout(layout) {
            Ok(placed) => {
                let id = placed.id();
                (placed.raw, Rect2i::new(placed.packed.rect.pos + Vec2i::splat(MARGIN), size), Some(Slot { id, layout }), None)
            }
            // Too big for the atlas.
            Err(_) => {
                let raw = GpuTexture::new(size, Self::FORMAT);
                let own = super::atlas::TEXTURE_PACKER.get_mut().remember_own(&raw);
                (raw, Rect2i::new(Vec2i::ZERO, size), None, Some(own))
            }
        };
        let texture = Self { inner: Arc::new(Inner { raw, rect, slot, own, pixel: PhantomData }) };
        // A place in the atlas can have been used before: every texel is written, the margin too.
        let written = texture.inner.write(Rect2i::new(Vec2i::ZERO, size), texels);
        debug_assert!(written, "the rectangle is inside the texture");
        texture
    }

    /// The gpu texture that has the pixels: the one of the atlas page (shared with other textures) or its own.
    /// The texture is the part of it given by its [`GetRectangle::rect`].
    pub fn raw(&self) -> &GpuTexture {
        &self.inner.raw
    }

    /// The whole gpu texture `raw`, as a texture: what the draw calls joined by [`ImmediateRenderBuilder::set_page_batching`] read.
    /// Unlike `Texture::from(GpuTexture)`, the [`TexturePacker`] doesn't see it: it is already one of its pages, or the gpu texture of one
    /// of its textures.
    pub(crate) fn whole_gpu_texture(raw: &GpuTexture) -> Self {
        Self { inner: Arc::new(Inner { raw: raw.clone_handle(), rect: Rect2i::new(Vec2i::ZERO, raw.size()), slot: None, own: None, pixel: PhantomData }) }
    }

    /// The part of [`Self::raw`] that is the texture, from `0` to `1` on each axis: a [`UV`] is the one of the gpu texture, where
    /// `(0, 0)` is the top left pixel, so y goes down, unlike the one of its [`GetRectangle::rect`].
    pub fn uv_rect(&self) -> UVRect {
        let page = self.inner.raw.size();
        let rect = self.inner.rect;
        let (page_width, page_height) = (page.x as Gfloat, page.y as Gfloat);
        let top = page.y - (rect.pos.y + rect.size.y);
        UVRect::new(gvec2(rect.pos.x as Gfloat / page_width, top as Gfloat / page_height), gvec2(rect.size.x as Gfloat / page_width, rect.size.y as Gfloat / page_height))
    }

    /// The texture is in a page shared with other ones, and not alone in its gpu texture.
    pub fn is_atlased(&self) -> bool {
        self.inner.slot.is_some()
    }

    /// Overwrites the pixels of `rect`, which is in the texture (not in the page), the other ones are kept.
    /// `pixels` are the ones of the rectangle, its top row first, see [`GpuTexture::write_pixels`].
    ///
    /// Nothing is written and `false` is returned when `rect` is not inside the texture, or when `pixels` doesn't have
    /// exactly one pixel for each position of `rect`: the neighbors in the atlas are never touched.
    pub fn write_pixels(&self, rect: Rect2i, pixels: &[C]) -> bool {
        let size = self.size();
        let end = rect.pos + rect.size;
        let inside = rect.pos.x >= 0 && rect.pos.y >= 0 && rect.size.x >= 0 && rect.size.y >= 0 && end.x <= size.x && end.y <= size.y;
        inside && self.inner.write(rect, &C::to_texels(pixels))
    }

    /// Overwrites all the pixels with the ones of `image`. Nothing is written and `false` is returned when its size is not
    /// the size of the texture: a texture can't be resized.
    pub fn update<Idx: Integer>(&self, image: &ImageBaseOf<C, Idx>) -> bool {
        let size = image.size().map_into(|v| v.to_u32() as int);
        size == self.size() && self.write_pixels(Rect2i::new(Vec2i::ZERO, size), image.pixels())
    }
}
impl<C: GpuPixel> Inner<C> {
    /// Writes `texels` in `rect` (in the texture), and for an atlased texture the margin that touches it.
    fn write(&self, rect: Rect2i, texels: &[C::Texel]) -> bool {
        if self.slot.is_none() || rect.size.x <= 0 || rect.size.y <= 0 || texels.len() != rect.size.area_usize() {
            return self.raw.write_texels(Rect2i::new(rect.pos + self.rect.pos, rect.size), texels);
        }
        let (rect, texels) = with_margin(rect, self.rect.size, texels);
        self.raw.write_texels(Rect2i::new(rect.pos + self.rect.pos, rect.size), &texels)
    }
}

/// `pixels` of `rect` (top row first), inside a texture of `size`, extended by [`MARGIN`] on each side of `rect` that is on a
/// border of the texture: the new pixels are the ones of the border, repeated.
fn with_margin<C: Copy>(rect: Rect2i, size: Vec2i, pixels: &[C]) -> (Rect2i, Vec<C>) {
    let end = rect.pos + rect.size;
    let low = vec2i(if rect.pos.x == 0 { MARGIN } else { 0 }, if rect.pos.y == 0 { MARGIN } else { 0 });
    let high = vec2i(if end.x == size.x { MARGIN } else { 0 }, if end.y == size.y { MARGIN } else { 0 });
    let extended = Rect2i::new(rect.pos - low, rect.size + low + high);
    let extended_end = extended.pos + extended.size;

    let mut out = Vec::with_capacity(extended.size.area_usize());
    // The top row first.
    for y in (extended.pos.y..extended_end.y).rev() {
        let row = (end.y - 1 - Ord::clamp(y, rect.pos.y, end.y - 1)) as usize * rect.size.x as usize;
        for x in extended.pos.x..extended_end.x {
            out.push(pixels[row + (Ord::clamp(x, rect.pos.x, end.x - 1) - rect.pos.x) as usize]);
        }
    }
    (extended, out)
}

/// Where the texture is in [`Texture::raw`], in pixels.
impl<C: GpuPixel> GetPosition<int, 2> for Texture<C> {
    fn pos(&self) -> Vec2i {
        self.inner.rect.pos
    }
}
/// Size in pixels.
impl<C: GpuPixel> GetSize<int, 2> for Texture<C> {
    fn size(&self) -> Vec2i {
        self.inner.rect.size
    }
}

impl<C: GpuPixel> PartialEq for Texture<C> {
    fn eq(&self, other: &Self) -> bool {
        // The same handle: the common case when the same texture is drawn many times.
        Arc::ptr_eq(&self.inner, &other.inner) || (self.inner.raw == other.inner.raw && self.inner.rect == other.inner.rect)
    }
}
impl<C: GpuPixel> Eq for Texture<C> {}
impl<C: GpuPixel> std::hash::Hash for Texture<C> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.inner.raw.hash(state);
        self.inner.rect.hash(state);
    }
}
impl<C: GpuPixel> std::fmt::Debug for Texture<C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Texture").field("format", &Self::FORMAT).field("rect", &self.inner.rect).field("atlased", &self.is_atlased()).finish()
    }
}

/// The whole gpu texture, that is not in the atlas: what draws it needs a [`Texture`]. Its texels are the ones of the pixel `C`
/// (see [`GpuTexel`]). The pixels of the gpu texture can only be written when it has [`wgpu::TextureUsages::COPY_DST`].
impl<C: GpuPixel> From<GpuTexture> for Texture<C> {
    fn from(raw: GpuTexture) -> Self {
        let rect = Rect2i::new(Vec2i::ZERO, raw.size());
        // Seen with the pages of the atlas (see `TexturePackerExt::snapshot`).
        let own = Some(super::atlas::TEXTURE_PACKER.get_mut().remember_own(&raw));
        Self { inner: Arc::new(Inner { raw, rect, slot: None, own, pixel: PhantomData }) }
    }
}
/// What was drawn on the target, that is not in the atlas.
impl From<&RenderTarget> for Texture {
    fn from(target: &RenderTarget) -> Self {
        Self::from(target.texture().clone_handle())
    }
}
impl From<RenderTarget> for Texture {
    fn from(target: RenderTarget) -> Self {
        Self::from(&target)
    }
}

impl<C: GpuPixel, Idx: Integer> From<&ImageBaseOf<C, Idx>> for Texture<C> {
    /// An empty image gives a transparent texture of one pixel: a texture can't be empty.
    fn from(image: &ImageBaseOf<C, Idx>) -> Self {
        let size = image.size().map_into(|v| v.to_u32() as int);
        if size.x < 1 || size.y < 1 {
            return Self::new(Vec2i::ONE);
        }
        Self::from_texels(size, &C::to_texels(image.pixels()))
    }
}
impl<D, Idx> From<ImageBaseOf<D, Idx>> for Texture<RgbaU8>
where
    D: IColor<ToRgba<u8> = RgbaU8>,
    Idx: Integer,
    u8: CastRangeFrom<D::Component>,
{
    fn from(image: ImageBaseOf<D, Idx>) -> Self {
        Self::from(&image.to_rgba_u8())
    }
}

/// Reads the pixels back from the gpu (blocking), see [`Image::try_from`] for a [`GpuTexture`].
impl TryFrom<&Texture> for Image {
    type Error = EncodeError;

    fn try_from(texture: &Texture) -> Result<Self, Self::Error> {
        let page = Image::try_from(texture.raw())?;
        let origin = texture.pos();
        Ok(Image::from_fn(texture.size(), |p| page[p + origin]))
    }
}
impl TryFrom<Texture> for Image {
    type Error = EncodeError;
    fn try_from(texture: Texture) -> Result<Self, Self::Error> {
        Self::try_from(&texture)
    }
}

impl Load for Texture {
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
        Ok(Self::from(Image::load_from_reader_with_custom_extension(reader, extension)?))
    }
}
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Texture {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Ok(Image::deserialize(deserializer)?.into())
    }
}
/// Serialized as its [`Image`], like the deserialization.
#[cfg(feature = "serde")]
impl Serialize for Texture {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        Image::try_from(self).map_err(serde::ser::Error::custom)?.serialize(serializer)
    }
}
impl Save for Texture {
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

#[cfg(test)]
mod margin_tests {
    use super::*;

    fn px(v: u8) -> RgbaU8 {
        RgbaU8::new(v, 0, 0, 255)
    }

    #[test]
    fn a_whole_texture_gets_a_margin_all_around() {
        // 2x2, top row first: 1 2 / 3 4
        let (rect, pixels) = with_margin(Rect2i::new(Vec2i::ZERO, vec2i(2, 2)), vec2i(2, 2), &[px(1), px(2), px(3), px(4)]);
        assert_eq!(rect, Rect2i::new(vec2i(-1, -1), vec2i(4, 4)));
        let v: Vec<u8> = pixels.iter().map(|p| p.r).collect();
        assert_eq!(v, [1, 1, 2, 2, 1, 1, 2, 2, 3, 3, 4, 4, 3, 3, 4, 4]);
    }

    #[test]
    fn only_the_borders_of_the_texture_get_a_margin() {
        // The right column of a 3x2 texture: x = 2, both rows.
        let (rect, pixels) = with_margin(Rect2i::new(vec2i(2, 0), vec2i(1, 2)), vec2i(3, 2), &[px(1), px(2)]);
        assert_eq!(rect, Rect2i::new(vec2i(2, -1), vec2i(2, 4)));
        let v: Vec<u8> = pixels.iter().map(|p| p.r).collect();
        assert_eq!(v, [1, 1, 1, 1, 2, 2, 2, 2]);

        // Inside: nothing is added.
        let (rect, pixels) = with_margin(Rect2i::new(vec2i(1, 1), Vec2i::ONE), vec2i(3, 3), &[px(7)]);
        assert_eq!((rect, pixels.len()), (Rect2i::new(vec2i(1, 1), Vec2i::ONE), 1));
    }
}

#[cfg(all(test, feature = "gpu_backend_noop"))]
mod tests {
    use super::atlas::{TEXTURE_PACKER, TextureAtlas};
    use super::*;
    use hexga::image::ImageOf;
    use hexga::packing::PackError;
    use hexga_wgpu::experimental::init_noop_gpu as init_gpu;

    fn overlap(a: Rect2i, b: Rect2i) -> bool {
        a.pos.x < b.pos.x + b.size.x && b.pos.x < a.pos.x + a.size.x && a.pos.y < b.pos.y + b.size.y && b.pos.y < a.pos.y + a.size.y
    }

    #[test]
    fn small_textures_share_a_page_without_overlapping() {
        init_gpu();
        let textures: Vec<_> = (1..8).map(|i| Texture::<RgbaU8>::new(vec2i(i * 3, i * 2))).collect();
        for (i, a) in textures.iter().enumerate() {
            assert!(a.is_atlased());
            assert_eq!(a.size(), vec2i((i as int + 1) * 3, (i as int + 1) * 2));
            for b in &textures[i + 1..] {
                if a.raw() == b.raw() {
                    assert!(!overlap(a.rect(), b.rect()));
                }
            }
        }
        // Not all in a page of their own.
        assert!(textures.windows(2).any(|w| w[0].raw() == w[1].raw()));
    }

    #[test]
    fn the_position_never_moves() {
        init_gpu();
        let first = Texture::<RgbaU8>::new(vec2i(5, 5));
        let (raw, rect) = (first.raw().clone_handle(), first.rect());
        let _others: Vec<_> = (0..20).map(|_| Texture::<RgbaU8>::new(vec2i(7, 3))).collect();
        assert_eq!((first.raw(), first.rect()), (&raw, rect));
        let clone = first.clone_handle();
        drop(first);
        assert_eq!((clone.raw(), clone.rect()), (&raw, rect));
    }

    #[test]
    fn each_color_precision_has_its_own_atlas() {
        init_gpu();
        let bytes = Texture::<RgbaU8>::new(vec2i(4, 4));
        let floats = Texture::<RgbaF32>::new(vec2i(4, 4));
        assert!(bytes.is_atlased() && floats.is_atlased());
        assert_ne!(bytes.raw(), floats.raw());
        assert_eq!(TextureFormat::try_from(bytes.raw().lib_wgpu.format()), Ok(Texture::<RgbaU8>::FORMAT));
        assert_eq!(TextureFormat::try_from(floats.raw().lib_wgpu.format()), Ok(Texture::<RgbaF32>::FORMAT));
        // Each format has its pages in the atlas.
        let atlas = TEXTURE_PACKER.get_mut();
        assert!(atlas.get(TextureFormat::RgbaF32).is_some_and(|floats| floats.page_len() >= 1));
        assert!(atlas.get(TextureFormat::RgbaU8Srgb).is_some_and(|bytes| bytes.page_len() >= 1));
        assert!(atlas.page_len() >= 2);
    }

    #[test]
    fn what_is_stored_the_same_shares_the_atlas() {
        init_gpu();
        let floats = Texture::<RgbaF32>::new(vec2i(3, 2));
        let wide = Texture::<RgbaF64>::new(vec2i(3, 2));
        let hue = Texture::<HslaF32>::new(vec2i(3, 2));
        let hue_wide = Texture::<HslaF64>::new(vec2i(3, 2));
        for texture in [&wide.raw(), &hue.raw(), &hue_wide.raw()] {
            assert_eq!(*texture, floats.raw());
        }
        assert!(wide.is_atlased() && hue.is_atlased() && hue_wide.is_atlased());
        assert_eq!(Texture::<RgbaF64>::FORMAT, TextureFormat::RgbaF32);
        assert_eq!(Texture::<HslaF32>::FORMAT, TextureFormat::RgbaF32);
        assert_eq!(Texture::<HslaF64>::FORMAT, TextureFormat::RgbaF32);
        // Not the atlas of the bytes.
        assert_ne!(Texture::<RgbaU8>::new(vec2i(3, 2)).raw(), floats.raw());
    }

    #[test]
    fn a_pixel_is_converted_when_it_is_written() {
        init_gpu();
        // A texel of the gpu is 16 bytes (4 floats of 32 bits): the pixels of 32 bytes are rounded first.
        let wide = Texture::<RgbaF64>::new(vec2i(2, 2));
        assert!(wide.write_pixels(Rect2i::new(Vec2i::ZERO, vec2i(2, 1)), &[RgbaF64::new(1., 0.5, 0.25, 1.); 2]));
        assert!(wide.update(&ImageOf::from_fn(vec2i(2, 2), |p| RgbaF64::new(p.x as f64, p.y as f64, 0., 1.))));

        let hue = Texture::<HslaF32>::new(vec2i(2, 2));
        assert!(hue.write_pixels(Rect2i::new(Vec2i::ZERO, vec2i(2, 1)), &[HslaF32::ROSE; 2]));
        assert!(hue.update(&ImageOf::from_fn(vec2i(2, 2), |p| HslaF32::new(p.x as f32 / 2., 1., 0.5, 1.))));
        assert!(!hue.write_pixels(Rect2i::new(vec2i(2, 0), Vec2i::ONE), &[HslaF32::ROSE]), "it stays in the texture");

        let from_image = Texture::from(&ImageOf::<HslaF64>::from_fn(vec2i(3, 1), |p| HslaF64::new(p.x as f64 / 3., 1., 0.5, 1.)));
        assert_eq!(from_image.size(), vec2i(3, 1));
    }

    #[test]
    fn a_texture_of_16_bits_has_its_own_atlas() {
        init_gpu();
        // The noop gpu has every feature, and the device asked for the ones of the formats.
        assert!(TextureFormat::RgbaU16.is_supported());
        let wide = Texture::<RgbaU16>::new(vec2i(4, 4));
        assert!(wide.is_atlased());
        assert_eq!(Texture::<RgbaU16>::FORMAT, TextureFormat::RgbaU16);
        assert_eq!(wide.raw().lib_wgpu.format(), wgpu::TextureFormat::Rgba16Unorm);
        assert_ne!(wide.raw(), Texture::<RgbaU8>::new(vec2i(4, 4)).raw());
        assert_ne!(wide.raw(), Texture::<RgbaF32>::new(vec2i(4, 4)).raw());

        assert!(wide.write_pixels(Rect2i::new(vec2i(1, 1), vec2i(2, 2)), &[RgbaU16::new(0, 1000, 65535, 65535); 4]));
        assert!(!wide.write_pixels(Rect2i::new(vec2i(1, 1), vec2i(2, 2)), &[RgbaU16::new(0, 0, 0, 0); 3]));
        assert!(wide.update(&ImageOf::from_fn(vec2i(4, 4), |p| RgbaU16::new(p.x as u16, p.y as u16, 0, 65535))));
    }

    #[test]
    fn the_atlas_gives_the_pages_of_each_format() {
        init_gpu();
        let mut atlas = TextureAtlas::new();
        assert_eq!(atlas.page_len(), 0);
        assert!(atlas.get(TextureFormat::RgbaF32).is_none());

        let floats = TextureLayout { size: vec2i(4, 4), format: TextureFormat::RgbaF32 };
        let bytes = TextureLayout { size: vec2i(4, 4), format: TextureFormat::RgbaU8Srgb };
        let (a, b) = (atlas.alloc(floats).unwrap(), atlas.alloc(bytes).unwrap());
        assert_ne!(a.raw, b.raw);
        assert_eq!(atlas.page_len(), 2);
        for format in [TextureFormat::RgbaF32, TextureFormat::RgbaU8Srgb] {
            let pages = atlas.get(format).unwrap();
            assert_eq!((pages.page_len(), pages.page_size()), (1, atlas.page_size()));
        }
        assert!(atlas.get(TextureFormat::RgbaU16).is_none());

        // The page of the last texture is given back to be dropped, unless it is the last one of its atlas.
        assert!(atlas.dealloc(a.id(), floats).unwrap().is_none());
        assert_eq!(atlas.dealloc(a.id(), floats), Err(PackError::NotAllocated));
        assert!(atlas.dealloc(b.id(), TextureLayout { size: vec2i(5, 4), ..bytes }).is_err(), "not the size it was allocated with");
    }

    #[test]
    fn the_page_size_can_change_until_a_texture_is_in_a_page() {
        init_gpu();
        let max = Gpu.device().limits().max_texture_dimension_2d as int;
        let mut atlas = TextureAtlas::new();
        assert_eq!(atlas.page_size(), Vec2i::splat(std::cmp::min(TexturePacker::DEFAULT_TEXTURE_PAGE_SIZE, max)));

        // Another size, kept between one and the largest side the gpu can make.
        assert_eq!(atlas.set_page_size(|_| 64), Ok(()));
        assert_eq!(atlas.page_size(), Vec2i::splat(64));
        atlas.set_page_size(|_| 0).unwrap();
        assert_eq!(atlas.page_size(), Vec2i::ONE);
        atlas.set_page_size(|max| max * 2).unwrap();
        assert_eq!(atlas.page_size(), Vec2i::splat(max));
        atlas.set_page_size(|max| max / 4).unwrap();
        assert_eq!(atlas.page_size(), Vec2i::splat(max / 4));

        // A texture in a page: they have the size, it stays.
        let layout = TextureLayout { size: vec2i(4, 4), format: TextureFormat::RgbaU8Srgb };
        let packed = atlas.alloc(layout).unwrap();
        assert_eq!(packed.raw.size(), Vec2i::splat(max / 4));
        assert_eq!(atlas.set_page_size(|_| 32), Err(AtlasInUse));
        assert_eq!(atlas.page_size(), Vec2i::splat(max / 4));

        // Given back, the page that is kept is dropped with the old size.
        assert!(atlas.dealloc(packed.id(), layout).unwrap().is_none(), "the last page is kept");
        assert_eq!(atlas.page_len(), 1);
        assert_eq!(atlas.set_page_size(|_| 32), Ok(()));
        assert_eq!(atlas.page_len(), 0);
        assert_eq!(atlas.alloc(layout).unwrap().raw.size(), Vec2i::splat(32));
    }

    #[test]
    fn textures_are_packed_from_the_top_left_like_text() {
        init_gpu();
        let mut atlas = TextureAtlas::new();
        atlas.set_page_size(|_| 32).unwrap();
        let layout = TextureLayout { size: vec2i(8, 8), format: TextureFormat::RgbaU8Srgb };
        let packed: Vec<_> = (0..6).map(|_| atlas.alloc(layout).unwrap()).collect();
        let positions: Vec<_> = packed.iter().map(|packed| packed.packed.rect.pos).collect();
        // Left to right on the top row (y goes up: its bottom is at 32 - 8), then the row below.
        assert_eq!(positions, [vec2i(0, 24), vec2i(8, 24), vec2i(16, 24), vec2i(24, 24), vec2i(0, 16), vec2i(8, 16)]);
        // Given back with the same positions.
        for packed in packed.iter().rev() {
            assert!(atlas.dealloc(packed.id(), layout).is_ok());
        }
    }

    #[test]
    fn a_new_page_size_is_only_for_the_pages_made_after() {
        use std::sync::{Arc, atomic::{AtomicI64, Ordering}};
        init_gpu();
        // Like `TexturePacker::set_texture_page_size`, without changing it for the other tests.
        let side = Arc::new(AtomicI64::new(32));
        let mut atlas = TextureAtlas::new();
        let read = side.clone();
        atlas.set_page_size(move |_| read.load(Ordering::Relaxed) as int).unwrap();
        let small = TextureLayout { size: vec2i(8, 8), format: TextureFormat::RgbaU8Srgb };
        let a = atlas.alloc(small).unwrap();
        assert_eq!(a.raw.size(), Vec2i::splat(32));

        side.store(64, Ordering::Relaxed);
        assert_eq!(atlas.page_size(), Vec2i::splat(64));
        // Still room in the old page: it keeps its size.
        let b = atlas.alloc(small).unwrap();
        assert_eq!((b.raw.size(), b.packed.rect.pos), (Vec2i::splat(32), vec2i(8, 24)));
        // Too big for what is left of it: a new page, of the new size, packed from its own top left.
        let big = TextureLayout { size: vec2i(32, 32), format: TextureFormat::RgbaU8Srgb };
        let c = atlas.alloc(big).unwrap();
        assert_eq!((c.raw.size(), c.packed.rect.pos), (Vec2i::splat(64), vec2i(0, 32)));
        assert_eq!(atlas.page_len(), 2);

        // Each is given back with the size of its own page.
        for (packed, layout) in [(&a, small), (&b, small), (&c, big)] {
            assert!(atlas.dealloc(packed.id(), layout).is_ok());
        }
    }

    #[test]
    fn the_page_size_is_asked_only_when_needed() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        init_gpu();
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&calls);
        let mut atlas = TextureAtlas::new();
        atlas
            .set_page_size(move |max| {
                counter.fetch_add(1, Ordering::SeqCst);
                std::cmp::min(max, 128)
            })
            .unwrap();
        // Not before the gpu is needed.
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert_eq!(atlas.page_size(), Vec2i::splat(128));
        assert_eq!(atlas.alloc(TextureLayout { size: Vec2i::ONE, format: TextureFormat::RgbaU8Srgb }).unwrap().raw.size(), Vec2i::splat(128));
        // Asked again each time: the pages made from now on follow it (see `TexturePacker::set_texture_page_size`).
        assert!(calls.load(Ordering::SeqCst) >= 1);
    }

    #[test]
    fn the_texture_packer_gives_the_pages_of_the_atlas() {
        init_gpu();
        let max = Gpu.device().limits().max_texture_dimension_2d as int;
        // The size of the pages is only set to something else before the first texture: not by the tests.
        assert_eq!(TexturePacker.page_size(), Vec2i::splat(std::cmp::min(TexturePacker::DEFAULT_TEXTURE_PAGE_SIZE, max)));
        let texture = Texture::<RgbaU8>::new(vec2i(2, 2));
        assert!(TexturePacker.page_len() >= 1);
        assert_eq!(texture.raw().size(), TexturePacker.page_size());
        // A texture is in the atlas: the size of the pages can't change any more.
        assert_eq!(TexturePacker.set_page_size(|_| 16), Err(AtlasInUse));
    }

    #[test]
    fn a_big_texture_has_its_own_gpu_texture() {
        init_gpu();
        let page = TexturePacker.page_size();
        let big = Texture::<RgbaU8>::new(vec2i(page.x / 2 + 1, 4));
        assert!(!big.is_atlased());
        assert_eq!(big.raw().size(), big.size());
        assert_eq!(big.rect(), Rect2i::new(Vec2i::ZERO, big.size()));
    }

    /// The page of `texture` in a snapshot, and the place of the texture in it: other tests make textures at the same time.
    fn page_of(snapshot: &TexturePackerSnapshot, texture: &Texture<RgbaU8>) -> Option<(TexturePage, Rect2i)> {
        let page = snapshot.pages.iter().find(|page| page.raw == *texture.raw())?;
        let place = page.textures.iter().copied().find(|place| place.pos + Vec2i::splat(MARGIN) == texture.rect().pos || place.pos == texture.rect().pos)?;
        Some((page.clone(), place))
    }

    #[test]
    fn the_snapshot_shows_where_the_textures_are() {
        init_gpu();
        let texture = Texture::<RgbaU8>::new(vec2i(5, 3));
        let (page, place) = page_of(&TexturePacker.snapshot(), &texture).expect("the texture is in a page");
        assert!(page.atlased);
        assert_eq!(page.format, Texture::<RgbaU8>::FORMAT);
        // With its margin.
        assert_eq!(place, Rect2i::new(texture.rect().pos - Vec2i::splat(MARGIN), vec2i(7, 5)));
        assert!(page.used_coef() > 0.0 && page.used_coef() <= 1.0);
        assert_eq!(page.gpu_bytes(), page.size().area() as u64 * 4);
        // The ids are the valid ones.
        assert!(TexturePacker.page_ids().iter().any(|&id| id == page.id));
        assert_eq!(TexturePacker.page(page.id).map(|found| found.raw), Some(page.raw.clone_handle()));
        assert_eq!(TexturePacker.snapshot().only(page.id).pages.len(), 1);

        // Given back: not in the page any more.
        let raw = texture.raw().clone_handle();
        let pos = place.pos;
        drop(texture);
        let snapshot = TexturePacker.snapshot();
        assert!(snapshot.pages.iter().filter(|page| page.raw == raw).all(|page| !page.textures.iter().any(|place| place.pos == pos)));
    }

    #[test]
    fn the_snapshot_has_the_textures_not_in_an_atlas() {
        init_gpu();
        let page_size = TexturePacker.page_size();
        let big = Texture::<RgbaU8>::new(vec2i(page_size.x / 2 + 1, 4));
        let snapshot = TexturePacker.snapshot();
        let page = snapshot.pages.iter().find(|page| page.raw == *big.raw()).expect("the own gpu texture is known");
        assert!(!page.atlased);
        assert_eq!(page.textures, [Rect2i::new(Vec2i::ZERO, big.size())]);
        let id = page.id;
        // Made from a gpu texture: known too.
        let wrapped = Texture::<RgbaU8>::from(GpuTexture::new(vec2i(3, 3), TextureFormat::RgbaU8));
        assert!(TexturePacker.snapshot().pages.iter().any(|page| page.raw == *wrapped.raw() && !page.atlased));

        drop(big);
        assert!(TexturePacker.page(id).is_none());
        assert!(TexturePacker.page_ids().iter().all(|&other| other != id));
    }

    #[test]
    fn the_snapshot_is_exported_as_a_page() {
        init_gpu();
        let texture = Texture::<RgbaU8>::new(vec2i(2, 2));
        let snapshot = TexturePacker.snapshot();
        let (page, place) = page_of(&snapshot, &texture).unwrap();
        let only = snapshot.clone().only(page.id);
        let json = only.to_json(|page| Some(format!("page_{}.png", page.id)));
        assert!(str::starts_with(&json, &format!("{{\"pages\":[{{\"id\":{},\"format\":\"rgba_u8_srgb\",\"size\":[", page.id)));
        assert!(str::contains(&json, &format!("[{},{},4,4]", place.pos.x, place.pos.y)));
        assert!(str::contains(&json, &format!("\"image\":\"page_{}.png\"", page.id)));
        let html = only.to_html(|_| None);
        assert!(!str::contains(&html, "/*TEXTURE_PACKER_DATA*/") && str::contains(&html, "\"image\":null"));
        // Its pixels can be read back.
        assert_eq!(page.to_image().map(|image| image.size()).ok(), Some(page.size()));
    }

    #[test]
    fn uv_rect_is_the_rect_over_the_page() {
        init_gpu();
        let texture = Texture::<RgbaU8>::new(vec2i(4, 2));
        let page = texture.raw().size();
        let (pos, size) = (texture.rect().pos, texture.size());
        let uv = texture.uv_rect();
        assert_eq!(uv.size, gvec2(4. / page.x as Gfloat, 2. / page.y as Gfloat));
        // From the top left of the page, when the position is from its bottom left.
        assert_eq!(uv.pos, gvec2(pos.x as Gfloat / page.x as Gfloat, (page.y - pos.y - size.y) as Gfloat / page.y as Gfloat));
    }

    #[test]
    fn writing_stays_in_the_texture() {
        init_gpu();
        let texture = Texture::<RgbaU8>::new(vec2i(2, 2));
        let pixel = [RgbaU8::new(1, 2, 3, 4)];
        assert!(texture.write_pixels(Rect2i::new(vec2i(1, 1), Vec2i::ONE), &pixel));
        assert!(!texture.write_pixels(Rect2i::new(vec2i(2, 0), Vec2i::ONE), &pixel));
        assert!(!texture.write_pixels(Rect2i::new(vec2i(-1, 0), Vec2i::ONE), &pixel));
        assert!(!texture.write_pixels(Rect2i::new(Vec2i::ZERO, Vec2i::ONE), &[]));
    }

    #[test]
    fn update_keeps_the_size() {
        init_gpu();
        let texture = Texture::from(&Image::from_fn(vec2i(3, 2), |_| RgbaU8::new(1, 1, 1, 1)));
        let rect = texture.rect();
        assert!(texture.update(&Image::from_fn(vec2i(3, 2), |_| RgbaU8::new(9, 9, 9, 9))));
        assert!(!texture.update(&Image::from_fn(vec2i(2, 2), |_| RgbaU8::new(9, 9, 9, 9))));
        assert_eq!(texture.rect(), rect);
        assert_eq!(texture.size(), vec2i(3, 2));
    }

    #[test]
    fn an_empty_image_gives_one_pixel() {
        init_gpu();
        let texture = Texture::from(&Image::default());
        assert_eq!(texture.size(), Vec2i::ONE);
    }
}
