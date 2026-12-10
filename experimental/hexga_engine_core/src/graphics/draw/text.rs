use super::*;
use ab_glyph::{Font as _, ScaleFont as _};
use std::collections::{HashMap, VecDeque};

pub use ab_glyph::{FontArc as Font, InvalidFont};

/// Rasterized text. Build once and draw repeatedly to reuse its GPU texture.
/// Supports kerning and newlines; complex script shaping and font fallback are not provided.
pub struct DrawText {
    image: GpuImage<RgbaU8>,
    pub rect: Rect2,
    pub color: Color,
}

/// Builds text at a pixel height, with its bottom left at the origin.
pub trait RasterizeText {
    fn rasterize_text(&self, text: &str, pixels: f32) -> DrawText;
}

impl RasterizeText for Font {
    fn rasterize_text(&self, text: &str, pixels: f32) -> DrawText {
        assert!(pixels.is_finite() && pixels > 0., "font size must be positive and finite");
        let font = self.as_scaled(pixels);
        let mut pen = ab_glyph::point(0., font.ascent());
        let mut previous = None;
        let mut outlines = Vec::new();
        let mut min_x = 0f32;
        let mut min_y = 0f32;
        let mut max_x = 0f32;
        let mut max_y = pixels;
        for ch in text.chars() {
            if ch == '\n' {
                pen.x = 0.;
                pen.y += font.height() + font.line_gap();
                max_y = max_y.max(pen.y - font.descent());
                previous = None;
                continue;
            }
            if ch.is_control() {
                continue;
            }
            let id = font.glyph_id(ch);
            if let Some(last) = previous {
                pen.x += font.kern(last, id);
            }
            let glyph = id.with_scale_and_position(pixels, pen);
            if let Some(outline) = self.outline_glyph(glyph) {
                let bounds = outline.px_bounds();
                min_x = min_x.min(bounds.min.x);
                min_y = min_y.min(bounds.min.y);
                max_x = max_x.max(bounds.max.x);
                max_y = max_y.max(bounds.max.y);
                outlines.push(outline);
            }
            pen.x += font.h_advance(id);
            max_x = max_x.max(pen.x);
            previous = Some(id);
        }
        let width = std::cmp::max((max_x - min_x).ceil() as int, 1);
        let height = std::cmp::max((max_y - min_y).ceil() as int, 1);
        let mut image = hexga::image::ImageOf::<RgbaU8>::new_uniform(vec2i(width, height), RgbaU8::new(255, 255, 255, 0));
        for outline in outlines {
            let bounds = outline.px_bounds();
            outline.draw(|x, y, coverage| {
                let pos = vec2i(x as int + (bounds.min.x - min_x) as int, height - 1 - y as int - (bounds.min.y - min_y) as int);
                let old = image[pos].a as f32 / 255.;
                image[pos] = RgbaU8::new(255, 255, 255, ((old + coverage * (1. - old)) * 255.).round() as u8);
            });
        }
        DrawText { image: GpuImage::new(image), rect: Rect2::new(Vec2::ZERO, vec2(width as float, height as float)), color: Color::WHITE }
    }
}

impl Drawable for DrawText {
    fn draw_in<R: Drawer>(&self, renderer: &mut R) {
        DrawQuad::new(self.rect, self.color).with_texture(Texture::from(self.image.gpu_texture())).draw_in(renderer);
    }
}

/// A bounded cache of rasterized strings for immediate text drawing.
pub struct TextCache {
    font: Font,
    entries: HashMap<(String, u32), DrawText>,
    insertion_order: VecDeque<(String, u32)>,
    capacity: usize,
}

impl TextCache {
    pub fn new(font: Font) -> Self {
        Self { font, entries: HashMap::new(), insertion_order: VecDeque::new(), capacity: 128 }
    }

    pub fn with_capacity(mut self, capacity: usize) -> Self {
        self.capacity = std::cmp::max(capacity, 1);
        self
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.insertion_order.clear();
    }

    /// Gets a cached texture, rasterizing only when the text or size changes.
    pub fn get(&mut self, text: &str, pixels: f32) -> &DrawText {
        let key = (text.to_owned(), pixels.to_bits());
        if !self.entries.contains_key(&key) {
            if self.entries.len() >= self.capacity {
                if let Some(oldest) = self.insertion_order.pop_front() {
                    self.entries.remove(&oldest);
                }
            }
            self.entries.insert(key.clone(), self.font.rasterize_text(text, pixels));
            self.insertion_order.push_back(key.clone());
        }
        &self.entries[&key]
    }
}

/// Draws cached text in the current renderer. `rect.pos` is the bottom left;
/// `rect.size` sets the final drawn size independently of rasterization size.
pub trait DrawTextExt: Drawer + Sized {
    fn text(&mut self, cache: &mut TextCache, text: &str, pixels: f32, rect: Rect2, color: Color) {
        let cached = cache.get(text, pixels);
        DrawQuad::new(rect, color).with_texture(Texture::from(cached.image.gpu_texture())).draw_in(self);
    }
}
impl<R: Drawer> DrawTextExt for R {}
