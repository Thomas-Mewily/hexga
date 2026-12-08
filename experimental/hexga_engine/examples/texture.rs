use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    let texture = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read guard image");

    loop {
        AppLoop.next_frame().await;
        Draw.set_sampler(GpuSampler::pixel_art());
        Draw.quad(DrawQuad::new(Rect2::NDC, Color::WHITE).with_texture(texture.clone()));
    }
}
