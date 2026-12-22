//! A texture font: its chars are drawn in an image, `asset/font/hexga_font.png`, described by a data file,
//! `asset/font/hexga_font.ron` (see [`BitmapFontFile`]).
//!
//! - The image is a grid of 16 x 16 cells of 20 x 20 pixels: the chars of the codes 0 to 255, in order (ascii, then latin-1).
//! - The space is never drawn. Its first pixel (pink) is the invisible color: a pink pixel isn't drawn, but counts in the
//!   width of its char. The pink pixels of the space give its width, and its lowest pink         DrawText::new(every_char.as_str(),  the baseline.
//! - A texture font is a pixel font ([`FontSettings::pixel`]): drawn at a whole number of times its size, on whole pixels.
//!
//! On the right, the image itself. Below, how far each char moves the pen (from its last pixel, pink ones included).
//!
//! Run with `cargo run -p hexga_engine --example texture_font`
use hexga_engine::prelude::*;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`. The aspect ratio is kept, so the pixels of the font
/// stay square.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let font = Font::load("experimental/hexga_engine/asset/font/hexga_font.ron").expect("failed to read the texture font");
    let atlas = Texture::load("experimental/hexga_engine/asset/font/hexga_font.png").expect("failed to read the image of the font");
    // Every char of the font, 24 by line: the printable ones of ascii, then of latin-1.
    let mut every_char = String::new();
    for (index, c) in (' '..='~').chain('\u{a0}'..='ÿ').enumerate() {
        if index > 0 && index % 24 == 0 {
            every_char.push('\n');
        }
        every_char.push(c);
    }
    let left = WORLD.pos.x + 0.08;
    let mut time: float = 0.;

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();
        Draw.clear_target(Color::rgb(0.08, 0.09, 0.12));
        let _focus = Draw.focus(WORLD);
        Draw.push_font(font.clone_handle());

        DrawText::new("Texture font", vec2(left, 0.8), 0.14).with_color(Color::YELLOW).draw();
        DrawText::new("Ça va ? Où est l'été ?\n¿Dónde está? Größe: 2×3 = 6 ¡Olé!", vec2(left, 0.6), 0.07).draw();

        DrawText::new(every_char.as_str(), vec2(left, 0.3), 0.06).with_color(Color::CYAN).draw();

        // How far each char moves the pen: one box out of two.
        let sample = "Hi! Wide  space, tight.";
        let (pos, size) = (vec2(left, -0.75), font.draw_size_in(&Draw, 0.09));
        let metrics = font.font_metrics(size);
        for glyph in font.glyphs(sample.chars(), size) {
            let advance = Rect2::new(pos + glyph.pen - vec2(0., metrics.descent), vec2(glyph.metrics.advance, metrics.ascent + metrics.descent));
            let color = if glyph.index % 2 == 0 { Color::rgba(1., 0., 1., 0.25) } else { Color::rgba(0., 1., 1., 0.25) };
            advance.with_color(color).draw();
        }
        DrawText::new(sample, pos, size).draw();

        // A size that grows and shrinks: by steps, a whole number of times the size of the font.
        let size = 0.12 + (time * 1.5).sin() * 0.06;
        DrawText::new("Steps", vec2(-0.2, -0.75), size).with_color(Color::ORANGE).draw();

        Draw.pop_font();

        // The image of the font, its top right corner on a pixel: a whole number of times its size, on whole pixels.
        let image = atlas.size().to_float();
        let scale = float::max((Draw.viewport().rect.size.y * 0.75 / image.y).floor(), 1.);
        let corner = Draw.world_to_pixel(vec2(WORLD.pos.x + WORLD.size.x - 0.08, 0.9));
        let corner = vec2(corner.x.round(), corner.y.round());
        let min = Draw.pixel_to_world(corner + vec2(-image.x, image.y) * scale);
        let max = Draw.pixel_to_world(corner);
        Draw.set_sampler(Sampler::NEAREST);
        Rect2::new(min, max - min).with_texture(&atlas).draw();
        Draw.set_sampler(None);
    }
}
