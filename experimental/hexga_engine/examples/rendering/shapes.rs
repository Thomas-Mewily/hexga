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
        Draw.quad().pos(vec2(-0.9, 0.5)).size(vec2(0.3, 0.3)).color(Color::RED);
        let slide = (time * 2.).sin() * 0.1;
        Draw.quad().pos(vec2(-0.5 + slide, 0.5)).size(vec2(0.2, 0.3)).color(Color::GREEN);

        // Circles, top right: smooth, a few segments, and a pulsing one.
        Draw.circle().center(vec2(0.3, 0.65)).radius(0.15).color(Color::BLUE);
        Draw.circle().center(vec2(0.65, 0.65)).radius(0.12).segments(6).color(Color::YELLOW);
        let pulse = 0.05 + (time * 3.).sin().abs() * 0.05;
        Draw.circle().center(vec2(0.88, 0.65)).radius(pulse);

        // Ellipses, middle: a wide one and a tall one.
        Draw.ellipse().center(vec2(-0.5, 0.0)).radius(vec2(0.3, 0.12)).color(Color::CYAN);
        Draw.ellipse().center(vec2(0.0, 0.0)).radius(vec2(0.08, 0.2)).color(Color::MAGENTA);

        // Lines, bottom: thicker and thicker, then one spinning.
        for (i, thickness) in [0.005, 0.01, 0.02, 0.04, 0.08].into_iter().enumerate() {
            let y = -0.4 - i as float * 0.12;
            Draw.line().from(vec2(-0.9, y)).to(vec2(-0.1, y)).thickness(thickness).color(Color::WHITE);
        }
        let tip = (Angle::FULL / 4. * time).to_vec2(0.3);
        Draw.line().from(vec2(0.5, -0.6) - tip).to(vec2(0.5, -0.6) + tip).thickness(0.03).color(Color::ORANGE);
    }
}
