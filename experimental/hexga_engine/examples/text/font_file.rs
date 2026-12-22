//! A font read from a file: `asset/font/hexga_pixel.ttf` (`Font::load`, any `.ttf` or `.otf`, `.woff` and `.woff2` with the
//! `font_woff2` feature), drawn in 3 ways from the same file.
//!
//! - Smooth ([`FontSettings::SMOOTH`]): rasterized at the size of the text on the screen, read with a linear sampler.
//! - Pixel ([`FontSettings::pixel`]): rasterized once, one texel for each of its pixels, drawn at a whole number of times its
//!   size on whole pixels: sharp, but only at some sizes (the sizes jump).
//! - Signed distance field ([`FontRender::Sdf`], with the `font_sdf` feature): one texture for each char, sharp at any size.
//!
//! Each column is a waterfall: the same text bigger and bigger. The sizes grow with the mouse (up: bigger).
//!
//! Run with `cargo run -p hexga_engine --example font_file` (and `--features font_sdf`)
use hexga_engine::prelude::*;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);
/// How many lines each waterfall has.
const LINES: usize = 7;
const TEXT: &str = "Hexga 0123";

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let file = Font::load("experimental/hexga_engine/asset/font/hexga_pixel.ttf").expect("failed to read the font");
    let smooth = file.with_settings(FontSettings::SMOOTH.with_sampler(Some(Sampler::LINEAR)));
    // The pixel font of Hexga has lines of 17 pixels: one texel for each of its pixels.
    let pixel = file.with_settings(FontSettings::pixel(17));
    #[cfg(feature = "font_sdf")]
    let sdf = Some(file.with_settings(FontSettings::SMOOTH.with_render(FontRender::Sdf)));
    #[cfg(not(feature = "font_sdf"))]
    let sdf: Option<Font> = None;

    loop {
        AppLoop.next_frame().await;
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);
        let grow = ((Input.mouse_pos_world().y + 1.) / 2.).clamp(0., 1.) * 1.5 + 0.5;

        let columns = [("smooth", Some(&smooth)), ("pixel", Some(&pixel)), ("signed distance field", sdf.as_ref())];
        for (column, (name, font)) in columns.into_iter().enumerate() {
            let x = WORLD.pos.x + 0.08 + column as float * WORLD.size.x / 3.;
            DrawText::new(name, vec2(x, 0.88), 0.06).with_color(Color::GRAY).draw();
            let Some(font) = font else {
                DrawText::new("run with --features font_sdf", vec2(x, 0.7), 0.045).with_color(Color::rgb(0.8, 0.4, 0.4)).draw();
                continue;
            };
            let mut y = 0.75;
            for line in 0..LINES {
                let size = 0.025 * grow * (1.35 as float).powi(line as i32);
                let size = font.draw_size_in(&Draw, size);
                let metrics = font.font_metrics(size);
                y -= metrics.ascent;
                // Inside its column, above the bottom line.
                if y - metrics.descent < -0.8 || font.measure_text(TEXT.chars(), size).size.x > WORLD.size.x / 3. - 0.12 {
                    break;
                }
                DrawText::new(TEXT, vec2(x, y), size).with_font(font.clone_handle()).with_color(Color::WHITE).draw();
                y -= metrics.descent + metrics.line_gap;
            }
        }
        DrawText::new("read from asset/font/hexga_pixel.ttf / move the mouse up and down", vec2(WORLD.pos.x + 0.08, -0.93), 0.04).with_color(Color::GRAY).draw();
    }
}
