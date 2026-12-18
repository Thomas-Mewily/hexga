//! [`GradientMap`]: a scene colored by its brightness, with a gradient of 2 colors (a duotone) or 3 (a tritone).
//!
//! The scene is drawn once on a [`RenderTarget`], then its texture four times. From the top left: a night vision, a duotone
//! (blue and orange), a tritone (purple, pink and yellow), and a thermal camera.
//! - Hold Space: without the effect.
//!
//! Run with `cargo run -p hexga_engine --example gradient_map`.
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
    for i in 0..8 {
        let gray = (i as float / 7.).powi(2);
        DrawQuad::new(rect2(4. + i as float, 0.3, 1., 0.8), Color::rgb(gray, gray, gray)).draw();
    }
    let size = guard.size().to_float();
    DrawQuad::new(Rect2::new_centered(vec2(8., 4.8), vec2(3.5 * size.x / size.y, 3.5)), Color::WHITE).with_texture(guard).draw();
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let rock = Texture::load("experimental/hexga_engine/asset/rock").expect("failed to read the rock");
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read the guard");
    let scene = RenderTarget::new(vec2i(960, 540));
    CurrentWindow.set_title("Gradient map: night vision, duotone | tritone, thermal | Space: without".to_string());
    // A transparent middle: the middle of the dark and the light colors.
    let none = Color::rgba(0., 0., 0., 0.);
    let maps = [
        GradientMap { dark: Color::rgb(0., 0.01, 0.), middle: none, light: Color::rgb(0.5, 1., 0.4), strength: 1. },
        GradientMap { dark: Color::rgb(0.02, 0.01, 0.2), middle: none, light: Color::rgb(1., 0.5, 0.1), strength: 1. },
        GradientMap { dark: Color::rgb(0.03, 0., 0.08), middle: Color::rgb(0.8, 0.1, 0.4), light: Color::rgb(1., 0.95, 0.5), strength: 1. },
        GradientMap { dark: Color::rgb(0., 0., 0.15), middle: Color::rgb(0.9, 0.05, 0.), light: Color::rgb(1., 1., 0.3), strength: 1. },
    ];

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(&rock, &guard, time);
        });

        let mut panels = Vec::new();
        for row in Draw.viewport().split_y(2.) {
            panels.extend(row.split_x(2.));
        }
        for (viewport, map) in panels.into_iter().zip(maps) {
            let focused = Draw.focus_in(viewport, rect2(0., 0., 16., 9.));
            DrawQuad::new(focused.got, Color::rgb(0.02, 0.02, 0.03)).draw();
            let map = if Input.is_down(KeyCode::Space) { GradientMap::default() } else { map };
            let quad = DrawQuad::new(focused.expected.expand(-0.15), Color::WHITE).with_texture(Texture::from(&scene));
            let _effect = Draw.shader_scope(map);
            quad.draw();
        }
    }
}
