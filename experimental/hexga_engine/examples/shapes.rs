//! Draws the basic shapes: rectangles, circles, ellipses, and lines of several thicknesses.
//!
//! The coordinates go from `-1` to `1` on each axis, `(0, 0)` at the center of the window.
//!
//! Run with `cargo run -p hexga_engine --example shapes`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    let mut time: float = 0.0;

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();

        // Rectangles, top left: one still, one sliding.
        Draw.quad(DrawQuad::new(Rect2::new(vec2(-0.9, 0.5), vec2(0.3, 0.3)), Color::RED));
        let slide = (time * 2.).sin() * 0.1;
        Draw.quad(DrawQuad::new(Rect2::new(vec2(-0.5 + slide, 0.5), vec2(0.2, 0.3)), Color::GREEN));

        // Circles, top right: smooth, a few segments, and a pulsing one.
        Draw.circle(DrawCircle::new(vec2(0.3, 0.65), 0.15, Color::BLUE));
        Draw.circle(DrawCircle::new(vec2(0.65, 0.65), 0.12, Color::YELLOW).with_segments(6));
        let pulse = 0.05 + (time * 3.).sin().abs() * 0.05;
        Draw.circle(DrawCircle::new(vec2(0.88, 0.65), pulse, Color::WHITE));

        // Ellipses, middle: a wide one and a tall one.
        Draw.ellipse(DrawEllipse::new(vec2(-0.5, 0.0), vec2(0.3, 0.12), Color::CYAN));
        Draw.ellipse(DrawEllipse::new(vec2(0.0, 0.0), vec2(0.08, 0.2), Color::MAGENTA));

        // Lines, bottom: thicker and thicker, then one spinning.
        for (i, thickness) in [0.005, 0.01, 0.02, 0.04, 0.08].into_iter().enumerate() {
            let y = -0.4 - i as float * 0.12;
            Draw.line(DrawLine::new(vec2(-0.9, y), vec2(-0.1, y), Color::WHITE).with_thickness(thickness));
        }
        let tip = (Angle::FULL / 4. * time).to_vec2(0.3);
        Draw.line(DrawLine::new(vec2(0.5, -0.6) - tip, vec2(0.5, -0.6) + tip, Color::ORANGE).with_thickness(0.03));
    }
}
