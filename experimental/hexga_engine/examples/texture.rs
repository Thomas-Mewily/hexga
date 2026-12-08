//! Loads and draws `asset/guard.jpg` as a textured quad.
//!
//! Run with `cargo run -p engine_test --example guard` from the workspace root.

use hexga_engine::prelude::*;

/// A texture loaded from an asset path and drawn across the window.
struct ImageAsset {
    quad: DrawQuad,
}

impl ImageAsset {
    fn load(path: &str) -> Self {
        let bytes = Fs.read_bytes(path).expect("failed to read image asset");
        let image = Image::load_from_bytes_with_extension(&bytes, Some("jpg"))
            .expect("failed to decode image asset");
        let texture = Texture::from(&image);

        Self {
            quad: DrawQuad::new(Rect2::new(vec2(-1., -1.), vec2(2., 2.)), Color::WHITE).with_texture(texture),
        }
    }
}

impl Drawable for ImageAsset {
    fn draw_in<R>(&mut self, renderer: &mut R)
    where
        R: Drawer,
    {
        self.quad.draw_in(renderer);
    }
}

#[hexga_engine::main]
async fn main() {
    let mut guard = ImageAsset::load("experimental/hexga_engine/asset/guard.jpg");

    loop {
        AppLoop.next_frame().await;
        guard.draw();
    }
}
