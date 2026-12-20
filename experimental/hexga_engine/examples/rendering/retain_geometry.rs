//! Builds several shapes once, keeps their GPU mesh, then draws that mesh in every frame.
//!
//! The capture stores vertices and indices. The matrix is chosen when the mesh is drawn, so the
//! same mesh can appear in several places without rebuilding its geometry.
//!
//! Run with `cargo run -p hexga_engine --example retain_geometry`.
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    let mesh = Draw.capture_mesh(|pen| {
        DrawCircle::new(vec2(0., 0.), 0.22).with_segments(48).with_color(Color::BLUE).draw_in(pen);
        Rect2::new(vec2(-0.11, -0.11), vec2(0.22, 0.22)).with_color(Color::YELLOW).draw_in(pen);
        DrawLine::new(vec2(-0.17, -0.17), vec2(0.17, 0.17)).with_thickness(0.025).with_color(Color::WHITE).draw_in(pen);
    });

    let mut time: float = 0.;
    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();

        for (i, x) in [-0.65, 0., 0.65].into_iter().enumerate() {
            let y = (time * 2. + i as float).sin() * 0.12;
            Draw.set_matrix(Mat4::from_translation(vec4(x, y, 0., 0.)));
            mesh.draw();
        }
        Draw.set_matrix(Mat4::IDENTITY);
    }
}
