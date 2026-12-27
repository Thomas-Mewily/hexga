//! An outline font, read from a `.ttf`, `.otf`, `.woff` or `.woff2` file: its metrics, its chars rasterized at a font size,
//! and (with the `font_sdf` feature) their signed distance fields.
use crate::*;
use crate::texture::Texture;
use ab_glyph::{Font as _, ScaleFont as _};
use std::collections::HashMap;
use std::sync::Mutex;

/// The kind of file of an outline font.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum OutlineFormat {
    /// TrueType (also a font collection: its first font).
    Ttf,
    /// OpenType with CFF outlines.
    Otf,
    /// A compressed `.ttf` or `.otf` (zlib).
    #[cfg(feature = "font_woff2")]
    Woff,
    /// A compressed `.ttf` or `.otf` (brotli).
    #[cfg(feature = "font_woff2")]
    Woff2,
}

/// The extensions of an outline font file.
#[cfg(feature = "font_woff2")]
pub(crate) const OUTLINE_EXTENSIONS: &[&extension] = &["ttf", "otf", "woff", "woff2"];
#[cfg(not(feature = "font_woff2"))]
pub(crate) const OUTLINE_EXTENSIONS: &[&extension] = &["ttf", "otf"];

impl OutlineFormat {
    pub const fn extension(self) -> &'static extension {
        match self {
            Self::Ttf => "ttf",
            Self::Otf => "otf",
            #[cfg(feature = "font_woff2")]
            Self::Woff => "woff",
            #[cfg(feature = "font_woff2")]
            Self::Woff2 => "woff2",
        }
    }
    pub fn from_extension(extension: &extension) -> Option<Self> {
        match extension {
            "ttf" | "ttc" => Some(Self::Ttf),
            "otf" => Some(Self::Otf),
            #[cfg(feature = "font_woff2")]
            "woff" => Some(Self::Woff),
            #[cfg(feature = "font_woff2")]
            "woff2" => Some(Self::Woff2),
            _ => None,
        }
    }
    /// From the first bytes of the file, whatever its extension.
    fn of_bytes(bytes: &[u8]) -> Result<Self, &'static str> {
        match bytes.get(..4) {
            Some([0, 1, 0, 0] | b"true" | b"ttcf") => Ok(Self::Ttf),
            Some(b"OTTO") => Ok(Self::Otf),
            #[cfg(feature = "font_woff2")]
            Some(b"wOFF") => Ok(Self::Woff),
            #[cfg(feature = "font_woff2")]
            Some(b"wOF2") => Ok(Self::Woff2),
            #[cfg(not(feature = "font_woff2"))]
            Some(b"wOFF" | b"wOF2") => Err("A .woff or .woff2 font needs the `font_woff2` feature of hexga_graphics"),
            _ => Err("Not a .ttf, .otf, .woff or .woff2 font"),
        }
    }
    /// A `.ttf` or a `.otf` file: the font itself, not compressed.
    fn is_sfnt(self) -> bool {
        matches!(self, Self::Ttf | Self::Otf)
    }
}

pub(crate) struct OutlineFont {
    /// Never compressed.
    font: ab_glyph::FontVec,
    /// The file it was read from, when it isn't [`Self::font`] (a `.woff`, a `.woff2`).
    compressed: Option<Vec<u8>>,
    format: OutlineFormat,
    /// Multiplies the size given to `ab_glyph`: puts a pixel font on its grid (see [`Font::hexga_pixel`]).
    scale: f32,
    /// The measures of each char already asked, in font units: reading an outline parses it, and allocates.
    unscaled: Mutex<HashMap<char, GlyphMetrics>>,
}

impl OutlineFont {
    pub fn from_bytes(bytes: Vec<u8>) -> EncodeResult<Self> {
        let format = OutlineFormat::of_bytes(&bytes).map_err(EncodeError::custom)?;
        let (font, compressed) = match format {
            #[cfg(feature = "font_woff2")]
            OutlineFormat::Woff => (wuff::decompress_woff1(&bytes).map_err(|e| EncodeError::custom(format!("Failed to read the .woff font: {e:?}")))?, Some(bytes)),
            #[cfg(feature = "font_woff2")]
            OutlineFormat::Woff2 => (wuff::decompress_woff2(&bytes).map_err(|e| EncodeError::custom(format!("Failed to read the .woff2 font: {e:?}")))?, Some(bytes)),
            _ => (bytes, None),
        };
        let font = ab_glyph::FontVec::try_from_vec(font).map_err(|e| EncodeError::custom(format!("Failed to read the font: {e}")))?;
        Ok(Self { font, compressed, format, scale: 1., unscaled: Mutex::new(HashMap::new()) })
    }

    /// Every size given to `ab_glyph` multiplied by `scale`.
    pub fn with_scale(self, scale: f32) -> Self {
        Self { scale, unscaled: Mutex::new(HashMap::new()), ..self }
    }

    pub fn format(&self) -> OutlineFormat {
        self.format
    }
    /// The bytes of its file in `format` (`None`: the one it was read from). A compressed font gives its `.ttf` / `.otf`,
    /// not the other way around.
    pub fn file_bytes(&self, format: Option<OutlineFormat>) -> Option<&[u8]> {
        match format {
            None => Some(self.compressed.as_deref().unwrap_or(self.font.as_slice())),
            Some(format) if format == self.format => self.file_bytes(None),
            Some(format) if format.is_sfnt() => Some(self.font.as_slice()),
            Some(_) => None,
        }
    }

    /// The units of an em, and the height of a line without its gap (the ascent minus the descent), in font units.
    pub fn line_units(&self) -> (f32, f32) {
        (self.font.units_per_em().unwrap_or(2048.), self.font.ascent_unscaled() - self.font.descent_unscaled())
    }

    fn scaled(&self, size: float) -> ab_glyph::PxScaleFont<&ab_glyph::FontVec> {
        self.font.as_scaled(size as f32 * self.scale)
    }

    pub fn font_metrics(&self, size: float) -> FontMetrics {
        let font = self.scaled(size);
        FontMetrics { ascent: font.ascent() as float, descent: -font.descent() as float, line_gap: font.line_gap() as float }
    }

    pub fn glyph_metrics(&self, c: char, size: float) -> GlyphMetrics {
        let scale = self.scaled(size).scale_factor().horizontal as float;
        let GlyphMetrics { advance, bounds } = self.unscaled_glyph_metrics(c);
        GlyphMetrics { advance: advance * scale, bounds: Rect2::new(bounds.pos * scale, bounds.size * scale) }
    }

    pub fn kerning(&self, left: char, right: char, size: float) -> float {
        let font = self.scaled(size);
        font.kern(self.glyph_id(left), self.glyph_id(right)) as float
    }

    /// The glyph of `c`. A space that isn't in the font (see [`is_no_break_space`]) is a normal one.
    fn glyph_id(&self, c: char) -> ab_glyph::GlyphId {
        let id = self.font.glyph_id(c);
        // `0`: the glyph of the missing chars.
        if id.0 == 0 && is_no_break_space(c) { self.font.glyph_id(' ') } else { id }
    }

    /// The measures of `c` in font units: read from the font the first time only.
    fn unscaled_glyph_metrics(&self, c: char) -> GlyphMetrics {
        let font = &self.font;
        *self.unscaled.lock().unwrap_or_else(|poison| poison.into_inner()).entry(c).or_insert_with(|| {
            let id = self.glyph_id(c);
            // The outline is in font units, y up: no rasterization, no gpu.
            let bounds = match font.outline(id) {
                Some(outline) => {
                    // `ab_glyph` gives the top as `min.y`: in font units, y up.
                    let (min, max) = (outline.bounds.min, outline.bounds.max);
                    let (bottom, top) = (min.y.min(max.y), min.y.max(max.y));
                    Rect2::new(vec2(min.x as float, bottom as float), vec2((max.x - min.x) as float, (top - bottom) as float))
                }
                None => Rect2::new(Vec2::ZERO, Vec2::ZERO),
            };
            GlyphMetrics { advance: font.h_advance_unscaled(id) as float, bounds }
        })
    }

    /// `c` rasterized at `font_size` pixels: white, its coverage as alpha. `binarize`: each pixel fully opaque or fully
    /// transparent (a pixel font).
    pub fn rasterize(&self, c: char, font_size: FontSize, binarize: bool) -> Glyph {
        let font = self.scaled(font_size as float);
        let id = self.glyph_id(c);
        let advance = font.h_advance(id) as float;
        let empty = || Glyph { char: c, font_size, metrics: GlyphMetrics { advance, bounds: Rect2::new(Vec2::ZERO, Vec2::ZERO) }, image: GlyphImage::None };
        let Some(outline) = self.font.outline_glyph(id.with_scale_and_position(font.scale(), ab_glyph::point(0., 0.))) else {
            return empty();
        };
        let bounds = outline.px_bounds();
        let size = vec2i(bounds.width().round() as int, bounds.height().round() as int);
        if size.x <= 0 || size.y <= 0 {
            return empty();
        }
        // Top row first, like the outline.
        let mut pixels = vec![RgbaU8::new(255, 255, 255, 0); size.area_usize()];
        outline.draw(|x, y, coverage| {
            if let Some(pixel) = pixels.get_mut(y as usize * size.x as usize + x as usize) {
                let coverage = if binarize { if coverage >= 0.5 { 1. } else { 0. } } else { coverage.clamp(0., 1.) };
                pixel.a = (coverage * 255.).round() as u8;
            }
        });
        if pixels.iter().all(|pixel| pixel.a == 0) {
            return empty();
        }
        let texture = Texture::<RgbaU8>::new(size);
        texture.write_pixels(Rect2i::new(Vec2i::ZERO, size), &pixels);
        // ab_glyph: y down from the baseline. Here: y up.
        let pos = vec2(bounds.min.x as float, -(bounds.max.y as float));
        Glyph { char: c, font_size, metrics: GlyphMetrics { advance, bounds: Rect2::new(pos, vec2(size.x as float, size.y as float)) }, image: GlyphImage::Texture(texture) }
    }
}

/// The font size of the signed distance fields, in pixels: one for every size on the screen.
#[cfg(feature = "font_sdf")]
pub(crate) const SDF_FONT_SIZE: FontSize = 48;
/// The distance of a signed distance field from `0` to `1`, in its pixels: also its margin around the char.
#[cfg(feature = "font_sdf")]
pub(crate) const SDF_RANGE: float = 4.;

#[cfg(feature = "font_sdf")]
impl OutlineFont {
    /// The multi-channel signed distance field of `c`, at [`SDF_FONT_SIZE`].
    pub fn sdf_glyph(&self, c: char) -> Glyph {
        use fdsm::{
            bezier::scanline::FillRule,
            correct_error::{correct_error_msdf, ErrorCorrectionConfig},
            generate::generate_msdf,
            render::correct_sign_msdf,
            shape::Shape,
            transform::Transform,
        };

        let font_size = SDF_FONT_SIZE;
        let font = self.scaled(font_size as float);
        let id = self.glyph_id(c);
        let advance = font.h_advance(id) as float;
        let empty = || Glyph { char: c, font_size, metrics: GlyphMetrics { advance, bounds: Rect2::new(Vec2::ZERO, Vec2::ZERO) }, image: GlyphImage::None };

        let Ok(face) = ttf_parser::Face::parse(self.font.as_slice(), 0) else {
            return empty();
        };
        let glyph_id = ttf_parser::GlyphId(id.0);
        let (Some(mut shape), Some(bbox)) = (fdsm_ttf_parser::load_shape_from_face(&face, glyph_id), face.glyph_bounding_box(glyph_id)) else {
            return empty();
        };
        // Pixels of the field for one font unit, and its margin in pixels.
        let (unit, range) = (font.scale_factor().horizontal as f64, SDF_RANGE as f64);
        let (x_min, x_max, y_min, y_max) = (bbox.x_min as f64, bbox.x_max as f64, bbox.y_min as f64, bbox.y_max as f64);
        let width = ((x_max - x_min) * unit + 2. * range).ceil() as u32;
        let height = ((y_max - y_min) * unit + 2. * range).ceil() as u32;
        if width == 0 || height == 0 {
            return empty();
        }
        // From font units (y up) to the pixels of the field, top row first.
        let matrix = nalgebra::Matrix3::new(
            unit, 0., range - x_min * unit,
            0., -unit, range + y_max * unit,
            0., 0., 1.,
        );
        shape.transform(&nalgebra::Affine2::from_matrix_unchecked(matrix));
        let colored = Shape::edge_coloring_simple(shape, 0.03, 69441337420);
        let prepared = colored.prepare();
        let mut field = ::image::Rgb32FImage::new(width, height);
        generate_msdf(&prepared, range, &mut field);
        // The texels whose channels would draw a wrong edge once filtered (dots in the char) get a single distance. Before the
        // sign is corrected.
        correct_error_msdf(&mut field, &colored, &prepared, range, &ErrorCorrectionConfig::default());
        correct_sign_msdf(&mut field, &prepared, FillRule::Nonzero);

        // A texture is sRGB: the distance is written encoded, so that the gpu reads (and filters) the distance itself.
        let encode = srgb_encoded;
        let pixels: Vec<RgbaU8> = field.pixels().map(|p| RgbaU8::new(encode(p[0]), encode(p[1]), encode(p[2]), 255)).collect();
        let size = vec2i(width as int, height as int);
        let texture = Texture::<RgbaU8>::new(size);
        texture.write_pixels(Rect2i::new(Vec2i::ZERO, size), &pixels);
        // Y up from the pen: the top of the field is the top of the char plus the margin.
        let top = (y_max * unit + range) as float;
        let pos = vec2((x_min * unit - range) as float, top - height as float);
        let bounds = Rect2::new(pos, vec2(width as float, height as float));
        Glyph { char: c, font_size, metrics: GlyphMetrics { advance, bounds }, image: GlyphImage::Sdf { texture, range: SDF_RANGE } }
    }
}

/// The 8 bits sRGB value of a linear value from `0` to `1`.
#[cfg(feature = "font_sdf")]
fn srgb_encoded(linear: f32) -> u8 {
    let linear = linear.clamp(0., 1.);
    let srgb = if linear <= 0.0031308 { linear * 12.92 } else { 1.055 * linear.powf(1. / 2.4) - 0.055 };
    (srgb * 255.).round().clamp(0., 255.) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_format_is_read_from_the_bytes() {
        assert_eq!(OutlineFormat::of_bytes(include_bytes!("hexga-pixel.ttf")), Ok(OutlineFormat::Ttf));
        assert_eq!(OutlineFormat::of_bytes(b"OTTO...."), Ok(OutlineFormat::Otf));
        assert!(OutlineFormat::of_bytes(b"not a font").is_err());
        assert!(OutlineFormat::of_bytes(b"wOF2....").is_err() != cfg!(feature = "font_woff2"));
    }

    /// A `.woff` of `sfnt`, its tables not compressed (the format allows it).
    #[cfg(feature = "font_woff2")]
    fn woff(sfnt: &[u8]) -> Vec<u8> {
        let u32_at = |i: usize| u32::from_be_bytes([sfnt[i], sfnt[i + 1], sfnt[i + 2], sfnt[i + 3]]);
        let count = u16::from_be_bytes([sfnt[4], sfnt[5]]) as usize;
        // Tag, checksum, offset and length of each table.
        let tables: Vec<(&[u8], u32, usize, usize)> = (0..count).map(|i| 12 + 16 * i).map(|r| (&sfnt[r..r + 4], u32_at(r + 4), u32_at(r + 8) as usize, u32_at(r + 12) as usize)).collect();
        let padded = |length: usize| (length + 3) & !3;
        let sfnt_size = 12 + 16 * count + tables.iter().map(|table| padded(table.3)).sum::<usize>();
        let data = 44 + 20 * count;

        let mut woff = Vec::new();
        woff.extend(b"wOFF");
        woff.extend(&sfnt[..4]);
        // Its length, written at the end.
        woff.extend(0u32.to_be_bytes());
        woff.extend((count as u16).to_be_bytes());
        woff.extend(0u16.to_be_bytes());
        woff.extend((sfnt_size as u32).to_be_bytes());
        woff.extend([0, 1, 0, 0]);
        // No metadata, no private data.
        woff.extend([0; 20]);
        let mut body = Vec::new();
        for (tag, checksum, offset, length) in tables {
            woff.extend(tag);
            woff.extend(((data + body.len()) as u32).to_be_bytes());
            // As long compressed as not: stored as it is.
            woff.extend((length as u32).to_be_bytes());
            woff.extend((length as u32).to_be_bytes());
            woff.extend(checksum.to_be_bytes());
            body.extend(&sfnt[offset..offset + length]);
            body.resize(padded(body.len()), 0);
        }
        woff.extend(body);
        let length = woff.len() as u32;
        woff[8..12].copy_from_slice(&length.to_be_bytes());
        woff
    }

    #[cfg(feature = "font_woff2")]
    #[test]
    fn a_woff_font_is_read_and_saved_as_it_was() {
        let ttf = include_bytes!("hexga-pixel.ttf");
        let bytes = woff(ttf);
        let font = OutlineFont::from_bytes(bytes.clone()).unwrap();
        assert_eq!(font.format(), OutlineFormat::Woff);
        assert_eq!(font.file_bytes(None), Some(bytes.as_slice()));
        assert!(font.file_bytes(Some(OutlineFormat::Woff2)).is_none());
        // Its `.ttf` is the same font.
        let back = OutlineFont::from_bytes(Vec::from(font.file_bytes(Some(OutlineFormat::Ttf)).unwrap())).unwrap();
        let original = OutlineFont::from_bytes(Vec::from(ttf.as_slice())).unwrap();
        for c in "Agé ?".chars() {
            assert_eq!(back.glyph_metrics(c, 17.), original.glyph_metrics(c, 17.));
            assert_eq!(font.glyph_metrics(c, 17.), original.glyph_metrics(c, 17.));
        }
    }
}
