//! Blur a scene more as the mouse moves away from the center of the window.
//!
//! The small area around the center has no blur. The blur radius is normalized to `0..=1`, so it scales with the
//! displayed scene when the window is resized. The scene is first drawn to a render target; the blur then samples it.
//!
//! Run with `cargo run -p hexga_engine --example blur`.
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    CurrentWindow.set_title("Blur: move the mouse away from the center".to_string());
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read guard image");
    let mut scene = RenderTarget::new(CurrentWindow.size());

    loop {
        AppLoop.next_frame().await;
        let window_size = CurrentWindow.size().max(vec2i(1, 1));
        if scene.size() != window_size {
            scene = RenderTarget::new(window_size);
        }
        let time = TimeOf::<f64>::since_launch().secs() as float;

        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::rgb(0.01, 0.02, 0.05));
            let _focus = Draw.focus(rect2(0., 0., 16., 9.));
            for x in 0..16 {
                for y in 0..9 {
                    let color = if (x + y) % 2 == 0 { Color::rgb(0.08, 0.15, 0.3) } else { Color::rgb(0.02, 0.04, 0.1) };
                    DrawQuad::new(rect2(x as float, y as float, 1., 1.), color).draw();
                }
            }
            let center = vec2(8., 4.5) + (time * 0.15).turn().to_vec2(2.);
            DrawCircle::new(center, 1.4, Color::rgb(1., 0.3, 0.05)).draw();
            DrawCircle::new(vec2(5., 5.), 0.7, Color::rgb(0.1, 0.8, 1.)).draw();
            DrawQuad::new(rect2(6., 1.5, 4., 6.), Color::WHITE).with_texture(&guard).draw();
        });

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        let center = vec2(8., 4.5);
        let distance = (focused.pixel_to_world(Input.mouse_pos()) - center).length();
        let radius = ((distance - 0.75) / (center.length() - 0.75)).clamp(0., 1.);
        let quad = DrawQuad::new(focused.got, Color::WHITE).with_texture(Texture::from(&scene));
        Draw.set_effects(Blur::new(radius));
        quad.draw();
        CurrentWindow.set_title(format!("Blur radius: {radius:.2} | move the mouse"));
    }
}
