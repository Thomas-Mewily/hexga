//! Where an outline is drawn: [`DrawOutline::align`], on any shape with an [`Outline`] (a rectangle, a circle, an ellipse, a
//! trajectory...).
//!
//! - Left: inside the shape (`-1`), its outer edge on the edge of the shape. Middle: centered on its edge (`0`, the default),
//!   like a [`Tickness`]. Right: outside it (`1`).
//! - The shape itself is drawn under its outline, darker: the outline grows from its edge.
//! - The thickness of the outlines follows the mouse (up: thicker).
//!
//! Run with `cargo run -p hexga_trajectory --example outline_align`
use hexga_engine::prelude::*;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);

#[hexga_engine::main]
async fn main() {
    let blob = Trajectory::from_points([vec2(-0.3, -0.1), vec2(0., 0.15), vec2(0.3, -0.05), vec2(0.15, -0.2), vec2(-0.15, -0.15)])
        .with_interpolation(TrajectoryInterpolation::CatmullRom)
        .with_closed(true);
    let fill = Color::rgb(0.2, 0.25, 0.4);

    loop {
        AppLoop.next_frame().await;
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);
        let thickness = ((Input.mouse_pos_world().y + 1.) / 2.).clamp(0., 1.) * 0.08 + 0.005;

        for (column, (align, name)) in [(-1., "inside (-1)"), (0., "centered (0)"), (1., "outside (1)")].into_iter().enumerate() {
            let x = WORLD.pos.x + WORLD.size.x * (column as float + 0.5) / 3.;
            DrawText::new(name, vec2(x - 0.2, 0.88), 0.06).with_color(Color::GRAY).draw();

            let rect = Rect2::new_centered(vec2(x, 0.5), vec2(0.6, 0.35));
            rect.with_color(fill).draw();
            DrawOutline::new(rect).with_thickness(thickness).with_align(align).with_color(Color::rgba(1., 0.8, 0.2, 0.8)).draw();

            let circle = Circle::new(vec2(x - 0.2, -0.1), 0.18);
            circle.with_color(fill).draw();
            DrawOutline::new(circle).with_thickness(thickness).with_align(align).with_color(Color::rgba(0.3, 1., 0.5, 0.8)).draw();

            let ellipse = Ellipse::new(vec2(x + 0.25, -0.1), vec2(0.12, 0.22));
            ellipse.with_color(fill).draw();
            DrawOutline::new(ellipse).with_thickness(thickness).with_align(align).with_color(Color::rgba(0.3, 0.8, 1., 0.8)).draw();

            // A closed trajectory: its normal is outside, like the ones of the shapes. Its line in white.
            Draw.push_mul(Mat4::from_translation(vec4(x, -0.65, 0., 0.)));
            DrawOutline::new(Curve::new(&blob)).with_thickness(thickness).with_align(align).with_color(Color::rgba(1., 0.4, 0.8, 0.8)).draw();
            DrawOutline::new(Curve::new(&blob)).with_thickness(0.004).with_color(Color::WHITE).draw();
            Draw.pop_matrix();
        }
        DrawText::new("move the mouse up and down: the thickness", vec2(WORLD.pos.x + 0.08, -0.93), 0.04).with_color(Color::GRAY).draw();
    }
}
