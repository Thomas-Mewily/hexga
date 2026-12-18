//! [`Glow`]: an outline or a glow around sprites, made of their transparent parts.
//!
//! The sprites are drawn on a transparent [`RenderTarget`] (with a margin, where the glow goes), then its texture with the
//! effect, over a background.
//! - The mouse from left to right: from a sharp outline to a soft glow.
//! - Scroll: how far it goes.
//! - Hold Space: without the effect.
//!
//! Run with `cargo run -p hexga_engine --example glow`.
use hexga_engine::prelude::*;

fn draw_sprites(ferris: &Texture, guard: &Texture, time: float) {
    let world = rect2(0., 0., 16., 9.);
    let _focus = Draw.focus(world);
    let size = ferris.size().to_float();
    DrawQuad::new(Rect2::new_centered(vec2(5., 4.5 + (time * 2.).sin() * 0.3), vec2(5., 5. * size.y / size.x)), Color::WHITE).with_texture(ferris).draw();
    let size = guard.size().to_float();
    DrawQuad::new(Rect2::new_centered(vec2(11., 4.5), vec2(4. * size.x / size.y, 4.)), Color::WHITE).with_texture(guard).draw();
    DrawCircle::new(vec2(8., 7.5) + (time * 0.3).turn().to_vec2(0.5), 0.5, Color::rgb(1., 0.8, 0.1)).draw();
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let ferris = Texture::load("experimental/hexga_engine/asset/ferris").expect("failed to read ferris");
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read the guard");
    let sprites = RenderTarget::new(vec2i(960, 540));
    let mut radius = 10.;

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        Draw.with_render_target(sprites.clone_handle(), |pen| {
            pen.clear_target(Color::rgba(0., 0., 0., 0.));
            draw_sprites(&ferris, &guard, time);
        });
        radius = (radius + Input.mouse_wheel().y * 2.).clamp(2., 40.);

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::BLACK).draw();
        let rect = focused.expected;
        // A checkerboard: the glow is transparent.
        for x in 0..16 {
            for y in 0..9 {
                let color = if (x + y) % 2 == 0 { Color::rgb(0.03, 0.04, 0.08) } else { Color::rgb(0.06, 0.08, 0.15) };
                DrawQuad::new(rect2(x as float, y as float, 1., 1.), color).draw();
            }
        }
        let mouse = (focused.pixel_to_world(Input.mouse_pos()) - rect.pos) / rect.size;
        let softness = if Input.is_mouse_inside() { mouse.x.clamp(0., 1.) } else { 0.5 + 0.5 * time.sin() };

        let color = hsla((time * 0.1).fract(), 1., 0.6, 1.).to_rgba_of::<float>();
        let glow = match Input.is_down(KeyCode::Space) {
            true => Glow::default(),
            false => Glow { color, radius, softness, strength: 1.5 },
        };
        Draw.set_effects(glow);
        DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&sprites)).draw();
        CurrentWindow.set_title(format!("Glow: softness {softness:.2} (0: outline, 1: glow), radius {radius} | mouse x: softness, scroll: radius, Space: without"));
    }
}
