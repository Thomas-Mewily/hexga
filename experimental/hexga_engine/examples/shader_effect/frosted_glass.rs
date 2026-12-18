//! [`FrostedGlass`]: a translucent panel over a scene, that blurs and distorts what is behind it.
//!
//! The scene is drawn on a [`RenderTarget`], then its texture as it is, then the part of it behind the panel, with the effect.
//! - The panel follows the mouse.
//! - Scroll: the blur.
//! - Left click: with or without the grains of the frost.
//!
//! Run with `cargo run -p hexga_engine --example frosted_glass`.
use hexga_engine::prelude::*;

fn draw_scene(rock: &Texture, guard: &Texture, time: float) {
    let world = rect2(0., 0., 16., 9.);
    let _focus = Draw.focus(world);
    DrawQuad::new(world, Color::WHITE).with_texture(rock).draw();
    for i in 0..12 {
        let turn = i as float / 12.;
        let pos = vec2(8., 4.5) + (turn + time * 0.05).turn().to_vec2(1.) * vec2(6., 3.2);
        DrawCircle::new(pos, 0.8, hsla(turn, 1., 0.5, 1.).to_rgba_of::<float>()).draw();
    }
    Draw.set_color(Color::WHITE).set_thickness(0.08);
    for i in 0..6 {
        let x = 1. + i as float * 2.8;
        Segment2::new(vec2(x, 0.5), vec2(x + 1.5, 8.5)).draw();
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
    let (mut blur, mut frost): (float, bool) = (10., true);

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(&rock, &guard, time);
        });
        blur = (blur + Input.mouse_wheel().y * 2.).clamp(0., 32.);
        frost ^= Input.is_pressed(MouseButton::Left);

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::BLACK).draw();
        let rect = focused.expected;
        DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&scene)).draw();

        // The panel, and the part of the scene behind it, in the uv of the scene: 0 at the top.
        let center = if Input.is_mouse_inside() { focused.pixel_to_world(Input.mouse_pos()) } else { vec2(8., 4.5) + (time * 0.1).turn().to_vec2(2.) };
        let panel = Rect2::new_centered(center, vec2(6., 4.));
        let uv = Rect2::new(
            vec2((panel.pos.x - rect.pos.x) / rect.size.x, 1. - (panel.pos.y + panel.size.y - rect.pos.y) / rect.size.y),
            panel.size / rect.size,
        );
        let glass = FrostedGlass { blur, distortion: if frost { 3. } else { 0. }, size: 2., tint: Color::rgba(0.8, 0.9, 1., 0.15) };
        Draw.shader_fn(glass, || DrawQuad::new(panel, Color::WHITE).with_texture(Texture::from(&scene)).with_uv(uv).draw());
        DrawOutline::new(panel).with_color(Color::rgba(1., 1., 1., 0.6)).with_thickness(0.04).draw();
        CurrentWindow.set_title(format!("Frosted glass: blur {blur} | mouse: the panel, scroll: blur, click: frost"));
    }
}
