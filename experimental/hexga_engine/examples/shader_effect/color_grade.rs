//! [`ColorGrade`]: the brightness, the contrast, the gamma, sepia and the temperature of a scene.
//!
//! The scene is drawn once on a [`RenderTarget`], then its texture six times. From the top left: as it is, the brightness, the
//! contrast, the gamma, sepia, and the temperature (from cold to warm), each one going back and forth.
//!
//! Run with `cargo run -p hexga_engine --example color_grade`.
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
    // A gray scale, from black to white.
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
    CurrentWindow.set_title("Color grade: as it is, brightness, contrast | gamma, sepia, temperature".to_string());

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(&rock, &guard, time);
        });

        let wave = (time * 0.8).sin();
        let grades = [
            ColorGrade::default(),
            ColorGrade { brightness: 0.3 * wave, ..___() },
            ColorGrade { contrast: 1. + 0.8 * wave, ..___() },
            ColorGrade { gamma: float::powf(2., wave), ..___() },
            ColorGrade { sepia: 0.5 + 0.5 * wave, ..___() },
            ColorGrade { temperature: wave, ..___() },
        ];

        let mut panels = Vec::new();
        for row in Draw.viewport().split_y(2.) {
            panels.extend(row.split_x(3.));
        }
        for (viewport, grade) in panels.into_iter().zip(grades) {
            let focused = Draw.focus_in(viewport, rect2(0., 0., 16., 9.));
            DrawQuad::new(focused.got, Color::rgb(0.02, 0.02, 0.03)).draw();
            let quad = DrawQuad::new(focused.expected.expand(-0.15), Color::WHITE).with_texture(Texture::from(&scene));
            let _effect = Draw.shader_scope(grade);
            quad.draw();
        }
    }
}
