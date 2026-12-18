//! [`Hologram`]: sprites seen as a hologram, tinted, translucent, with scanlines, a shimmer, a flicker and glitches.
//!
//! The sprites are drawn on a transparent [`RenderTarget`], then its texture with the effect, over a background.
//! - The mouse from left to right: from the sprites as they are to a hologram.
//! - Hold Space: without the effect.
//!
//! Run with `cargo run -p hexga_engine --example hologram`.
use hexga_engine::prelude::*;

fn draw_sprites(ferris: &Texture, guard: &Texture, time: float) {
    let world = rect2(0., 0., 16., 9.);
    let _focus = Draw.focus(world);
    let size = guard.size().to_float();
    DrawQuad::new(Rect2::new_centered(vec2(5.5, 5. + (time * 1.5).sin() * 0.15), vec2(5. * size.x / size.y, 5.)), Color::WHITE).with_texture(guard).draw();
    let size = ferris.size().to_float();
    DrawQuad::new(Rect2::new_centered(vec2(11., 5. + (time * 1.5).cos() * 0.15), vec2(5., 5. * size.y / size.x)), Color::WHITE).with_texture(ferris).draw();
}

/// A dark floor with a grid, and the projectors.
fn draw_background() {
    DrawQuad::new(rect2(0., 0., 16., 9.), Color::rgb(0.01, 0.015, 0.03)).draw();
    Draw.set_color(Color::rgb(0.03, 0.08, 0.12)).set_thickness(0.03);
    for x in 0..=16 {
        Segment2::new(vec2(x as float, 0.), vec2(8. + (x as float - 8.) * 0.3, 2.)).draw();
    }
    for y in 0..4 {
        let y = 2. - (y as float * 0.6).powf(1.3);
        Segment2::new(vec2(0., y), vec2(16., y)).draw();
    }
    for x in [5.5, 11.] {
        DrawEllipse::new(vec2(x, 1.6), vec2(1.6, 0.3), Color::rgb(0.05, 0.2, 0.3)).draw();
    }
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let ferris = Texture::load("experimental/hexga_engine/asset/ferris").expect("failed to read ferris");
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read the guard");
    let sprites = RenderTarget::new(vec2i(960, 540));

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        Draw.with_render_target(sprites.clone_handle(), |pen| {
            pen.clear_target(Color::rgba(0., 0., 0., 0.));
            draw_sprites(&ferris, &guard, time);
        });

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::BLACK).draw();
        draw_background();
        let rect = focused.expected;
        let mouse = (focused.pixel_to_world(Input.mouse_pos()) - rect.pos) / rect.size;
        let strength = if Input.is_mouse_inside() { mouse.x.clamp(0., 1.) } else { 1. };

        let hologram = match Input.is_down(KeyCode::Space) {
            true => Hologram::default(),
            false => Hologram { strength, ..___() },
        };
        Draw.set_effects(hologram);
        DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&sprites)).draw();
        CurrentWindow.set_title(format!("Hologram: strength {strength:.2} | mouse x: strength, Space: without"));
    }
}
