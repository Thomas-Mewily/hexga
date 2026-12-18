//! [`Wobble`]: the scene waves, like seen under water. It uses `time()`, given to every shader.
//!
//! - Move the mouse left to right for 0 to 4 pixels of amplitude, bottom to top for the wave exponent (rounder to sharper peaks).
//! - Scroll: the number of waves.
//! - Hold Space: without the effect.
//!
//! Run with `cargo run -p hexga_engine --example wobble`.
use hexga_engine::prelude::*;

/// Under water: a blue gradient, sand, rocks, the guard and bubbles.
fn draw_scene(guard: &Texture, time: float) {
    let world = rect2(0., 0., 16., 9.);
    let _focus = Draw.focus(world);
    for i in 0..32 {
        let t = i as float / 31.;
        DrawQuad::new(rect2(0., i as float * 9. / 32., 16., 9. / 32. + 0.01), Color::rgb(0.01, 0.05, 0.1).lerp(Color::rgb(0.1, 0.4, 0.6), t)).draw();
    }
    DrawEllipse::new(vec2(8., 0.), vec2(10., 1.5), Color::rgb(0.5, 0.42, 0.25)).draw();
    for (x, radius) in [(2., 1.), (13.5, 1.4), (11., 0.6)] {
        DrawCircle::new(vec2(x, 1.), radius, Color::rgb(0.15, 0.17, 0.2)).draw();
    }
    let size = guard.size().to_float();
    DrawQuad::new(Rect2::new_centered(vec2(7., 3.8), vec2(4. * size.x / size.y, 4.)), Color::WHITE).with_texture(guard).draw();
    for i in 0..12 {
        let x = 1. + (i * 37 % 14) as float + (time + i as float).sin() * 0.2;
        let y = (time * 0.8 + i as float * 0.75) % 9.;
        DrawOutline::new(Circle::new(vec2(x, y), 0.1 + (i % 3) as float * 0.05)).with_color(Color::rgb(0.7, 0.9, 1.)).with_thickness(0.03).draw();
    }
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read the guard");
    let scene = RenderTarget::new(vec2i(960, 540));
    let mut frequency = 4.;

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(&guard, time);
        });
        frequency = (frequency + Input.mouse_wheel().y * 0.5).clamp(0., 48.);

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::BLACK).draw();
        let rect = focused.expected;
        let mouse = Input.mouse_pos();
        let window = CurrentWindow.size();
        let width = std::cmp::max(window.x, 1) as float;
        let height = std::cmp::max(window.y, 1) as float;
        let amplitude_pixels = if Input.is_mouse_inside() { remap(mouse.x, 0. .. width, 0. .. 16.) } else { 2. };
        // Wobble takes an amplitude in UV; scale the desired pixel movement to the current window.
        let amplitude = amplitude_pixels / height;
        let exponent = if Input.is_mouse_inside() { remap(mouse.y, 0. .. height, 2. .. 0.0) } else { 2. };

        let wobble = match Input.is_down(KeyCode::Space) {
            true => Wobble::default(),
            false => Wobble { amplitude, frequency, exponent, ..___() },
        };
        Draw.set_effects(wobble);
        DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&scene)).draw();
        CurrentWindow.set_title(format!("Wobble: amplitude {amplitude_pixels:.1} px, {frequency} waves, exponent {exponent:.2} | mouse x: amplitude, mouse y: exponent, scroll: waves, Space: without"));
    }
}
