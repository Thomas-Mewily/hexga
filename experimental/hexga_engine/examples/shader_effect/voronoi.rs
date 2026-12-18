//! [`Voronoi`]: cells around points that move. Each one has the color of the scene at its point (a stained glass), or a random one.
//!
//! - The mouse from left to right: from the colors of the scene to random ones.
//! - Scroll: the number of cells.
//! - Left click: with or without borders.
//! - Hold Space: without the effect.
//!
//! Run with `cargo run -p hexga_engine --example voronoi`.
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
    let size = guard.size().to_float();
    DrawQuad::new(Rect2::new_centered(vec2(8., 4.5), vec2(4. * size.x / size.y, 4.)), Color::WHITE).with_texture(guard).draw();
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let rock = Texture::load("experimental/hexga_engine/asset/rock").expect("failed to read the rock");
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read the guard");
    let scene = RenderTarget::new(vec2i(960, 540));
    let (mut scale, mut border): (float, bool) = (16., true);

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(&rock, &guard, time);
        });
        scale = (scale * (1. + Input.mouse_wheel().y * 0.1)).clamp(3., 60.);
        border ^= Input.is_pressed(MouseButton::Left);

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::BLACK).draw();
        let rect = focused.expected;
        let mouse = (focused.pixel_to_world(Input.mouse_pos()) - rect.pos) / rect.size;
        let random_color = if Input.is_mouse_inside() { mouse.x.clamp(0., 1.) } else { 0. };

        let voronoi = match Input.is_down(KeyCode::Space) {
            true => Voronoi::default(),
            false => Voronoi { scale, border: if border { 0.06 } else { 0. }, random_color, strength: 1., ..___() },
        };
        Draw.set_effects(voronoi);
        DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&scene)).draw();
        CurrentWindow.set_title(format!(
            "Voronoi: {scale:.0} cells high, random colors {random_color:.2} | mouse x: random colors, scroll: cells, click: borders, Space: without"
        ));
    }
}
