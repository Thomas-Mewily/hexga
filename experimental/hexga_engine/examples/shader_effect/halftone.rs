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
    let world = Rect2::ASPECT_16_9;
    let _focus = Draw.focus(world);
    Draw.quad().rect(world).texture(rock);
    for i in 0..12 {
        let turn = i as float / 12.;
        let pos = vec2(8., 4.5) + (turn + time * 0.05).turn().to_vec2(3.2);
        Draw.circle().center(pos).radius(0.6).color(hsla(turn, 1., 0.5, 1.).to_rgba());
    }
    for i in 0..64 {
        let t = i as float / 63.;
        Draw.quad().rect(rect2(i as float / 4., 0., 0.26, 1.)).color(Color::rgb(t * t, t * t, t * t));
    }
    let size = guard.size().to_float();
    Draw.quad().rect(Rect2::new_centered(vec2(8., 4.8), vec2(4. * size.x / size.y, 4.))).texture(guard);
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
        degree += Input.mouse_wheel().y * 0.25 * 5.;
        black ^= Input.is_pressed(MouseButton::Left);

        let focused = Draw.focus(Rect2::ASPECT_16_9);
        Draw.quad().rect(focused.got).color(Color::BLACK);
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
        Draw.quad().rect(rect).texture(Texture::from(&scene));
        CurrentWindow.set_title(format!("Halftone: dots of {size:.0} pixels at {degree:.0}° | mouse x: size, scroll: angle, click: ink, Space: without"));
    }
}
