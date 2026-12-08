//! `cargo run -p hexga_engine --example rectangle_3d`
//! Drag with the left mouse button to orbit; wheel to zoom; WASD/QE to move; R to reset.
use hexga_engine::{prelude::*, quick::CameraControl3D};

#[hexga_engine::main]
async fn main() {
    let mut controls = CameraControl3D::default();
    let box_rect = Rect3::new(vec3(-1.0, -0.6, -0.4), vec3(2.0, 1.2, 0.8));
    let colors = [Color::RED, Color::CYAN, Color::GREEN, Color::BLUE, Color::YELLOW, Color::MAGENTA];
    loop {
        let frame = AppLoop.next_frame().await;
        controls.update(frame.dt, Draw.viewport().area.size);
        Draw.set_camera(controls.camera());
        for (face, color) in box_rect.faces().zip(colors) {
            let vertices = face.points.map(|position| Vertex::new().with_position(position).with_color(color));
            Draw.geometry(vertices);
        }
    }
}
