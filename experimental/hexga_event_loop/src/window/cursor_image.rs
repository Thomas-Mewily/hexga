//! [`CursorImage`]: the image of a cursor, and the `.cur` files.
use super::*;
use hexga_encoding::{DeducedExtension, prelude::*};
use hexga_image::{
    color::RgbaU8,
    image::{Image, ImageExt},
};
use hexga_io::prelude::*;
use hexga_spatial::prelude::IGrid;
use std::io::{Read, Write};
use winit::window::{CustomCursor, CustomCursorSource};

/// The width and height of a cursor at the normal size: the image of a `.cur` file that has many sizes.
pub(super) const NORMAL_SIZE: usize = 32;
/// The most steps of an animated cursor.
const MAX_STEPS: usize = 1024;
/// The biggest width and height of the image of a `.cur` file.
const MAX_SIZE: usize = 256;
const CUR: &extension = "cur";

/// An image of a `.cur` file.
///
/// Saved and loaded as `.cur` (only uncompressed 1, 24 and 32 bit images are read), or with serde in the other formats.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CursorImage {
    pub image: Image,
    /// The pixel that points (the hotspot of the cursor), from the top left like in a `.cur` file (the y of the
    /// coordinates of [`Image`] goes up).
    pub center: Vec2i,
}

impl Load for CursorImage {
    fn load_custom_extensions() -> impl Iterator<Item = &'static extension> {
        [CUR].into_iter()
    }

    fn load_from_reader_with_custom_extension<R>(mut reader: R, extension: Option<&extension>) -> EncodeResult<Self>
    where
        R: Read,
    {
        if extension.is_some_and(|e| e != CUR) {
            return Err(EncodeError::load_unsupported_extension::<Self>(extension.map(|e| e.to_owned().into())));
        }
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes)?;
        decode(&bytes, NORMAL_SIZE).map(|(image, _)| image).ok_or_else(|| EncodeError::custom("Invalid or unsupported .cur file"))
    }
}

impl Save for CursorImage {
    fn save_custom_extensions() -> impl Iterator<Item = &'static extension> {
        [CUR].into_iter()
    }

    fn save_to_writer_with_custom_extension<'ext, W>(&self, mut writer: W, extension: Option<&'ext extension>) -> EncodeResult<DeducedExtension<'ext>>
    where
        W: Write,
    {
        if extension.is_some_and(|e| e != CUR) {
            return Err(EncodeError::save_unsupported_extension::<Self>(extension.map(|e| e.to_owned().into())));
        }
        let bytes = encode(self).ok_or_else(|| EncodeError::custom(format!("A .cur image is 1 to {MAX_SIZE} pixels wide and high, with its center inside")))?;
        writer.write_all(&bytes)?;
        Ok(CUR.into())
    }
}

impl CursorImage {
    /// The `winit` cursor of this image, `scale` times bigger.
    pub(crate) fn source(&self, scale: float) -> Option<CustomCursorSource> {
        let size = vec2i(self.image.width(), self.image.height());
        if size.x <= 0 || size.y <= 0 {
            return None;
        }
        // Browsers refuse the cursors over 128 pixels, and the systems the huge ones.
        let biggest_allowed: float = if cfg!(target_arch = "wasm32") { 128. } else { 512. };
        let biggest = if size.x > size.y { size.x } else { size.y } as float;
        let scale = if scale * biggest > biggest_allowed { biggest_allowed / biggest } else { scale };

        let scaled = |value: int| (value as float * scale).round() as int;
        let new_size = vec2i(Ord::max(scaled(size.x), 1), Ord::max(scaled(size.y), 1));
        let pixels = scaled_pixels(self.image.pixels(), (size.x as usize, size.y as usize), (new_size.x as usize, new_size.y as usize));

        let pixels: &[u8] = hexga_core::bit::transmute_slice(&pixels);
        // Inside the new image, even once rounded.
        let x = Ord::clamp(scaled(self.center.x), 0, new_size.x - 1) as u16;
        let y = Ord::clamp(scaled(self.center.y), 0, new_size.y - 1) as u16;
        CustomCursor::from_rgba(pixels.to_vec(), new_size.x as u16, new_size.y as u16, x, y).ok()
    }
}

/// The pixels of an image at another size, row by row. To enlarge it, it is first doubled with [`scale2x`] until it is
/// big enough, so that a small image doesn't get big square pixels, then reduced to the exact size.
fn scaled_pixels(pixels: &[RgbaU8], size: (usize, usize), new_size: (usize, usize)) -> Vec<RgbaU8> {
    let (mut pixels, mut size) = (pixels.to_vec(), size);
    while size.0 < new_size.0 || size.1 < new_size.1 {
        pixels = scale2x(&pixels, size);
        size = (size.0 * 2, size.1 * 2);
    }
    resample(&pixels, size, new_size)
}

/// Doubles an image with the Scale2x (or EPX) algorithm: a pixel becomes four, and a corner takes the color of its two
/// neighbors when they are the same, which rounds the diagonals. No color is added.
fn scale2x(pixels: &[RgbaU8], (width, height): (usize, usize)) -> Vec<RgbaU8> {
    let mut doubled = vec![RgbaU8::new(0, 0, 0, 0); 4 * pixels.len()];
    for y in 0..height {
        for x in 0..width {
            let at = y * width + x;
            let pixel = pixels[at];
            // Outside of the image, like the pixel itself.
            let up = if y > 0 { pixels[at - width] } else { pixel };
            let down = if y + 1 < height { pixels[at + width] } else { pixel };
            let left = if x > 0 { pixels[at - 1] } else { pixel };
            let right = if x + 1 < width { pixels[at + 1] } else { pixel };
            let corner = |side: RgbaU8, other: RgbaU8, opposite_side: RgbaU8, opposite_other: RgbaU8| {
                if side == other && side != opposite_other && other != opposite_side { side } else { pixel }
            };
            let top = 2 * (y * 2 * width + x);
            let bottom = top + 2 * width;
            doubled[top] = corner(left, up, right, down);
            doubled[top + 1] = corner(up, right, down, left);
            doubled[bottom] = corner(down, left, up, right);
            doubled[bottom + 1] = corner(right, down, left, up);
        }
    }
    doubled
}

/// The pixels of an image at another size, row by row: each one is the average of the part of the image it covers (the
/// colors weighted by their alpha). The shapes keep their proportions at any size, with smooth edges.
fn resample(pixels: &[RgbaU8], (width, height): (usize, usize), (new_width, new_height): (usize, usize)) -> Vec<RgbaU8> {
    // The pixels covered along one side by a new one, and how much of each.
    let covered = |at: usize, size: usize, new_size: usize| {
        let step = size as f64 / new_size as f64;
        let (start, end) = (at as f64 * step, (at + 1) as f64 * step);
        (start as usize..size).take_while(move |from| (*from as f64) < end - 1e-9).map(move |from| {
            let (low, high) = (from as f64, (from + 1) as f64);
            (from, (if end < high { end } else { high }) - (if start > low { start } else { low }))
        })
    };
    let mut resampled = Vec::with_capacity(new_width * new_height);
    for y in 0..new_height {
        for x in 0..new_width {
            let (mut color, mut alpha, mut total) = ([0.; 3], 0., 0.);
            for (from_y, weight_y) in covered(y, height, new_height) {
                for (from_x, weight_x) in covered(x, width, new_width) {
                    let pixel = pixels[from_y * width + from_x];
                    let weight = weight_x * weight_y;
                    let visible = weight * pixel.a as f64;
                    color[0] += visible * pixel.r as f64;
                    color[1] += visible * pixel.g as f64;
                    color[2] += visible * pixel.b as f64;
                    alpha += visible;
                    total += weight;
                }
            }
            let channel = |value: f64| if alpha > 0. { (value / alpha).round() as u8 } else { 0 };
            resampled.push(RgbaU8::new(channel(color[0]), channel(color[1]), channel(color[2]), (alpha / total).round() as u8));
        }
    }
    resampled
}

/// What a pixel of a cursor does to the screen.
#[derive(Clone, Copy, PartialEq)]
enum Pixel {
    Transparent,
    Color(RgbaU8),
    Invert,
}

/// The image of a `.cur` file with the most colors and, when it has many sizes, the smallest one of at least `wanted`
/// pixels wide (else the biggest). Also returns the width the file gives for it (the image can have a margin around).
///
/// Only the uncompressed 1, 24 and 32 bit images are read: the ones of these files.
///
/// Not a general image decoder, because the usual ones make the pixels that invert the screen transparent, and some of
/// these cursors are made of them only. `winit` can't invert the screen: they are drawn white, with a black outline.
pub(super) fn decode(file: &[u8], wanted: usize) -> Option<(CursorImage, usize)> {
    let u16_at = |at: usize| Some(u16::from_le_bytes(file.get(at..at + 2)?.try_into().ok()?) as usize);
    let u32_at = |at: usize| Some(u32::from_le_bytes(file.get(at..at + 4)?.try_into().ok()?) as usize);

    // The directory: for each image, its hotspot and where its data is (a bitmap: header, palette, colors, mask).
    let (entry, data, bits) = (0..u16_at(4)?)
        .filter_map(|index| {
            let entry = 6 + 16 * index;
            let data = u32_at(entry + 12)?;
            Some((entry, data, u16_at(data + 14)?))
        })
        .filter(|&(.., bits)| bits == 1 || bits == 24 || bits == 32)
        .min_by_key(|&(entry, _, bits)| {
            // A side of 256 is written 0.
            let width = match file.get(entry) {
                Some(0) | None => 256,
                Some(&width) => width as usize,
            };
            (std::cmp::Reverse(bits), width < wanted, width.abs_diff(wanted))
        })?;
    // The height counts the colors and the mask.
    let (width, height) = (u32_at(data + 4)?, u32_at(data + 8)? / 2);
    // Also avoids huge allocations for a corrupted file.
    if width == 0 || height == 0 || width > MAX_SIZE || height > MAX_SIZE {
        return None;
    }
    let palette = data + u32_at(data)?;
    let colors = if bits == 1 { palette + 2 * 4 } else { palette };
    // The lines are padded to 4 bytes, and the bottom one is first.
    let line = |bits: usize| (width * bits).div_ceil(32) * 4;
    let mask = colors + line(bits) * height;
    let bit = |start: usize, x: usize, y: usize| Some(file.get(start + y * line(1) + x / 8)? & (0x80 >> (x % 8)) != 0);
    // With 32 bits, the colors have their alpha. Some old files leave it at zero, and only have the mask like the others.
    let has_alpha = bits == 32 && (0..width * height).any(|at| file.get(colors + 4 * at + 3).is_some_and(|alpha| *alpha != 0));

    let mut pixels = Vec::with_capacity(width * height);
    for y in (0..height).rev() {
        for x in 0..width {
            let at = match bits {
                1 => palette + 4 * bit(colors, x, y)? as usize,
                24 => colors + y * line(24) + 3 * x,
                _ => colors + y * line(32) + 4 * x,
            };
            let bgr = file.get(at..at + 3)?;
            let color = |alpha| Pixel::Color(RgbaU8::new(bgr[2], bgr[1], bgr[0], alpha));
            pixels.push(match (bit(mask, x, y)?, bgr == [0, 0, 0]) {
                _ if has_alpha => color(*file.get(at + 3)?),
                (false, _) => color(255),
                (true, true) => Pixel::Transparent,
                (true, false) => Pixel::Invert,
            });
        }
    }

    // Outside of the image (the coordinates can have wrapped below zero), nothing.
    let pixel = |x: usize, y: usize| if x < width && y < height { pixels[y * width + x] } else { Pixel::Transparent };
    let touches_inverted = |x: usize, y: usize| {
        (0..3).any(|dy| (0..3).any(|dx| pixel(x.wrapping_add(dx).wrapping_sub(1), y.wrapping_add(dy).wrapping_sub(1)) == Pixel::Invert))
    };

    // The black outline of the inverted pixels can go one pixel outside of the image.
    let margin = usize::from(pixels.iter().any(|pixel| *pixel == Pixel::Invert));
    let (outlined_width, outlined_height) = (width + 2 * margin, height + 2 * margin);
    let pixels = (0..outlined_width * outlined_height)
        .map(|at| {
            let (x, y) = ((at % outlined_width).wrapping_sub(margin), (at / outlined_width).wrapping_sub(margin));
            match pixel(x, y) {
                Pixel::Color(color) => color,
                Pixel::Invert => RgbaU8::new(255, 255, 255, 255),
                Pixel::Transparent if touches_inverted(x, y) => RgbaU8::new(0, 0, 0, 255),
                Pixel::Transparent => RgbaU8::new(0, 0, 0, 0),
            }
        })
        .collect();

    let center = vec2i((u16_at(entry + 4)? + margin) as int, (u16_at(entry + 6)? + margin) as int);
    let image = Image::from_vec(vec2i(outlined_width as int, outlined_height as int), pixels)?;
    Some((CursorImage { image, center }, width))
}

/// The steps of an animated cursor (`.ani`: a RIFF file with a `.cur` for each frame), with the time each one is shown,
/// and the width given for their images. The steps showing the same frame share their image.
pub(super) fn decode_ani(file: &[u8], wanted: usize) -> Option<(usize, Vec<(Arc<CursorImage>, Duration)>)> {
    /// A name, a size, and the content, padded to 2 bytes.
    fn chunks(mut data: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
        std::iter::from_fn(move || {
            let name = data.get(0..4)?;
            let size = u32::from_le_bytes(data.get(4..8)?.try_into().ok()?) as usize;
            let content = data.get(8..size.checked_add(8)?)?;
            data = data.get(8 + size + size % 2..).unwrap_or_default();
            Some((name, content))
        })
    }
    let numbers = |data: &[u8]| data.chunks_exact(4).map(|n| u32::from_le_bytes([n[0], n[1], n[2], n[3]]) as usize).collect::<Vec<_>>();
    if file.get(0..4)? != b"RIFF" || file.get(8..12)? != b"ACON" {
        return None;
    }

    // The times are in 1/60 of a second.
    let (mut frames, mut rates, mut sequence, mut default_rate) = (Vec::new(), Vec::new(), Vec::new(), 0);
    let mut size = 0;
    for (name, content) in chunks(file.get(12..)?) {
        match name {
            b"anih" => default_rate = *numbers(content).get(7)?,
            b"rate" => rates = numbers(content),
            b"seq " => sequence = numbers(content),
            b"LIST" if content.starts_with(b"fram") => {
                for (_, icon) in chunks(&content[4..]).filter(|(name, _)| *name == b"icon") {
                    let (image, width) = decode(icon, wanted)?;
                    size = width;
                    frames.push(Arc::new(image));
                    if frames.len() > MAX_STEPS {
                        return None;
                    }
                }
            }
            _ => {}
        }
    }

    let count = if sequence.is_empty() { frames.len() } else { sequence.len() };
    if count == 0 || count > MAX_STEPS {
        return None;
    }
    let steps = (0..count)
        .map(|step| {
            let frame = frames.get(sequence.get(step).copied().unwrap_or(step))?.clone();
            let rate = Ord::max(rates.get(step).copied().unwrap_or(default_rate), 1);
            Some((frame, Duration::from_secs(rate as float / 60.)))
        })
        .collect::<Option<Vec<_>>>()?;
    Some((size, steps))
}

/// A `.cur` file with this image only, in 32 bits: [`decode`] reads it back.
fn encode(cursor: &CursorImage) -> Option<Vec<u8>> {
    let size = |value: int| usize::try_from(value).ok();
    let (width, height) = (size(cursor.image.width())?, size(cursor.image.height())?);
    let (x, y) = (size(cursor.center.x)?, size(cursor.center.y)?);
    // So the center being inside also means that the image isn't empty.
    if width > MAX_SIZE || height > MAX_SIZE || x >= width || y >= height {
        return None;
    }
    let mask_line = width.div_ceil(32) * 4;
    let data_len = 40 + (4 * width + mask_line) * height;

    let mut file = Vec::with_capacity(22 + data_len);
    // The directory: a cursor (type 2) with a single image, whose data is right after. A side of 256 is written 0.
    file.extend([0u16, 2, 1].into_iter().flat_map(u16::to_le_bytes));
    file.extend([width as u8, height as u8, 0, 0]);
    file.extend([x as u16, y as u16].into_iter().flat_map(u16::to_le_bytes));
    file.extend([data_len as u32, 22].into_iter().flat_map(u32::to_le_bytes));
    // The header of the bitmap: its size, width, height (of the colors and the mask), planes and bits, the rest is zero.
    file.extend([40, width as u32, 2 * height as u32].into_iter().flat_map(u32::to_le_bytes));
    file.extend([1u16, 32].into_iter().flat_map(u16::to_le_bytes));
    file.extend([0; 24]);
    // The bottom line is first: the colors, then the mask of the transparent pixels.
    let lines = || cursor.image.pixels().chunks_exact(width).rev();
    for pixel in lines().flatten() {
        // Without the color of the transparent ones: in a fully transparent image, it would be read as inverting.
        file.extend(if pixel.a == 0 { [0; 4] } else { [pixel.b, pixel.g, pixel.r, pixel.a] });
    }
    for line in lines() {
        let mut mask = vec![0u8; mask_line];
        for (x, pixel) in line.iter().enumerate() {
            if pixel.a == 0 {
                mask[x / 8] |= 0x80 >> (x % 8);
            }
        }
        file.extend(mask);
    }
    Some(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sizes_of_a_cur_file_are_limited() {
        let cursor = |side: int, center: int| CursorImage { image: Image::from_fn(vec2i(side, side), |_: Vec2i| RgbaU8::new(0, 0, 0, 0)), center: vec2i(center, center) };

        // Fully transparent, and the biggest size.
        let (bytes, _) = cursor(256, 255).save_to_bytes().unwrap();
        assert_eq!(CursorImage::load_from_bytes(&bytes).unwrap(), cursor(256, 255));
        assert!(cursor(257, 0).save_to_bytes().is_err());
        assert!(cursor(32, 32).save_to_bytes().is_err());

        // A width that would need a huge allocation.
        let mut corrupted = bytes;
        corrupted[26..30].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(CursorImage::load_from_bytes(&corrupted).is_err());
    }

    #[test]
    fn a_resampled_image_is_the_average_of_what_it_covers() {
        let (red, clear) = (RgbaU8::new(200, 0, 0, 255), RgbaU8::new(0, 255, 0, 0));
        let pixels = [red, clear, clear, red];
        let none = RgbaU8::new(0, 0, 0, 0);
        // The same size only loses the hidden color of the transparent pixels.
        assert_eq!(resample(&pixels, (2, 2), (2, 2)), [red, none, none, red]);
        let bigger = resample(&pixels, (2, 2), (4, 4));
        assert_eq!(bigger[0..8], [red, red, none, none, red, red, none, none]);
        // The color of the transparent pixels doesn't count.
        assert_eq!(resample(&pixels, (2, 2), (1, 1)), [RgbaU8::new(200, 0, 0, 128)]);
        // At 1.5 times, the pixel in the middle covers two halves.
        assert_eq!(resample(&[red, clear], (2, 1), (3, 1)), [red, RgbaU8::new(200, 0, 0, 128), none]);
    }

    #[test]
    fn doubling_rounds_the_diagonals() {
        let (o, x) = (RgbaU8::new(0, 0, 0, 0), RgbaU8::new(255, 255, 255, 255));
        // A diagonal of two pixels: instead of two squares touching by a corner, a line.
        let doubled = scale2x(&[x, o, o, x], (2, 2));
        #[rustfmt::skip]
        let expected = [
            x, x, o, o,
            x, o, x, o,
            o, x, o, x,
            o, o, x, x,
        ];
        assert_eq!(doubled, expected);
        // A full image doesn't change.
        assert_eq!(scale2x(&[x; 4], (2, 2)), [x; 16]);
    }

    #[test]
    fn an_animated_cursor_is_read() {
        let frame = |red: u8| {
            let image = Image::from_fn(vec2i(32, 32), |_: Vec2i| RgbaU8::new(red, 0, 0, 255));
            CursorImage { image, center: vec2i(3, 4) }
        };
        let chunk = |name: &[u8; 4], content: &[u8]| [&name[..], &(content.len() as u32).to_le_bytes(), content, &[0][..content.len() % 2]].concat();
        let words = |words: &[u32]| words.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<_>>();

        let frames = [Vec::from(*b"fram"), chunk(b"icon", &encode(&frame(1)).unwrap()), chunk(b"icon", &encode(&frame(2)).unwrap())].concat();
        let body = [
            Vec::from(*b"ACON"),
            chunk(b"anih", &words(&[36, 2, 3, 0, 0, 0, 0, 6, 1])),
            chunk(b"seq ", &words(&[1, 0, 1])),
            chunk(b"LIST", &frames),
        ]
        .concat();
        let file = chunk(b"RIFF", &body);

        let (size, steps) = decode_ani(&file, 32).unwrap();
        assert_eq!((size, steps.len()), (32, 3));
        assert_eq!(*steps[0].0, frame(2));
        assert_eq!(*steps[1].0, frame(1));
        assert!(Arc::ptr_eq(&steps[0].0, &steps[2].0));
        assert_eq!(steps[0].1, Duration::from_secs(6. / 60.));
        assert!(decode_ani(&file[..20], 32).is_none());
    }

    #[test]
    fn the_center_stays_inside_a_scaled_cursor() {
        let image = Image::from_fn(vec2i(32, 32), |_: Vec2i| RgbaU8::new(255, 0, 0, 255));
        let cursor = CursorImage { image, center: vec2i(31, 31) };
        for scale in [0.25, 0.5, 1., 1.5, 3., 8., 100.] {
            assert!(cursor.source(scale).is_some(), "{scale}");
        }
    }
}
