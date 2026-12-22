//! A font drawn from multi-channel signed distance fields ([`FontRender::Sdf`], needs the `font_sdf` feature).
//!
//! - Each char has one texture, whatever the size of the text: the distance to its edges, read by a shader. It stays sharp
//!   at any size, its corners too (even the ones of a pixel font), turned or not.
//! - Above, the pixel font of Hexga drawn from its signed distance fields. Below, the same font rasterized at the size of
//!   the text on the screen ([`FontSettings::SMOOTH`]): sharp too, but it makes a texture for each size, and stretches the
//!   closest one while a size isn't made yet (zoom quickly to see it).
//! - The size follows the mouse: big on the left, small on the right.
//!
//! Run with `cargo run -p hexga_engine --example sdf_font --features font_sdf`
use hexga_engine::prelude::*;

/// The size of the texts with the mouse on the left of the window.
const BIGGEST: float = 1.5;
/// The size of the texts with the mouse on the right of the window.
const SMALLEST: float = 0.02;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`. The aspect ratio is kept, so the chars aren't stretched.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);

#[hexga_engine::main]
async fn main() {
    let raster = Font::hexga_pixel().with_settings(FontSettings::SMOOTH.with_sampler(Some(Sampler::LINEAR)));
    let sdf = Font::hexga_pixel().with_settings(FontSettings::SMOOTH.with_render(FontRender::Sdf));
    let mut time: float = 0.;

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();
        Draw.clear_target(Color::rgb(0.05, 0.05, 0.08));
        let _focus = Draw.focus(WORLD);

        let t = ((Input.mouse_pos_world().x - WORLD.pos.x) / WORLD.size.x).clamp(0., 1.);
        let size = BIGGEST.ln().lerp(SMALLEST.ln(), t).exp();
        let text = "Signed distance field";
        for (font, y, color) in [(&sdf, 0.35, Color::CYAN), (&raster, -0.35, Color::YELLOW)] {
            let width = font.measure_text(text.chars(), size).size.x;
            let metrics = font.font_metrics(size);
            DrawText::new(text, vec2(-width / 2., y + (metrics.descent - metrics.ascent) / 2.), size).with_font(font.clone_handle()).with_color(color).draw();
        }

        // Turned around the middle of the window.
        let local: Mat4 = Mat4::from_rotation_z((time * 0.1).turn()) * Mat4::from_scale(vec4(1. + 0.5 * (time * 0.7).sin(), 1. + 0.5 * (time * 0.7).sin(), 1., 1.));
        Draw.push_mul(local);
        let width = sdf.measure_text("Turning".chars(), 0.1).size.x;
        DrawText::new("Turning", vec2(-width / 2., -0.03), 0.1).with_font(sdf.clone_handle()).with_color(Color::MAGENTA).draw();
        Draw.pop_matrix();

        DrawText::new(format!("size: {size:.3}  (move the mouse left and right)\nabove: signed distance field, below: rasterized"), vec2(WORLD.pos.x + 0.08, -0.85), 0.05).with_color(Color::GRAY).draw();
    }
}
