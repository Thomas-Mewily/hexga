//! Draws a circle with a texture stretched on it: the rock, rolling.
//!
//! A texture is stretched on the bounding box of the circle: [`DrawTexture::with_uv`] chooses the part of it shown,
//! here a window that moves on the rock, so it looks like it rolls. The color multiplies the texture.
//!
//! Run with `cargo run -p hexga_engine --example textured_circle`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let rock = Texture::load("experimental/hexga_engine/asset/rock").expect("failed to read the rock");
    let mut time: float = 0.0;

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();
        Draw.clear_target(Color::BLACK);

        // 16x9 units, whatever the size of the window: the circles stay round.
        Draw.focus_scope_fn(rect2(0., 0., 16., 9.), |_| {
            // The whole rock on a circle.
            DrawCircle::new(vec2(4., 4.5), 3.).with_texture(&rock).draw();

            // Half of the rock, moving: the circle rolls. The repeating sampler wraps it around.
            let uv = Rect2::new(vec2(time * 0.1, 0.), vec2(0.5, 0.5));
            Draw.scope_sampler_fn(Sampler::LINEAR.with_address(SamplerAddress::Repeat), |_| {
                DrawCircle::new(vec2(11., 6.), 2.).with_texture(DrawTexture::new(&rock).with_uv(uv)).draw();
            });

            // Tinted by the color, with few segments.
            DrawCircle::new(vec2(11., 2.), 1.2).with_segments(8).with_texture(&rock).with(Color::rgb(1., 0.6, 0.3)).draw();
            DrawCircle::new(vec2(14., 2.), 1.2).with_segments(8).with_texture(&rock).draw();
        });
    }
}
