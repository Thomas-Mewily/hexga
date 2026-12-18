//! [`Dither`]: fewer colors, mixed by a pattern of dots, like an old screen or a printer.
//!
//! - The mouse from left to right: from 2 to 8 levels.
//! - Scroll: the size of a dot.
//! - Left click: in colors, or in gray levels (black and white with 2 levels).
//! - Hold Space: without the effect.
//!
//! Run with `cargo run -p hexga_engine --example dither`.
use hexga_engine::prelude::*;

/// Smooth gradients: they become patterns of dots.
fn draw_scene(rock: &Texture, guard: &Texture, time: float) {
    let world = rect2(0., 0., 16., 9.);
    let _focus = Draw.focus(world);
    DrawQuad::new(world, Color::WHITE).with_texture(rock).draw();
    for i in 0..64 {
        let t = i as float / 63.;
        DrawQuad::new(rect2(i as float / 4., 0., 0.26, 1.2), hsla(t, 1., 0.5, 1.).to_rgba_of::<float>()).draw();
        DrawQuad::new(rect2(i as float / 4., 7.8, 0.26, 1.2), Color::rgb(t * t, t * t, t * t)).draw();
    }
    for i in 0..24 {
        let t = i as float / 23.;
        DrawCircle::new(vec2(3.5, 4.5) + vec2(-0.6, 0.6) * t, 2. * (1. - t * 0.85), Color::rgb(0.6, 0.1, 0.2).lerp(Color::rgb(1., 0.9, 0.7), t)).draw();
    }
    let size = guard.size().to_float();
    DrawQuad::new(Rect2::new_centered(vec2(10. + (time * 0.5).sin(), 4.5), vec2(5. * size.x / size.y, 5.)), Color::WHITE).with_texture(guard).draw();
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let rock = Texture::load("experimental/hexga_engine/asset/rock").expect("failed to read the rock");
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read the guard");
    let scene = RenderTarget::new(vec2i(960, 540));
    let (mut size, mut gray) = (2., false);

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(&rock, &guard, time);
        });
        size = (size + Input.mouse_wheel().y).clamp(1., 8.);
        gray ^= Input.is_pressed(MouseButton::Left);

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::BLACK).draw();
        let rect = focused.expected;
        let mouse = (focused.pixel_to_world(Input.mouse_pos()) - rect.pos) / rect.size;
        let levels = if Input.is_mouse_inside() { (2. + mouse.x.clamp(0., 1.) * 6.).round() } else { 2. };

        let dither = match Input.is_down(KeyCode::Space) {
            true => Dither::default(),
            false => Dither { levels, size, gray: if gray { 1. } else { 0. } },
        };
        Draw.set_effects(dither);
        DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&scene)).draw();
        let colors = if gray { "gray" } else { "colors" };
        CurrentWindow.set_title(format!("Dither: {levels} levels, dots of {size}, {colors} | mouse x: levels, scroll: size, click: gray, Space: without"));
    }
}
