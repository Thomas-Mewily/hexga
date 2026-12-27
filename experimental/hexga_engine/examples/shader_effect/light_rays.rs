//! [`LightRays`]: rays of light from the sun, stopped by what is in front of it.
//!
//! - The sun follows the mouse.
//! - Scroll: the length of the rays.
//! - Hold Space: without the effect.
//!
//! Run with `cargo run -p hexga_engine --example light_rays`.
use hexga_engine::prelude::*;

/// A sky, the sun, and dark shapes in front of it: the blades of a windmill, trees and hills.
fn draw_scene(sun: Vec2, time: float) {
    let world = Rect2::ASPECT_16_9;
    let _focus = Draw.focus(world);
    for i in 0..32 {
        let t = i as float / 31.;
        let color = Color::rgb(0.5, 0.25, 0.12).lerp(Color::rgb(0.03, 0.05, 0.15), t);
        Draw.quad().rect(rect2(0., i as float * 9. / 32., 16., 9. / 32. + 0.01)).color(color);
    }
    Draw.circle().center(sun).radius(0.8).color(Color::rgb(1., 0.95, 0.8));

    let dark = Color::rgb(0.01, 0.01, 0.02);
    let hub = vec2(8., 4.5);
    Draw.set_color(dark).set_thickness(0.35);
    for i in 0..4 {
        let tip = hub + (i as float / 4. + time * 0.05).turn().to_vec2(3.2);
        Draw.line().from(hub).to(tip);
    }
    Draw.quad().rect(rect2(7.8, 0., 0.4, 4.5)).color(dark);
    for i in 0..9 {
        let x = i as float * 2. + 0.5;
        Draw.circle().center(vec2(x, 1.8 + (i % 3) as float * 0.4)).radius(0.9).color(dark);
    }
    Draw.ellipse().center(vec2(4., 0.)).radius(vec2(7., 1.6)).color(dark);
    Draw.ellipse().center(vec2(13., 0.)).radius(vec2(6., 1.2)).color(dark);
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let scene = RenderTarget::new(vec2i(960, 540));
    let mut length = 0.9;

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        length = (length + Input.mouse_wheel().y * 0.25 * 0.05).clamp(0.1, 1.);

        // The sun, in the world of the scene.
        let sun = match Input.is_mouse_inside() {
            true => Draw.focus(Rect2::ASPECT_16_9).pixel_to_world(Input.mouse_pos()),
            false => vec2(8., 5.5) + (time * 0.1).turn().to_vec2(1.) * vec2(4., 1.5),
        };
        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(sun, time);
        });

        let focused = Draw.focus(Rect2::ASPECT_16_9);
        Draw.quad().rect(focused.got).color(Color::BLACK);
        let rect = focused.expected;

        // The sun in the uv of the scene: 0 at the top.
        let center = (sun - rect.pos) / rect.size;
        let rays = match Input.is_down(KeyCode::Space) {
            true => LightRays::default(),
            false => LightRays { center: vec2(center.x, 1. - center.y), length, threshold: 0.8, strength: 1., color: Color::rgb(1., 0.85, 0.6), ..___() },
        };
        Draw.set_effects(rays);
        Draw.quad().rect(rect).texture(Texture::from(&scene));
        CurrentWindow.set_title(format!("Light rays: length {length:.2} | mouse: the sun, scroll: length, Space: without"));
    }
}
