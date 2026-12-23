//! The size of a text follows the mouse: super big on the left, super small on the right.
//!
//! - The size goes from big to small on a log scale: every step of the mouse divides it by the same amount, so the small
//!   sizes get as much room as the big ones.
//! - Above, the font is smooth ([`FontSettings::SMOOTH`]): rasterized at the size it has on the screen, sharp at any size.
//!   While a size isn't made yet, the closest one is stretched (see [`FontSettings::auto_raster_delay`]).
//!   Up doubles and Down halves the biggest size it is rasterized at ([`Draw::max_raster_size`]): a text up to twice as big
//!   stretches the chars made at this size (a new char is made faster), a bigger one is rasterized at its size.
//! - Below, the same font as a pixel font ([`FontSettings::pixel`], the default font): drawn at a whole number of times its
//!   size, on whole pixels. Its size goes by steps, each pixel of the font stays a square of whole pixels.
//!
//! Run with `cargo run -p hexga_engine --example font_size`
use hexga_engine::prelude::*;

/// The size of the text with the mouse on the left of the window.
const BIGGEST: float = 3.;
/// The size of the text with the mouse on the right of the window.
const SMALLEST: float = 0.005;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`. The aspect ratio is kept, so the chars aren't stretched.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);

#[hexga_engine::main]
async fn main() {
    let pixel = Font::hexga_pixel();
    let smooth = pixel.with_settings(FontSettings::SMOOTH.with_sampler(Some(Sampler::LINEAR)));

    loop {
        AppLoop.next_frame().await;
        if Input.is_pressed(KeyCode::Up) {
            let max = Draw.max_raster_size();
            Draw.set_max_raster_size(max * 2);
        }
        if Input.is_pressed(KeyCode::Down) {
            let max = Draw.max_raster_size();
            Draw.set_max_raster_size(max / 2);
        }
        Draw.clear_target(Color::BLACK);
        let _focus = Draw.focus(WORLD);

        // From 0 on the left of the window to 1 on the right.
        let t = ((Input.mouse_pos_world().x - WORLD.pos.x) / WORLD.size.x).clamp(0., 1.);
        let size = BIGGEST.ln().lerp(SMALLEST.ln(), t).exp();

        // Centered, one above the middle of the window, the other below.
        let text = "Hello Hexga {1+2=3} !";
        for (font, y, color) in [(&smooth, 0.5, Color::CYAN), (&pixel, -0.5, Color::YELLOW)] {
            // The pixel font is drawn at a whole number of times its size: measured at the size it is drawn at.
            let size = font.draw_size_in(&Draw, size);
            let measure = font.measure_text(text.chars(), size);
            let metrics = font.font_metrics(size);
            let pos = vec2(-measure.size.x / 2., y + (metrics.descent - metrics.ascent) / 2.);
            DrawText::new(text, pos, size).with_font(font.clone_handle()).with_color(color).draw();
        }

        // The font sizes made for a char of the smooth text, the biggest one last.
        let made = smooth.font_sizes('H');
        let biggest = made.last().copied().unwrap_or_default();
        DrawText::new(format!("size: {size:.4}  (move the mouse left and right)   max raster: {} px (up / down)   biggest made: {biggest} px", Draw.max_raster_size()), vec2(WORLD.pos.x + 0.08, -0.92), 0.05).with_color(Color::GRAY).draw();
    }
}
