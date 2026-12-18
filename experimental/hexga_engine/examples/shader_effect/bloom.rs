//! [`Bloom`]: the bright parts of a scene shine around them.
//!
//! - The mouse from left to right: from no glow to a strong one. From bottom to top: the brightness that shines.
//! - Scroll: how far it shines.
//! - Hold Space: without the effect.
//!
//! Run with `cargo run -p hexga_engine --example bloom`.
use hexga_engine::prelude::*;

/// A city at night: dark buildings, and lights with a white core.
fn draw_scene(time: float) {
    let world = rect2(0., 0., 16., 9.);
    let _focus = Draw.focus(world);
    DrawQuad::new(world, Color::rgb(0.005, 0.005, 0.02)).draw();
    for i in 0..10 {
        let height = 2. + ((i * 7) % 5) as float;
        DrawQuad::new(rect2(i as float * 1.7, 0., 1.4, height), Color::rgb(0.02, 0.02, 0.04)).draw();
        // Some windows are lit.
        for floor in 0..(height as i32 - 1) {
            if (i + floor * 3) % 4 == 0 {
                DrawQuad::new(rect2(i as float * 1.7 + 0.3, 0.6 + floor as float, 0.3, 0.4), Color::rgb(1., 0.8, 0.4)).draw();
            }
        }
    }
    for i in 0..5 {
        let turn = i as float / 5.;
        let pos = vec2(8., 6.) + (turn + time * 0.08).turn().to_vec2(1.) * vec2(5., 1.5);
        let color = hsla(turn, 1., 0.6, 1.).to_rgba_of::<float>();
        DrawCircle::new(pos, 0.45, color).draw();
        DrawCircle::new(pos, 0.2, Color::WHITE).draw();
    }
    // A laser.
    DrawLine::new(vec2(0., 8.), vec2(16., 7. + (time * 0.7).sin()), Color::rgb(0.6, 1., 0.6)).with_thickness(0.08).draw();
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let scene = RenderTarget::new(vec2i(960, 540));
    let mut radius = 32.;

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(time);
        });
        radius = (radius + Input.mouse_wheel().y * 4.).clamp(4., 96.);

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::BLACK).draw();
        let rect = focused.expected;
        let mouse = ((focused.pixel_to_world(Input.mouse_pos()) - rect.pos) / rect.size).map(|value| value.clamp(0., 1.));
        let (intensity, threshold) = if Input.is_mouse_inside() { (mouse.x * 4., 0.3 + mouse.y * 0.65) } else { (2., 0.6) };

        let bloom = match Input.is_down(KeyCode::Space) {
            true => Bloom::default(),
            false => Bloom { threshold, intensity, radius, ..___() },
        };
        Draw.set_effects(bloom);
        DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&scene)).draw();
        CurrentWindow.set_title(format!(
            "Bloom: intensity {intensity:.2}, threshold {threshold:.2}, radius {radius} | mouse x: intensity, y: threshold, scroll: radius, Space: without"
        ));
    }
}
