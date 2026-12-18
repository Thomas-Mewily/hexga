//! [`Halftone`]: dots on a paper, bigger where the scene is darker, like a printed comic.
//!
//! - The mouse from left to right: from small dots to big ones.
//! - Scroll: turns the grid of the dots.
//! - Left click: colored dots, or black ink.
//! - Hold Space: without the effect.
//!
//! Run with `cargo run -p hexga_engine --example halftone`.
use hexga_engine::prelude::*;

fn draw_scene(rock: &Texture, guard: &Texture, time: float) {
    let world = rect2(0., 0., 16., 9.);
    let _focus = Draw.focus(world);
    DrawQuad::new(world, Color::WHITE).with_texture(rock).draw();
    for i in 0..12 {
        let turn = i as float / 12.;
        let pos = vec2(8., 4.5) + (turn + time * 0.05).turn().to_vec2(3.2);
        DrawCircle::new(pos, 0.6, hsla(turn, 1., 0.5, 1.).to_rgba_of::<float>()).draw();
    }
    for i in 0..64 {
        let t = i as float / 63.;
        DrawQuad::new(rect2(i as float / 4., 0., 0.26, 1.), Color::rgb(t * t, t * t, t * t)).draw();
    }
    let size = guard.size().to_float();
    DrawQuad::new(Rect2::new_centered(vec2(8., 4.8), vec2(4. * size.x / size.y, 4.)), Color::WHITE).with_texture(guard).draw();
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let rock = Texture::load("experimental/hexga_engine/asset/rock").expect("failed to read the rock");
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read the guard");
    let scene = RenderTarget::new(vec2i(960, 540));
    let (mut degree, mut black): (float, bool) = (45., false);

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(&rock, &guard, time);
        });
        degree += Input.mouse_wheel().y * 5.;
        black ^= Input.is_pressed(MouseButton::Left);

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::BLACK).draw();
        let rect = focused.expected;
        let mouse = (focused.pixel_to_world(Input.mouse_pos()) - rect.pos) / rect.size;
        let size = if Input.is_mouse_inside() { 4. + mouse.x.clamp(0., 1.) * 20. } else { 8. };

        // A transparent ink: the dots have the color of the scene.
        let ink = if black { Color::rgb(0.01, 0.01, 0.02) } else { Color::rgba(0., 0., 0., 0.) };
        let halftone = match Input.is_down(KeyCode::Space) {
            true => Halftone::default(),
            false => Halftone { size, angle: degree.degree(), paper: Color::rgb(0.95, 0.92, 0.85), ink, strength: 1. },
        };
        Draw.set_effects(halftone);
        DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&scene)).draw();
        CurrentWindow.set_title(format!("Halftone: dots of {size:.0} pixels at {degree:.0}° | mouse x: size, scroll: angle, click: ink, Space: without"));
    }
}
