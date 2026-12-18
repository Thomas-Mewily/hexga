//! [`Vignette`]: the edges of a scene fade to a color, like the corners of a photo taken with an old lens.
//!
//! The scene is drawn on a [`RenderTarget`], then its texture with the effect.
//! - The center follows the mouse, scroll to change the radius.
//! - Left click: black, red (like a hit in a game), or white.
//! - Right click: a circle, or an ellipse that follows the shape of the scene.
//! - The boundary ripples; its amplitude is stronger on one side and changes with the angle.
//! - Hold Space: without the effect.
//!
//! Run with `cargo run -p hexga_engine --example vignette`.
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
    let colors = [Color::BLACK, Color::rgb(0.5, 0., 0.), Color::WHITE];
    let (mut radius, mut color, mut circle) = (0.6, 0, false);

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(&rock, &guard, time);
        });
        radius = (radius + Input.mouse_wheel().y * 0.05).clamp(0.1, 1.5);
        if Input.is_pressed(MouseButton::Left) {
            color = (color + 1) % colors.len();
        }
        if Input.is_pressed(MouseButton::Right) {
            circle = !circle;
        }

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::BLACK).draw();
        // The mouse in the uv of the scene: 0 at the top.
        let rect = focused.expected;
        let mouse = (focused.pixel_to_world(Input.mouse_pos()) - rect.pos) / rect.size;
        let center = if Input.is_mouse_inside() { vec2(mouse.x, 1. - mouse.y) } else { vec2(0.5, 0.5) };

        let vignette = match Input.is_down(KeyCode::Space) {
            true => Vignette::default(),
            // The radius is in the uv of the scene, 16 by 9: `y` is longer for a circle.
            false => Vignette {
                center,
                radius: vec2(radius, if circle { radius * 16. / 9. } else { radius }),
                color: colors[color],
                strength: 1.,
                exponent: 1.5,
                wave_offset: time * 0.7,
                ..___()
            },
        };
        Draw.set_effects(vignette);
        DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&scene)).draw();
        CurrentWindow.set_title(format!("Vignette: radius {radius:.2}, {} | mouse: center, scroll: radius, click: color, right click: circle, Space: without", if circle { "circle" } else { "ellipse" }));
    }
}
