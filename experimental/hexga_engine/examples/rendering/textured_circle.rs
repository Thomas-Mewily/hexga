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
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        // The whole rock on a circle.
        Draw.circle().center(vec2(4., 4.5)).radius(3.).texture(&rock);

        // Half of the rock, moving: the circle rolls. The repeating sampler wraps it around.
        let uv = Rect2::new(vec2(time * 0.1, 0.), vec2(0.5, 0.5));
        Draw.circle().center(vec2(11., 6.)).radius(2.).texture(DrawTexture::new(&rock).with_uv(uv)).with(Sampler::LINEAR.with_address(SamplerAddress::Repeat));

        // Tinted by the color, with few segments.
        Draw.circle().center(vec2(11., 2.)).radius(1.2).segments(8).texture(&rock).color(Color::rgb(1., 0.6, 0.3));
        Draw.circle().center(vec2(14., 2.)).radius(1.2).segments(8).texture(&rock);
    }
}
