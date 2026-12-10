//! Run: cargo run -p hexga_engine --example text -- /path/to/font.ttf
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    let path = std::env::args().nth(1).expect("pass a .ttf or .otf font path");
    let font = Font::try_from_vec(std::fs::read(path).expect("read font")).expect("parse font");
    let mut cache = TextCache::new(font);
    let mut frame = 0;
    loop {
        AppLoop.next_frame().await;
        frame += 1;
        Draw.text(&mut cache, &format!("Hello, hexga!\nFrame: {}", frame / 60), 48., Rect2::new(vec2(-0.8, 0.), vec2(1.6, 0.3)), Color::WHITE);
    }
}
