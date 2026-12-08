//! `cargo run -p hexga_engine --example rectangle_3d`
//! Drag with the left mouse button to orbit; wheel to zoom; WASD/QE to move; R to reset.
use hexga_engine::{prelude::*, quick::CameraControl3D};

#[hexga_engine::main]
async fn main() {
    let mut controls = CameraControl3D::default();
    // Counterclockwise faces of a rectangular box, viewed from outside.
    let corners = [
        vec3(-1.0, -0.6, -0.4), vec3(1.0, -0.6, -0.4), vec3(1.0, 0.6, -0.4), vec3(-1.0, 0.6, -0.4),
        vec3(-1.0, -0.6, 0.4), vec3(1.0, -0.6, 0.4), vec3(1.0, 0.6, 0.4), vec3(-1.0, 0.6, 0.4),
    ];
    let faces = [([4, 5, 6, 7], Color::RED), ([1, 0, 3, 2], Color::CYAN),
        ([0, 4, 7, 3], Color::GREEN), ([5, 1, 2, 6], Color::BLUE),
        ([3, 7, 6, 2], Color::YELLOW), ([0, 1, 5, 4], Color::MAGENTA)];
    loop {
        let frame = AppLoop.next_frame().await;
        controls.update(frame.dt, Draw.viewport().area.size);
        Draw.set_camera(controls.camera());
        for (face, color) in faces {
            let vertices = face.map(|i| Vertex::new().with_position(corners[i]).with_color(color));
            Draw.geometry(&vertices, &[0, 1, 2, 0, 2, 3]);
        }
    }
}
