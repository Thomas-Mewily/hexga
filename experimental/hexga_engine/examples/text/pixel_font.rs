//! Draws text with the pixel font of Hexga (`hexga-pixel.ttf`, the default [`Font`]), and the font stack.
//!
//! - [`DrawText`] draws a text with the current color and font (or its own font).
//! - The font is a stack, like the color: `Draw.push_font(font)` ... `Draw.pop_font()`.
//! - [`GetFontMetricsExt::measure_text`] gives the size of a text (to center it, or draw a box around it), and
//!   [`GetFontMetricsExt::glyphs`] places each char (lines, kerning).
//!
//! Run with `cargo run -p hexga_engine --example pixel_font`
use hexga_engine::prelude::*;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`. The aspect ratio is kept, so the pixels of the font
/// stay square.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);

/// The outline of `rect`, with lines of `thickness`.
fn draw_box(rect: Rect2, thickness: float, color: Color) {
    let (min, max) = (rect.pos, rect.pos + rect.size);
    let corners = [min, vec2(max.x, min.y), max, vec2(min.x, max.y)];
    for i in 0..4 {
        DrawLine::new(corners[i], corners[(i + 1) % 4]).with_thickness(thickness).with(color).draw();
    }
}

#[hexga_engine::main]
async fn main() {
    let pixel = Font::hexga_pixel();
    // The same font, smoothed: rasterized at the size it has on the screen (a texture for each size used), read with a linear
    // sampler, at any size (the pixel font is drawn at a whole number of times its size, on whole pixels).
    let smooth = pixel.with_settings(FontSettings::SMOOTH.with_sampler(Some(Sampler::LINEAR)));
    let left = WORLD.pos.x + 0.1;
    let mut time: float = 0.0;

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();
        Draw.clear_target(Color::BLACK);
        let _focus = Draw.focus(WORLD);

        // A title, centered with `measure_text`, in a box.
        let title = "Hexga pixel font";
        // A pixel font is drawn at a whole number of times its size: measured at the size it is drawn at.
        let size = pixel.draw_size_in(&Draw, 0.16);
        let measure = pixel.measure_text(title.chars(), size);
        let metrics = pixel.font_metrics(size);
        let pos = vec2(-measure.size.x / 2., 0.65);
        Draw.text(DrawText::new(title, pos, size));
        let margin = 0.03;
        let line = Rect2::new(vec2(pos.x, pos.y - metrics.descent), vec2(measure.size.x, metrics.ascent + metrics.descent));
        draw_box(Rect2::new(line.pos - Vec2::splat(margin), line.size + Vec2::splat(margin * 2.)), 0.008, Color::MAGENTA);

        // Several lines with the current color: `\n` goes to the next line.
        Draw.push_color(Color::CYAN);
        Draw.text(DrawText::new("The quick brown fox\njumps over the lazy dog.\n0123456789 !?:;,.-+*/()[]{}<>='\"#&%$@", vec2(left, 0.35), 0.08));
        Draw.pop_color();

        // The font stack: the smooth font for the texts drawn until it is popped.
        Draw.push_font(smooth.clone_handle());
        DrawText::new("Smooth: the same font, linear sampler", vec2(left, -0.05), 0.07).with_color(Color::YELLOW).draw();
        Draw.pop_font();
        DrawText::new("Sharp: back to the pixel font", vec2(left, -0.15), 0.07).with_color(Color::YELLOW).draw();

        // Several sizes of the smooth font: each one rasterized at its size on the screen.
        let mut x = 0.25;
        for size in [0.03, 0.05, 0.08, 0.12, 0.18] {
            DrawText::new("Aa", vec2(x, -0.15), size).with_font(smooth.clone_handle()).with_color(Color::GREEN).draw();
            x += smooth.measure_text("Aa".chars(), size).size.x + 0.03;
        }

        // The ink bounds of each char, from `GlyphMeasure::bounds`: drawn over the text, they are on its edges.
        let sample = "Ink bounds: Agjy!";
        let pos = vec2(left, -0.4);
        let size = pixel.draw_size_in(&Draw, 0.1);
        DrawText::new(sample, pos, size).with_color(Color::ORANGE).draw();
        for glyph in pixel.glyphs(sample.chars(), size) {
            let bounds = glyph.bounds();
            if bounds.size != Vec2::ZERO {
                draw_box(Rect2::new(pos + bounds.pos, bounds.size), 0.003, Color::rgba(1., 1., 1., 0.35));
            }
        }

        // A wave: each char goes up and down with its own color, the size grows and shrinks.
        let wave = "Wave!";
        let size = pixel.draw_size_in(&Draw, 0.12 + (time * 2.).sin() * 0.03);
        let width = pixel.measure_text(wave.chars(), size).size.x;
        let pos = vec2(-width / 2., -0.8);
        for glyph in pixel.glyphs(wave.chars(), size) {
            let offset = vec2(0., (time * 5. + glyph.index as float).sin() * 0.03);
            let hue = (glyph.index as float / 5. + time * 0.2).fract();
            DrawText::new(glyph.char.to_char_str(), pos + glyph.pen + offset, size).with_color(hsla(hue, 1., 0.5, 1.).to_rgba()).draw();
        }
    }
}
