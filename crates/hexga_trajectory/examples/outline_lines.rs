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
        DrawOutline::new(segment).with_thickness(THICKNESS).with_align(align).with_color(Color::ORANGE).draw();
        DrawOutline::new(segment).with_thickness(0.004).with_color(Color::WHITE).draw();
        let tickness = Tickness::new(Segment::new(vec2(0.2, 0.75), vec2(0.7, 0.65)), THICKNESS / 2.);
        tickness.with_color(Color::rgb(0.3, 0.5, 1.)).draw();
        let tickness = Tickness::new(Segment::new(vec2(0.9, 0.75), vec2(1.4, 0.65)), THICKNESS / 2.);
        DrawOutline::from_tickness(tickness).with_align(align).with_color(Color::rgb(0.3, 0.5, 1.)).draw();
        DrawOutline::new(tickness.value).with_thickness(0.004).with_color(Color::WHITE).draw();

        // An open trajectory: going right, its normal is up.
        DrawOutline::new(Curve::new(&wave)).with_thickness(THICKNESS).with_align(align).with_color(Color::rgb(0.3, 1., 0.5)).draw();
        DrawOutline::new(Curve::new(&wave)).with_thickness(0.004).with_color(Color::WHITE).draw();

        // A ray, to the edge of the window, and a line, from one edge to the other.
        let ray = Ray::new(vec2(-1.4, -0.4), vec2(-0.4, -0.25));
        DrawOutline::new(ray).with_thickness(THICKNESS).with_align(align).with_color(Color::MAGENTA).draw();
        DrawOutline::new(ray).with_thickness(0.004).with_color(Color::WHITE).draw();
        let line = Line::new(vec2(0., -0.75), vec2(1., -0.7));
        DrawOutline::new(line).with_thickness(THICKNESS).with_align(align).with_color(Color::CYAN).draw();
        DrawOutline::new(line).with_thickness(0.004).with_color(Color::WHITE).draw();

        text.clear();
        let _ = write!(text, "align: {align:.2} (move the mouse left and right)");
        DrawText::new(text.as_str(), vec2(WORLD.pos.x + 0.08, -0.93), 0.045).with_color(Color::GRAY).draw();
    }
}
