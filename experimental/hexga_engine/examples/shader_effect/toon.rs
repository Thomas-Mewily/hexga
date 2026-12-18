//! [`Toon`]: like a cartoon, with flat areas of light and dark lines on the edges.
//!
//! - The mouse from left to right: from 2 to 8 levels of light. From bottom to top: from many lines to fewer.
//! - Left click: with or without lines.
//! - Hold Space: without the effect.
//!
//! Run with `cargo run -p hexga_engine --example toon`.
use hexga_engine::prelude::*;

/// A ball lit from the top left: many circles, brighter toward the light.
fn draw_ball(center: Vec2, radius: float, dark: Color, light: Color) {
    for i in 0..32 {
        let t = i as float / 31.;
        DrawCircle::new(center + vec2(-0.4, 0.4) * radius * t, radius * (1. - t * 0.9), dark.lerp(light, t)).draw();
    }
}

fn draw_scene(rock: &Texture, guard: &Texture, time: float) {
    let world = rect2(0., 0., 16., 9.);
    let _focus = Draw.focus(world);
    for i in 0..32 {
        let t = i as float / 31.;
        DrawQuad::new(rect2(0., i as float * 9. / 32., 16., 9. / 32. + 0.01), Color::rgb(0.6, 0.8, 1.).lerp(Color::rgb(0.1, 0.3, 0.8), t)).draw();
    }
    DrawQuad::new(rect2(0., 0., 16., 2.), Color::WHITE).with_texture(rock).draw();
    draw_ball(vec2(3., 4. + (time * 2.).sin().abs() * 1.5), 1.5, Color::rgb(0.2, 0., 0.), Color::rgb(1., 0.4, 0.3));
    draw_ball(vec2(13., 4.), 2., Color::rgb(0., 0.1, 0.), Color::rgb(0.5, 1., 0.4));
    let size = guard.size().to_float();
    DrawQuad::new(Rect2::new_centered(vec2(8., 4.2), vec2(4.5 * size.x / size.y, 4.5)), Color::WHITE).with_texture(guard).draw();
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let rock = Texture::load("experimental/hexga_engine/asset/rock").expect("failed to read the rock");
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read the guard");
    let scene = RenderTarget::new(vec2i(960, 540));
    let mut lines = true;

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(&rock, &guard, time);
        });
        lines ^= Input.is_pressed(MouseButton::Left);

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::BLACK).draw();
        let rect = focused.expected;
        let mouse = ((focused.pixel_to_world(Input.mouse_pos()) - rect.pos) / rect.size).map(|value| value.clamp(0., 1.));
        let (bands, edge) = if Input.is_mouse_inside() { ((2. + mouse.x * 6.).round(), 0.05 + mouse.y * 0.4) } else { (3., 0.15) };

        let toon = match Input.is_down(KeyCode::Space) {
            true => Toon::default(),
            false => Toon { bands, edge: if lines { edge } else { 0. }, edge_width: 1.5, ..___() },
        };
        Draw.set_effects(toon);
        DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&scene)).draw();
        CurrentWindow.set_title(format!("Toon: {bands} levels, lines from {edge:.2} | mouse x: levels, y: lines, click: lines, Space: without"));
    }
}
