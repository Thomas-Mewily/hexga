//! [`EdgeDetect`]: lines on the edges of a scene, where its colors change.
//!
//! - The mouse from left to right: from many lines to only the strong edges.
//! - Left click: neon lines on black, colored lines on black, or a sketch (black lines on paper).
//! - Hold Space: without the effect.
//!
//! Run with `cargo run -p hexga_engine --example edge_detect`.
use hexga_engine::prelude::*;

/// Flat colors and sprites: a textured background (a rock...) has edges everywhere.
fn draw_scene(ferris: &Texture, guard: &Texture, time: float) {
    let world = rect2(0., 0., 16., 9.);
    let _focus = Draw.focus(world);
    for i in 0..16 {
        let t = i as float / 15.;
        DrawQuad::new(rect2(0., i as float * 9. / 16., 16., 9. / 16. + 0.01), Color::rgb(0.25, 0.3, 0.35).lerp(Color::rgb(0.3, 0.35, 0.45), t)).draw();
    }
    for i in 0..12 {
        let turn = i as float / 12.;
        let pos = vec2(8., 4.5) + (turn + time * 0.05).turn().to_vec2(3.2);
        DrawCircle::new(pos, 0.6, hsla(turn, 1., 0.5, 1.).to_rgba_of::<float>()).draw();
    }
    DrawTriangle::new(vec2(1., 1.), vec2(3.5, 1.), vec2(2.25, 3.), Color::rgb(0.9, 0.9, 0.2)).draw();
    let size = guard.size().to_float();
    DrawQuad::new(Rect2::new_centered(vec2(8., 4.5), vec2(4. * size.x / size.y, 4.)), Color::WHITE).with_texture(guard).draw();
    let size = ferris.size().to_float();
    DrawQuad::new(Rect2::new_centered(vec2(13.5, 1.5), vec2(3.5, 3.5 * size.y / size.x)), Color::WHITE).with_texture(ferris).draw();
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let ferris = Texture::load("experimental/hexga_engine/asset/ferris").expect("failed to read ferris");
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read the guard");
    let scene = RenderTarget::new(vec2i(960, 540));
    let mut style = 0;
    let styles = [
        ("neon", Color::rgb(0.2, 1., 1.), Color::BLACK),
        // A transparent color: the lines have the color of the scene.
        ("colors", Color::rgba(0., 0., 0., 0.), Color::BLACK),
        ("sketch", Color::rgb(0.05, 0.04, 0.04), Color::rgb(0.95, 0.92, 0.85)),
    ];

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(&ferris, &guard, time);
        });
        if Input.is_pressed(MouseButton::Left) {
            style = (style + 1) % styles.len();
        }

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::BLACK).draw();
        let rect = focused.expected;
        let mouse = (focused.pixel_to_world(Input.mouse_pos()) - rect.pos) / rect.size;
        let threshold = if Input.is_mouse_inside() { 0.02 + mouse.x.clamp(0., 1.) * 0.25 } else { 0.06 };

        let (name, color, background) = styles[style];
        let edges = match Input.is_down(KeyCode::Space) {
            true => EdgeDetect::default(),
            false => EdgeDetect { color, background, threshold, width: 2., strength: 1. },
        };
        Draw.set_effects(edges);
        DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&scene)).draw();
        CurrentWindow.set_title(format!("Edge detect: {name}, threshold {threshold:.2} | mouse x: threshold, click: style, Space: without"));
    }
}
