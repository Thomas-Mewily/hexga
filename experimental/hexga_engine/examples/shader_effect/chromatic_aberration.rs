//! [`ChromaticAberration`]: the red, the green and the blue of a scene are a bit apart, more on its edges.
//!
//! - The center follows the mouse.
//! - Left click: a hit, much stronger for a moment.
//! - Hold Space: without the effect.
//!
//! Run with `cargo run -p hexga_engine --example chromatic_aberration`.
use hexga_engine::prelude::*;

/// White lines and shapes on a dark background: the colors come apart on their edges.
fn draw_scene(guard: &Texture, time: float) {
    let world = rect2(0., 0., 16., 9.);
    let _focus = Draw.focus(world);
    DrawQuad::new(world, Color::rgb(0.01, 0.01, 0.02)).draw();
    Draw.set_color(Color::rgb(0.6, 0.6, 0.6)).set_thickness(0.04);
    for x in 1..16 {
        Segment2::new(vec2(x as float, 0.), vec2(x as float, 9.)).draw();
    }
    for y in 1..9 {
        Segment2::new(vec2(0., y as float), vec2(16., y as float)).draw();
    }
    for i in 1..4 {
        DrawOutline::new(Circle::new(vec2(8., 4.5), i as float * 1.3 + (time * 2.).sin() * 0.1)).with_color(Color::WHITE).with_thickness(0.1).draw();
    }
    let size = guard.size().to_float();
    DrawQuad::new(Rect2::new_centered(vec2(8., 4.5), vec2(3. * size.x / size.y, 3.)), Color::WHITE).with_texture(guard).draw();
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read the guard");
    let scene = RenderTarget::new(vec2i(960, 540));
    let (mut hit, mut last): (float, float) = (0., 0.);

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        let dt = time - last;
        last = time;
        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(&guard, time);
        });
        if Input.is_pressed(MouseButton::Left) {
            hit = 1.;
        }
        hit = (hit - dt * 2.).max(0.);

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::BLACK).draw();
        let rect = focused.expected;
        let mouse = (focused.pixel_to_world(Input.mouse_pos()) - rect.pos) / rect.size;
        let center = if Input.is_mouse_inside() { vec2(mouse.x, 1. - mouse.y) } else { vec2(0.5, 0.5) };

        let strength = 0.01 + 0.08 * hit * hit;
        let aberration = match Input.is_down(KeyCode::Space) {
            true => ChromaticAberration::default(),
            false => ChromaticAberration { center, strength },
        };
        Draw.set_effects(aberration);
        DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&scene)).draw();
        CurrentWindow.set_title(format!("Chromatic aberration: strength {strength:.3} | mouse: center, click: hit, Space: without"));
    }
}
