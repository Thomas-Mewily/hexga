use ::image::{
    ColorType, DynamicImage, GenericImageView, ImageEncoder, ImageFormat,
    codecs::{bmp::BmpEncoder, gif::GifEncoder, ico::IcoEncoder, jpeg::JpegEncoder, png::PngEncoder, webp::WebPEncoder},
};
use hexga_encoding::{DeducedExtension, MediaType};
use hexga_math::NumberType;

use super::*;

pub(crate) mod prelude {
    pub use super::{Image, ImageOf};
}

pub type Image = ImageOf;
pub type ImageOf<C = ColorU8, E = ()> = ImageBaseOf<C, int, AllocGlobal, E>;

/// An image: a 2D grid with the memory layout, the formatting and the encoding of an image.
///
/// It has a different layout, formatting and encoding than a plain [`GridOf`] because:
///
/// - The pixels are stored from the top row to the bottom one ([`RowMajorYDown`]), like most image formats:
///   saving an image doesn't reorder its pixels.
/// - It can be saved with more extensions than a grid (png, gif...).
pub type ImageBaseOf<C = ColorU8, Idx = int, A = AllocGlobal, E = ()> = GridOf<C, Idx, 2, RowMajorYDown, E, FmtImage, SerdeImage, A>;

pub type ImageError<Idx> = GridErrorOf<Idx, 2>;

/// The formatting of an image: only [`Debug`], as `Image(type, WxH)` followed by the pixels when the image is small.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[doc(hidden)]
pub struct FmtImage;

/// The encoding of an image: saved and loaded as an image file (png, jpg...), serialized as a data URL.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[doc(hidden)]
pub struct SerdeImage;

/// The view formatted by `FmtImage`.
#[doc(hidden)]
pub struct ImageFmtView<'a, G>(pub &'a G);

impl<'a, C, Idx, B, S, A: Allocator, E> FmtPolicy<&'a GridOf<C, Idx, 2, B, E, FmtImage, S, A>> for FmtImage
where
    E: EditPolicy<Vector<Idx, 2>, RectOf<Idx, 2>> + Default,
    Idx: Integer,
{
    type View = ImageFmtView<'a, GridOf<C, Idx, 2, B, E, FmtImage, S, A>>;
    fn view(image: &'a GridOf<C, Idx, 2, B, E, FmtImage, S, A>) -> Self::View {
        ImageFmtView(image)
    }
}

impl<'a, C, Idx, B, S, A: Allocator + Clone, E> Debug for ImageFmtView<'a, GridOf<C, Idx, 2, B, E, FmtImage, S, A>>
where
    E: EditPolicy<Vector<Idx, 2>, RectOf<Idx, 2>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, 2>,
    C: Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let image = self.0;
        write!(f, "Image({}, {:?}x{:?})", std::any::type_name::<C>(), image.size().x, image.size().y)?;
        if image.size().area_usize() <= 16 * 16 {
            // Same layout as a grid: the top row first.
            Debug::fmt(&image.view(), f)?;
        }
        Ok(())
    }
}

/// Methods specific to images.
pub trait ImageExt<C, Idx>: Sized
where
    Idx: Integer,
{
    /// The pixels, from the top row to the bottom one.
    fn pixels(&self) -> &[C];
    /// The pixels, from the top row to the bottom one.
    fn pixels_mut(&mut self) -> &mut [C];
    /// `self.view().subview_intersect(rect).to_image()`
    fn subimage(&self, rect: Rectangle2<Idx>) -> Self
    where
        C: Clone;
}

impl<C, Idx, A: Allocator + Clone> ImageExt<C, Idx> for ImageBaseOf<C, Idx, A>
where
    Idx: Integer,
{
    fn pixels(&self) -> &[C] {
        self.values()
    }
    fn pixels_mut(&mut self) -> &mut [C] {
        self.values_mut()
    }
    fn subimage(&self, rect: Rectangle2<Idx>) -> Self
    where
        C: Clone,
    {
        GridView::new(self).subview_intersect(rect).to_image()
    }
}

pub trait ToImage {
    type Output;
    fn to_image(self) -> Self::Output;
}

/// Into an image. Reuses the storage: from a plain grid, the rows are reversed in place.
impl<C, Idx, B, F, S, A: Allocator + Clone, E> ToImage for GridOf<C, Idx, 2, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, 2>, RectOf<Idx, 2>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, 2> + 'static,
{
    type Output = ImageBaseOf<C, Idx, A, E>;
    fn to_image(self) -> Self::Output {
        self.with_bijection::<RowMajorYDown>().with_fmt::<FmtImage>().with_serde::<SerdeImage>()
    }
}

impl<'a, C, Idx, B, F, S, A: Allocator + Clone, E> ToImage for GridView<'a, GridOf<C, Idx, 2, B, E, F, S, A>, C, Idx, 2>
where
    E: EditPolicy<Vector<Idx, 2>, RectOf<Idx, 2>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, 2> + 'static,
    C: Clone,
{
    type Output = ImageBaseOf<C, Idx, A, E>;
    fn to_image(self) -> Self::Output {
        self.map_into(C::clone).to_image()
    }
}
impl<'a, C, Idx, B, F, S, A: Allocator + Clone, E> ToImage for GridViewMut<'a, GridOf<C, Idx, 2, B, E, F, S, A>, C, Idx, 2>
where
    E: EditPolicy<Vector<Idx, 2>, RectOf<Idx, 2>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, 2> + 'static,
    C: Clone,
{
    type Output = ImageBaseOf<C, Idx, A, E>;
    fn to_image(self) -> Self::Output {
        self.view().to_image()
    }
}

/*
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash, Default)]
pub struct GraphicsParam
{
    aa: AntiAliasing,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum AntiAliasing
{
    #[default]
    /// Use the same anti-aliasing as the previous rendering pass
    Same,

    Linear,
    /// Ideal for Pixel Art
    Nearest,
}

impl AntiAliasing
{
    pub const fn is_same(self) -> bool { matches!(self, AntiAliasing::Same) }
    pub const fn is_linear(self) -> bool { matches!(self, AntiAliasing::Linear) }
    pub const fn is_nearest(self) -> bool { matches!(self, AntiAliasing::Nearest) }

    pub fn is_same_as(self, other: Self) -> bool { (self.is_same() || other.is_same()) || (self == other) }
}
*/

//fn save_custom_extensions() -> impl Iterator<Item = &'static extension> { ["png"].into_iter() }
fn save_extensions() -> impl Iterator<Item = &'static extension> {
    ["png", "jpg", "jpeg", "gif", "ico", "webp", "bmp"].into_iter()
}
fn load_extensions() -> impl Iterator<Item = &'static extension> {
    save_extensions()
}

fn extension_2_image_enum(extension: &str) -> Option<ImageFormat> {
    //ImageFormat::from_extension(ext) // for full support
    Some(match extension {
        "png" => ImageFormat::Png,
        "jpg" | "jpeg" => ImageFormat::Jpeg,
        //"gif" => ImageFormat::Gif,
        "ico" => ImageFormat::Ico,
        "webp" => ImageFormat::WebP,
        "bmp" => ImageFormat::Bmp,
        "gif" => ImageFormat::Gif,
        other => return None,
    })
}

fn save_to_writer<'ext, C, Idx, A, E, W>(image: &ImageBaseOf<C, Idx, A, E>, mut writer: W, extension: Option<&'ext extension>, color: ColorType) -> EncodeResult<DeducedExtension<'ext>>
where
    W: Write,
    Idx: Integer,
    A: Allocator + Clone,
    E: EditPolicy<Vector<Idx, 2>, RectOf<Idx, 2>> + Default,
    C: BitAllUsed + IColor<ToRgba<u8> = Rgba<u8>>,
    u8: CastRangeFrom<C::Component>,
{
    let unknow_extension = || EncodeError::save_unsupported_extension::<Image>(extension.map(|e| e.to_owned().into()));
    let deduced_extension = extension.unwrap_or(&"png");
    let image_format = extension_2_image_enum(deduced_extension).ok_or_else(unknow_extension)?;

    let w = image.width().to_usize() as _;
    let h = image.height().to_usize() as _;

    let data: &[u8] = hexga_core::bit::transmute_slice(image.values());

    let r = match image_format {
        ImageFormat::Png => PngEncoder::new(&mut writer).write_image(data, w, h, color.into()),
        ImageFormat::Jpeg => JpegEncoder::new_with_quality(&mut writer, 95).write_image(data, w, h, color.into()),
        ImageFormat::Bmp => BmpEncoder::new(&mut writer).write_image(data, w, h, color.into()),
        ImageFormat::Ico => IcoEncoder::new(&mut writer).write_image(data, w, h, color.into()),
        ImageFormat::WebP => WebPEncoder::new_lossless(&mut writer).write_image(data, w, h, color.into()),
        ImageFormat::Gif => {
            if color != ColorType::Rgba8 {
                // Gif only support RgbaU8, so cast range other color.
                let rgba: ImageBaseOf<ColorU8, Idx, A, E> = image.to_rgba_u8();
                return save_to_writer::<ColorU8, Idx, A, E, W>(&rgba, writer, extension, ColorType::Rgba8);
            }
            GifEncoder::new(&mut writer).write_image(data, w, h, color.into())
        }
        _ => return Err(unknow_extension()),
    };

    match r {
        Ok(_) => Ok(deduced_extension.into()),
        Err(e) => Err(EncodeError::custom(format!(
            "Failed to encode .{deduced_extension} {image_format:?} image : {}",
            e
        ))),
    }
}

/// The decoded images have 4 channels per pixel: red, green, blue and alpha.
const RGBA_CHANNELS: usize = 4;

fn load_from_reader<C, Idx, A, R>(
    mut reader: R, extension: Option<&extension>, f: impl FnOnce(DynamicImage, Vector2<Idx>) -> EncodeResult<ImageBaseOf<C, Idx, A>>,
) -> EncodeResult<ImageBaseOf<C, Idx, A>>
where
    Idx: Integer,
    A: Allocator,
    R: std::io::Read,
{
    // Todo can check image extension (orhterwise more extension are supported than the one declared)

    // let format = match extension
    // {
    //     "png" => ImageFormat::Png,
    //     "jpg" | "jpeg" => ImageFormat::Jpeg,
    //     "bmp" => ImageFormat::Bmp,
    //     "gif" => ImageFormat::Gif,
    //     "webp" => ImageFormat::WebP,
    //     "ico" => ImageFormat::Ico,
    //     "tiff" => ImageFormat::Tiff,
    //     other =>  Err(EncodeError::decode_unsupported_extension_with_name::<Self>(extension, "Image"))?,
    // };

    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes)?;

    let img = ::image::load_from_memory(&bytes).map_err(|e| EncodeError::load_unsupported_extension::<Image>(extension.map(|e| e.to_owned().into())))?;

    let (width, height): (u32, u32) = img.dimensions();
    let w = Idx::cast_from(width);
    let h = Idx::cast_from(height);
    let casted_width = w.to_u32();
    let casted_height = h.to_u32();
    if casted_width != width || height != casted_height {
        return Err(EncodeError::custom(format!("Image is too big: {}", vector2(width, height))));
    }

    f(img, vector2(w, h))
}

/// Saves an image of `$color`, with `$save: fn(&ImageBaseOf<$color>, writer, extension) -> EncodeResult<DeducedExtension>`.
macro_rules! impl_save_policy {
    ($color:ty, |$image:ident, $writer:ident, $extension:ident| $save:expr) => {
        impl<Idx, A: Allocator + Clone, E> hexga_encoding::SaveAs<ImageBaseOf<$color, Idx, A, E>> for SerdeImage
        where
            E: EditPolicy<Vector<Idx, 2>, RectOf<Idx, 2>> + Default,
            Idx: Integer + CfgSerialize,
        {
            fn media_type() -> &'static str {
                "image"
            }
            fn save_custom_extensions() -> impl Iterator<Item = &'static extension> {
                save_extensions()
            }
            fn save_to_writer_with_custom_extension<'ext, W>($image: &ImageBaseOf<$color, Idx, A, E>, $writer: W, $extension: Option<&'ext extension>) -> EncodeResult<DeducedExtension<'ext>>
            where
                W: Write,
            {
                $save
            }
        }
    };
}

impl_save_policy!(ColorU8, |image, writer, extension| save_to_writer(image, writer, extension, ColorType::Rgba8));
impl_save_policy!(ColorU16, |image, writer, extension| save_to_writer(image, writer, extension, ColorType::Rgba16));
impl_save_policy!(ColorF32, |image, writer, extension| save_to_writer(image, writer, extension, ColorType::Rgba32F));
impl_save_policy!(ColorF64, |image, writer, extension| save_to_writer(&image.to_rgba_f32(), writer, extension, ColorType::Rgba32F));
impl_save_policy!(HslaF32, |image, writer, extension| save_to_writer(&image.to_rgba_f32(), writer, extension, ColorType::Rgba32F));
impl_save_policy!(HslaF64, |image, writer, extension| save_to_writer(&image.to_rgba_f32(), writer, extension, ColorType::Rgba32F));
impl_save_policy!(Rgba<bool>, |image, writer, extension| {
    let image: ImageBaseOf<ColorU8, Idx, A, E> = image.cast_range_into();
    save_to_writer(&image, writer, extension, ColorType::Rgba8)
});

/// Loads an image of `$color`, with `$load: fn(reader, extension) -> EncodeResult<ImageBaseOf<$color>>`.
macro_rules! impl_load_policy {
    ($color:ty, |$reader:ident, $extension:ident| $load:expr) => {
        impl<Idx, A: Allocator + Clone + Default> hexga_encoding::LoadAs<ImageBaseOf<$color, Idx, A>> for SerdeImage
        where
            Idx: Integer + for<'de> CfgDeserialize<'de>,
        {
            fn load_custom_extensions() -> impl Iterator<Item = &'static extension> {
                load_extensions()
            }
            fn load_from_reader_with_custom_extension<R>($reader: R, $extension: Option<&extension>) -> EncodeResult<ImageBaseOf<$color, Idx, A>>
            where
                R: std::io::Read,
            {
                $load
            }
        }
    };
}

impl_load_policy!(ColorU8, |reader, extension| load_from_reader(reader, extension, |img, size| {
    let channels = match img {
        DynamicImage::ImageRgba8(rgba8) => rgba8,
        x => x.to_rgba8(),
    }
    .into_raw();

    if channels.len() != RGBA_CHANNELS * size.area_usize() {
        return Err(EncodeError::custom("Invalid bytes len"));
    }

    let mut pixels = Vec::with_capacity_in(size.area_usize(), A::default());
    pixels.extend(channels.as_chunks::<4>().0.iter().map(|c| ColorU8::rgba(c[0], c[1], c[2], c[3])));
    ImageBaseOf::from_vec(size, pixels).ok_or_else(|| EncodeError::custom("Invalid bytes len"))
}));

impl_load_policy!(ColorU16, |reader, extension| load_from_reader(reader, extension, |img, size| {
    let channels = match img {
        DynamicImage::ImageRgba16(rgba16) => rgba16,
        x => x.to_rgba16(),
    }
    .into_raw();

    if channels.len() != RGBA_CHANNELS * size.area_usize() {
        return Err(EncodeError::custom("Invalid bytes len"));
    }

    let mut pixels = Vec::with_capacity_in(size.area_usize(), A::default());
    pixels.extend(channels.as_chunks::<4>().0.iter().map(|c| ColorU16::rgba(c[0], c[1], c[2], c[3])));
    ImageBaseOf::from_vec(size, pixels).ok_or_else(|| EncodeError::custom("Invalid bytes len"))
}));

impl_load_policy!(Rgba<bool>, |reader, extension| load_from_reader(reader, extension, |img, size| {
    let channels = match img {
        DynamicImage::ImageRgba8(rgba8) => rgba8,
        x => x.to_rgba8(),
    }
    .into_raw();

    if channels.len() != RGBA_CHANNELS * size.area_usize() {
        return Err(EncodeError::custom("Invalid bytes len"));
    }

    let mut pixels = Vec::with_capacity_in(size.area_usize(), A::default());
    pixels.extend(
        channels
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| Rgba::<bool>::rgba(c[0] != 0, c[1] != 0, c[2] != 0, c[3] != 0)),
    );
    ImageBaseOf::from_vec(size, pixels).ok_or_else(|| EncodeError::custom("Invalid bytes len"))
}));

impl_load_policy!(ColorF32, |reader, extension| load_from_reader(reader, extension, |img, size| {
    let channels = match img {
        DynamicImage::ImageRgba32F(rgba32) => rgba32,
        x => x.to_rgba32f(),
    }
    .into_raw();

    if channels.len() != RGBA_CHANNELS * size.area_usize() {
        return Err(EncodeError::custom("Invalid bytes len"));
    }

    let mut pixels = Vec::with_capacity_in(size.area_usize(), A::default());
    pixels.extend(channels.as_chunks::<4>().0.iter().map(|c| ColorF32::rgba(c[0], c[1], c[2], c[3])));
    ImageBaseOf::from_vec(size, pixels).ok_or_else(|| EncodeError::custom("Invalid bytes len"))
}));

impl_load_policy!(ColorF64, |reader, extension| load_from_reader(reader, extension, |img, size| {
    let channels = match img {
        DynamicImage::ImageRgba32F(rgba32) => rgba32,
        x => x.to_rgba32f(),
    }
    .into_raw();

    if channels.len() != RGBA_CHANNELS * size.area_usize() {
        return Err(EncodeError::custom("Invalid bytes len"));
    }

    let mut pixels = Vec::with_capacity_in(size.area_usize(), A::default());
    pixels.extend(
        channels
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| ColorF64::rgba(c[0].cast_into(), c[1].cast_into(), c[2].cast_into(), c[3].cast_into())),
    );
    ImageBaseOf::from_vec(size, pixels).ok_or_else(|| EncodeError::custom("Invalid bytes len"))
}));

impl_load_policy!(HslaF32, |reader, extension| {
    <SerdeImage as hexga_encoding::LoadAs<ImageBaseOf<ColorF32, Idx, A>>>::load_from_reader_with_custom_extension(reader, extension).map(|img| img.map_into(|c| c.to_hsla_f32()))
});
impl_load_policy!(HslaF64, |reader, extension| {
    <SerdeImage as hexga_encoding::LoadAs<ImageBaseOf<ColorF32, Idx, A>>>::load_from_reader_with_custom_extension(reader, extension).map(|img| img.map_into(|c| c.to_hsla_f64()))
});

#[cfg(test)]
mod tests {
    use super::*;

    fn test_image() -> Image {
        Image::from_fn(vec2i(3, 2), |p: Vec2i| ColorU8::rgba((p.x * 80) as u8, (p.y * 120) as u8, 7, 255))
    }

    #[test]
    fn pixels_are_stored_from_the_top_row() {
        let image = ImageBaseOf::<int, int>::from_fn(vec2i(2, 2), |p: Vec2i| p.x + 10 * p.y);
        assert_eq!(image.pixels(), &[10, 11, 0, 1]);
        assert_eq!(image[vec2i(0, 1)], 10);
        assert_eq!(image[vec2i(1, 0)], 1);
    }

    #[test]
    fn debug_prints_the_top_row_first() {
        let image = ImageBaseOf::<int, int>::from_fn(vec2i(2, 2), |p: Vec2i| p.x + 10 * p.y);
        assert_eq!(format!("{:?}", image), "Image(i32, 2x2)\n10 11 \n 0  1 \nsize: (2, 2)\n");
    }

    #[test]
    fn grid_and_image_conversions_keep_every_value_at_its_position() {
        let size = vec2i(3, 4);
        let grid = Grid2::from_fn(size, |p| p.x + 10 * p.y);
        let image = grid.clone().to_image();
        let copied = grid.view().to_image();
        for pos in size.iter_index() {
            assert_eq!(image[pos], grid[pos]);
        }
        assert_eq!(image, copied);
        assert_eq!(image.to_grid(), grid);
    }

    #[test]
    fn png_round_trip() {
        let image = test_image();
        let (bytes, _) = image.save_to_bytes_with_extension(Some("png")).unwrap();

        // The png starts with the top row (y = 1).
        let decoded = ::image::load_from_memory(&bytes).unwrap().to_rgba8();
        assert_eq!(decoded.get_pixel(0, 0).0, [0, 120, 7, 255]);
        assert_eq!(decoded.get_pixel(2, 1).0, [160, 0, 7, 255]);

        let back = Image::load_from_bytes_with_extension(&bytes, Some("png")).unwrap();
        assert_eq!(back, image);
    }

    #[test]
    fn media_type_is_image() {
        assert_eq!(<Image as MediaType>::media_type(), "image");
        assert!(test_image().to_url("png").unwrap().starts_with("data:image/png;base64,"));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_round_trip() {
        use hexga_encoding::markup::*;
        let image = test_image();

        // Human readable: a data URL
        let json = image.to_json().unwrap();
        assert!(json.starts_with("\"data:image/png;base64,"), "{json}");
        assert_eq!(Image::from_json(&json).unwrap(), image);

        let ron = image.to_ron().unwrap();
        assert_eq!(Image::from_ron(&ron).unwrap(), image);

        // Binary
        let bin = image.to_tmp_bin().unwrap();
        assert_eq!(Image::from_tmp_bin_bytes(&bin).unwrap(), image);
    }
}

#[cfg(test)]
mod gif_tests {
    use super::*;

    #[test]
    fn gif_of_another_color_type_is_converted_to_rgba8() {
        let image = ImageOf::<ColorF32>::from_fn(vec2i(2, 2), |p: Vec2i| ColorF32::rgba(p.x as f32, 0., 0., 1.));
        let (bytes, _) = image.save_to_bytes_with_extension(Some("gif")).unwrap();
        let decoded = ::image::load_from_memory(&bytes).unwrap().to_rgba8();
        assert_eq!(decoded.get_pixel(1, 0).0, [255, 0, 0, 255]);
        assert_eq!(decoded.get_pixel(0, 0).0, [0, 0, 0, 255]);
    }
}

#[cfg(test)]
mod load_tests {
    use super::*;

    #[test]
    fn png_round_trip_16_bits() {
        let image = ImageOf::<ColorU16>::from_fn_coef(vec2i(64, 10), |v| rgb(v.x, v.y, 0.0).to_u16_range());
        let (bytes, _) = image.save_to_bytes_with_extension(Some("png")).unwrap();
        let back = ImageOf::<ColorU16>::load_from_bytes_with_extension(&bytes, Some("png")).unwrap();
        assert_eq!(back.pixels(), image.pixels());
    }

    #[test]
    fn png_loaded_as_float_colors() {
        let image = Image::from_fn(vec2i(3, 2), |p: Vec2i| ColorU8::rgba((p.x * 80) as u8, (p.y * 120) as u8, 7, 255));
        let (bytes, _) = image.save_to_bytes_with_extension(Some("png")).unwrap();
        let expected = image.to_rgba_f32();

        let f32_image = ImageOf::<ColorF32>::load_from_bytes_with_extension(&bytes, Some("png")).unwrap();
        let f64_image = ImageOf::<ColorF64>::load_from_bytes_with_extension(&bytes, Some("png")).unwrap();
        for pos in image.size().iter_index() {
            for channel in 0..4 {
                assert!((f32_image[pos][channel] - expected[pos][channel]).abs() < 1e-6);
                assert!((f64_image[pos][channel] - expected[pos][channel] as f64).abs() < 1e-6);
            }
        }
    }
}
