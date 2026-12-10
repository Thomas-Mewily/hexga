//! Run: cargo run -p hexga_engine --example text -- /path/to/font.ttf
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    let path = std::env::args().nth(1).expect("pass a .ttf or .otf font path");
    let font = Font::try_from_vec(std::fs::read(path).expect("read font")).expect("parse font");
    let mut text = font.rasterize_text("Hello, hexga!\nRetained text rendering", 48.);
    text.rect.size = text.rect.size * 0.0025;
    text.rect.pos = vec2(-0.8, 0.);
    loop {
        AppLoop.next_frame().await;
        text.draw();
    }
}
