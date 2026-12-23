//! [`Wireframe`]: the edges of 3D shapes, drawn with [`DrawWireframe`], whatever their distance.
//!
//! [`DrawWireframe`] gives each triangle its barycentric coordinates, that the effect reads, and hides the edges between two
//! triangles in the same plane: only the edges of the faces are drawn. It is a real wireframe: without the faces, all the edges are
//! seen, the ones behind too. With the faces, the edges they hide are dimmed, or hidden.
//! - Drag with the left mouse button to orbit; wheel to zoom; WASD/QE to move; R to reset.
//! - F: with or without the faces. H: with or without the edges hidden by the faces. T: with or without the edges of the
//!   triangles inside the faces.
//!
//! Run with `cargo run -p hexga_engine --example wireframe`.
use hexga_engine::{prelude::*, quick::CameraControl3D};

#[hexga_engine::main]
async fn main() {
    let mut controls = CameraControl3D::default();
    let box_rect = Rect3::new(vec3(-1.6, -0.6, -0.6), vec3(1.2, 1.2, 1.2));
    let colors = [Color::RED, Color::CYAN, Color::GREEN, Color::BLUE, Color::YELLOW, Color::MAGENTA];
    // A pyramid: a square base and 4 triangles.
    let (top, base) = (vec3(1., 0.8, 0.), [vec3(0.4, -0.6, -0.6), vec3(1.6, -0.6, -0.6), vec3(1.6, -0.6, 0.6), vec3(0.4, -0.6, 0.6)]);
    let sides: Vec<_> = (0..4).map(|i| (colors[i], Triangle::<Vec3>::new(base[i], base[(i + 1) % 4], top))).collect();
    let floor = (Color::WHITE, Face::<Vec3> { points: base });
    // Each shape is drawn at once: its faces hide its edges whatever their order.
    let faces: Vec<_> = colors.into_iter().zip(box_rect.faces()).collect();
    let (mut filled, mut hidden, mut triangles) = (true, true, false);

    loop {
        let frame = AppLoop.next_frame().await;
        controls.update(frame.dt, Draw.viewport().rect.size);
        Draw.clear_target(Color::rgb(0.01, 0.01, 0.02));
        Draw.set_camera(controls.camera());
        filled ^= Input.is_pressed(KeyCode::F);
        hidden ^= Input.is_pressed(KeyCode::H);
        triangles ^= Input.is_pressed(KeyCode::T);

        let time = TimeOf::<f64>::since_launch().secs() as float;
        let wire = Wireframe {
            color: hsla((time * 0.1).fract(), 1., 0.7, 1.).to_rgba(),
            thickness: 2.,
            fill: if filled { 0.35 } else { 0. },
            hidden: if hidden { 0.3 } else { 0. },
        };
        DrawWireframe::new(&faces).with_wire(wire).with_triangles(triangles).draw();
        DrawWireframe::new((&sides, floor)).with_wire(wire).with_triangles(triangles).draw();
        CurrentWindow.set_title(format!("Wireframe: faces {filled}, hidden edges {hidden}, triangles {triangles} | drag: orbit, wheel: zoom, F, H, T"));
    }
}
