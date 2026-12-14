use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    // On the web there is no disk: the assets are embedded in the binary (elsewhere, they are read from the disk)
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let texture = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read guard image");

    loop {
        AppLoop.next_frame().await;
        Draw.set_sampler(Sampler::NEAREST);
        Draw.quad(DrawQuad::new(Rect2::NDC, Color::WHITE).with_texture(&texture));
    }
}
