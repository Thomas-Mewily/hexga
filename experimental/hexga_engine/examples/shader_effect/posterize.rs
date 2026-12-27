//! [`Posterize`]: fewer colors, each channel has only a few values, like an old poster.
//!
//! - The mouse from left to right: from 2 to 16 levels.
//! - Hold Space: without the effect.
//!
//! Run with `cargo run -p hexga_engine --example posterize`.
use hexga_engine::prelude::*;

/// Smooth gradients: they become flat areas.
fn draw_scene(rock: &Texture, guard: &Texture, time: float) {
    let world = Rect2::ASPECT_16_9;
    let _focus = Draw.focus(world);
    Draw.quad().rect(world).texture(rock);
    for i in 0..64 {
        let t = i as float / 63.;
        Draw.quad().rect(rect2(i as float / 4., 0., 0.26, 1.2)).color(hsla(t, 1., 0.5, 1.).to_rgba());
        Draw.quad().rect(rect2(i as float / 4., 7.8, 0.26, 1.2)).color(Color::rgb(t * t, t * t, t * t));
    }
    for i in 0..24 {
        let t = i as float / 23.;
        Draw.circle().center(vec2(3.5, 4.5) + vec2(-0.6, 0.6) * t).radius(2. * (1. - t * 0.85)).color(Color::rgb(0.1, 0.3, 0.8).lerp(Color::rgb(0.8, 0.9, 1.), t));
    }
    let size = guard.size().to_float();
    Draw.quad().rect(Rect2::new_centered(vec2(10. + (time * 0.5).sin(), 4.5), vec2(5. * size.x / size.y, 5.))).texture(guard);
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let rock = Texture::load("experimental/hexga_engine/asset/rock").expect("failed to read the rock");
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read the guard");
    let scene = RenderTarget::new(vec2i(960, 540));

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(&rock, &guard, time);
        });

        let focused = Draw.focus(Rect2::ASPECT_16_9);
        Draw.quad().rect(focused.got).color(Color::BLACK);
        let rect = focused.expected;
        let mouse = (focused.pixel_to_world(Input.mouse_pos()) - rect.pos) / rect.size;
        let levels = if Input.is_mouse_inside() { (2. + mouse.x.clamp(0., 1.) * 14.).round() } else { 4. };

        let posterize = match Input.is_down(KeyCode::Space) {
            true => Posterize::default(),
            false => Posterize { levels },
        };
        Draw.set_effects(posterize);
        Draw.quad().rect(rect).texture(Texture::from(&scene));
        CurrentWindow.set_title(format!("Posterize: {levels} levels | mouse x: levels, Space: without"));
    }
}
