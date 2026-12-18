//! [`Shockwave`]: a ring that bends the scene, like the wave of an explosion. Its radius grows, its strength fades.
//!
//! - Left click: a wave at the mouse. Without click, one starts at the center every 2.5 seconds.
//! - Hold Space: without the effect.
//!
//! Run with `cargo run -p hexga_engine --example shockwave`.
use hexga_engine::prelude::*;

/// A checkerboard and circles: the ring bends their lines.
fn draw_scene(guard: &Texture) {
    let world = rect2(0., 0., 16., 9.);
    let _focus = Draw.focus(world);
    for x in 0..32 {
        for y in 0..18 {
            let color = if (x + y) % 2 == 0 { Color::rgb(0.02, 0.05, 0.12) } else { Color::rgb(0.08, 0.12, 0.25) };
            DrawQuad::new(rect2(x as float / 2., y as float / 2., 0.5, 0.5), color).draw();
        }
    }
    for i in 1..6 {
        DrawOutline::new(Circle::new(vec2(8., 4.5), i as float * 1.5)).with_color(Color::rgb(0.6, 0.3, 0.)).with_thickness(0.08).draw();
    }
    let size = guard.size().to_float();
    DrawQuad::new(Rect2::new_centered(vec2(8., 4.5), vec2(4. * size.x / size.y, 4.)), Color::WHITE).with_texture(guard).draw();
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read the guard");
    let scene = RenderTarget::new(vec2i(960, 540));
    Draw.with_render_target(scene.clone_handle(), |pen| {
        pen.clear_target(Color::BLACK);
        draw_scene(&guard);
    });
    // Where and when the last wave started.
    let (mut center, mut start): (Vec2, float) = (vec2(0.5, 0.5), 0.);
    let mut clicked = false;

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::BLACK).draw();
        let rect = focused.expected;
        let mouse = (focused.pixel_to_world(Input.mouse_pos()) - rect.pos) / rect.size;
        if Input.is_pressed(MouseButton::Left) {
            (center, start, clicked) = (vec2(mouse.x, 1. - mouse.y), time, true);
        } else if !clicked && time - start > 2.5 {
            (center, start) = (vec2(0.5, 0.5), time);
        }

        let age = time - start;
        let wave = Shockwave { center, radius: age * 0.8, width: 0.08 + age * 0.06, strength: 0.06 * (1. - age / 1.5).max(0.) };
        let wave = if Input.is_down(KeyCode::Space) { Shockwave::default() } else { wave };
        DrawWith::new(wave, DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&scene))).draw();
        CurrentWindow.set_title(format!("Shockwave: radius {:.2}, strength {:.3} | click: a wave, Space: without", wave.radius, wave.strength));
    }
}
