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
        Rect2::new(vec2(-0.9, 0.5), vec2(0.3, 0.3)).with_color(Color::RED).draw();
        let slide = (time * 2.).sin() * 0.1;
        Rect2::new(vec2(-0.5 + slide, 0.5), vec2(0.2, 0.3)).with_color(Color::GREEN).draw();

        // Circles, top right: smooth, a few segments, and a pulsing one.
        DrawCircle::new(vec2(0.3, 0.65), 0.15).with_color(Color::BLUE).draw();
        DrawCircle::new(vec2(0.65, 0.65), 0.12).with_segments(6).with_color(Color::YELLOW).draw();
        let pulse = 0.05 + (time * 3.).sin().abs() * 0.05;
        Draw.circle(vec2(0.88, 0.65), pulse);

        // Ellipses, middle: a wide one and a tall one.
        DrawEllipse::new(vec2(-0.5, 0.0), vec2(0.3, 0.12)).with_color(Color::CYAN).draw();
        DrawEllipse::new(vec2(0.0, 0.0), vec2(0.08, 0.2)).with_color(Color::MAGENTA).draw();

        // Lines, bottom: thicker and thicker, then one spinning.
        for (i, thickness) in [0.005, 0.01, 0.02, 0.04, 0.08].into_iter().enumerate() {
            let y = -0.4 - i as float * 0.12;
            DrawLine::new(vec2(-0.9, y), vec2(-0.1, y)).with_thickness(thickness).with_color(Color::WHITE).draw();
        }
        let tip = (Angle::FULL / 4. * time).to_vec2(0.3);
        DrawLine::new(vec2(0.5, -0.6) - tip, vec2(0.5, -0.6) + tip).with_thickness(0.03).with_color(Color::ORANGE).draw();
    }
}
