//! [`FilmGrain`]: a random grain that changes 24 times per second, like a film. It uses `time()`, given to every shader.
//!
//! - The mouse from left to right: from no grain to a strong one.
//! - Scroll: the size of a grain.
//! - Hold Space: without the effect.
//!
//! Run with `cargo run -p hexga_engine --example film_grain`.
use hexga_engine::prelude::*;

/// A sky at dusk, a ground, and the guard.
fn draw_scene(guard: &Texture, time: float) {
    let world = rect2(0., 0., 16., 9.);
    let _focus = Draw.focus(world);
    for i in 0..32 {
        let t = i as float / 31.;
        let color = Color::rgb(0.6, 0.25, 0.1).lerp(Color::rgb(0.02, 0.03, 0.12), t);
        DrawQuad::new(rect2(0., 2. + i as float * 7. / 32., 16., 7. / 32. + 0.01), color).draw();
    }
    DrawCircle::new(vec2(11., 2.8 + (time * 0.2).sin() * 0.3), 1.2, Color::rgb(1., 0.6, 0.2)).draw();
    DrawQuad::new(rect2(0., 0., 16., 2.), Color::rgb(0.03, 0.02, 0.02)).draw();
    let size = guard.size().to_float();
    DrawQuad::new(Rect2::new(vec2(4., 1.), vec2(5. * size.x / size.y, 5.)), Color::WHITE).with_texture(guard).draw();
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read the guard");
    let scene = RenderTarget::new(vec2i(960, 540));
    let mut size = 2.;

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(&guard, time);
        });
        size = (size + Input.mouse_wheel().y * 0.5).clamp(1., 8.);

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::BLACK).draw();
        let rect = focused.expected;
        let mouse = (focused.pixel_to_world(Input.mouse_pos()) - rect.pos) / rect.size;
        let strength = if Input.is_mouse_inside() { mouse.x.clamp(0., 1.) * 0.5 } else { 0.15 };

        let grain = match Input.is_down(KeyCode::Space) {
            true => FilmGrain::default(),
            false => FilmGrain { strength, size, ..___() },
        };
        Draw.set_effects(grain);
        DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&scene)).draw();
        CurrentWindow.set_title(format!("Film grain: strength {strength:.2}, size {size} | mouse x: strength, scroll: size, Space: without"));
    }
}
