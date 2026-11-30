#![recursion_limit = "256"]
use hexga_engine::prelude::*;


#[hexga_engine::main]
async fn main() {
    let mut offset: float = 0.0;

    loop {
        let frame = AppLoop.next_frame().await;

        offset += frame.dt.secs();

        let corner = |i: float| (Angle::FULL / 3. * (i + offset)).to_vec2(0.8).with_z(0.);

        let triangle = [
            Vertex::new().with_position(corner(0.0)).with_color(Color::RED),
            Vertex::new().with_position(corner(1.0)).with_color(Color::GREEN),
            Vertex::new().with_position(corner(2.0)).with_color(Color::BLUE),
        ];
        Pen.geometry(&triangle, &[0, 1, 2]);
    }
}
