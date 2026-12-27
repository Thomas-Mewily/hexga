//! Where the outline of a line is drawn ([`DrawOutline::align`]): a segment, a [`Tickness`], a ray, a line, an open trajectory.
//!
//! - A line has no inside: `1` is on the side of its normal (on the left, going from its start to its end), `-1` on the other
//!   side, `0` centered on it (the default).
//! - The align follows the mouse, from `-1` on the left of the window to `1` on its right. Each line is drawn in white over
//!   its outline.
//! - A [`Tickness`] (a line with a radius) gives its thickness to its outline: centered, it is the same as the
//!   [`Tickness`] drawn as it is (on its left).
//! - The ray and the line go to the edges of the window.
//!
//! Run with `cargo run -p hexga_trajectory --example outline_lines`
use hexga_engine::graphics::drawable::prelude::*;
use hexga_engine::prelude::*;
use std::fmt::Write;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);
const THICKNESS: float = 0.06;

#[hexga_engine::main]
async fn main() {
    let wave = Trajectory::from_points((0..=6).map(|i| vec2(-1.2 + i as float * 0.4, 0.3 + if i % 2 == 0 { 0.1 } else { -0.1 }))).with_interpolation(TrajectoryInterpolation::CatmullRom);
    let mut text = String::new();

    loop {
        AppLoop.next_frame().await;
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);
        let align = (((Input.mouse_pos_world().x - WORLD.pos.x) / WORLD.size.x) * 2. - 1.).clamp(-1., 1.);

        // A segment, and a Tickness: drawn as it is on the left, with its outline on the right.
        let segment = Segment::new(vec2(-1.4, 0.7), vec2(-0.2, 0.7));
        Draw.outline(segment).thickness(THICKNESS).align(align).color(Color::ORANGE);
        Draw.outline(segment).thickness(0.004).color(Color::WHITE);
        let tickness = Tickness::new(Segment::new(vec2(0.2, 0.75), vec2(0.7, 0.65)), THICKNESS / 2.);
        Draw.shape(tickness).color(Color::rgb(0.3, 0.5, 1.));
        let tickness = Tickness::new(Segment::new(vec2(0.9, 0.75), vec2(1.4, 0.65)), THICKNESS / 2.);
        Draw.shape(DrawOutline::from_tickness(tickness)).align(align).color(Color::rgb(0.3, 0.5, 1.));
        Draw.outline(tickness.value).thickness(0.004).color(Color::WHITE);

        // An open trajectory: going right, its normal is up.
        Draw.outline(Curve::new(&wave)).thickness(THICKNESS).align(align).color(Color::rgb(0.3, 1., 0.5));
        Draw.outline(Curve::new(&wave)).thickness(0.004).color(Color::WHITE);

        // A ray, to the edge of the window, and a line, from one edge to the other.
        let ray = Ray::new(vec2(-1.4, -0.4), vec2(-0.4, -0.25));
        Draw.outline(ray).thickness(THICKNESS).align(align).color(Color::MAGENTA);
        Draw.outline(ray).thickness(0.004).color(Color::WHITE);
        let line = Line::new(vec2(0., -0.75), vec2(1., -0.7));
        Draw.outline(line).thickness(THICKNESS).align(align).color(Color::CYAN);
        Draw.outline(line).thickness(0.004).color(Color::WHITE);

        text.clear();
        let _ = write!(text, "align: {align:.2} (move the mouse left and right)");
        Draw.text(text.as_str()).pos(vec2(WORLD.pos.x + 0.08, -0.93)).size(0.045).color(Color::GRAY);
    }
}
