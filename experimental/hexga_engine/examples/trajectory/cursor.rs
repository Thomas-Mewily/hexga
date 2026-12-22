//! What a trajectory can tell: the closest point to the mouse, a cursor that follows it, laps and teleports.
//!
//! - The loop (a closed Catmull-Rom curve) goes on forever ([`Laps::FOREVER`]): a dot goes around it, counting its laps.
//! - The closest point of the loop to the mouse ([`ITrajectory::nearest`]): its distance, and its coef (from 0 to 1 on a lap).
//! - A [`TrajectoryCursor`] goes toward it, never faster than its speed, by the shorter way around.
//! - Below, an open trajectory with a teleport: after its third point, it is at another point at once (a dashed line shows
//!   the jump). It is gone 3 times ([`Laps::Times`]), then it stops.
//!
//! Run with `cargo run -p hexga_engine --example trajectory_cursor`
use hexga_engine::prelude::*;
use std::fmt::Write;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);

#[hexga_engine::main]
async fn main() {
    let ring = Trajectory::from_points([vec2(-1.2, 0.2), vec2(-0.6, 0.85), vec2(0.4, 0.7), vec2(1.3, 0.75), vec2(1.1, 0.0), vec2(0.2, 0.15), vec2(-0.5, -0.1)])
        .with_interpolation(TrajectoryInterpolation::CatmullRom)
        .with_closed(true)
        .with_laps(Laps::FOREVER);
    let jumpy = Trajectory::from_points([
        TrajectoryPoint::new(vec2(-1.5, -0.75)),
        TrajectoryPoint::new(vec2(-1.0, -0.4)),
        TrajectoryPoint::new(vec2(-0.4, -0.7)).with_teleport(vec2(0.3, -0.35)),
        TrajectoryPoint::new(vec2(0.9, -0.75)),
        TrajectoryPoint::new(vec2(1.5, -0.4)),
    ])
    .with_laps(Laps::Times(3));

    let mut around = TrajectoryCursor::new(0.);
    let mut follower = TrajectoryCursor::new(0.);
    let mut jumper = TrajectoryCursor::new(0.);
    // Written again each frame, without allocating.
    let mut text = String::new();

    loop {
        let frame = AppLoop.next_frame().await;
        let dt = frame.dt.secs();
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);
        let mouse = Input.mouse_pos_world();

        // The loop, and the dot going around it.
        DrawOutline::new(Curve::new(&ring)).with_thickness(0.012).with_color(Color::rgb(0.4, 0.6, 1.)).draw();
        around.advance(&ring, 0.6 * dt);
        let sample = around.sample(&ring);
        DrawLine::new(sample.pos, sample.pos + sample.tangent * 0.15).with_thickness(0.012).with_color(Color::RED).draw();
        DrawLine::new(sample.pos, sample.pos + sample.normal() * 0.15).with_thickness(0.012).with_color(Color::GREEN).draw();
        DrawCircle::new(sample.pos, 0.03).with_color(Color::YELLOW).draw();

        // The closest point to the mouse, and the cursor going toward it.
        let nearest = ring.nearest(mouse);
        DrawLine::new(mouse, nearest.sample.pos).with_thickness(0.006).with_color(Color::GRAY).draw();
        DrawCircle::new(nearest.sample.pos, 0.02).with_color(Color::WHITE).draw();
        follower.move_toward(&ring, mouse, 0.8 * dt);
        DrawCircle::new(follower.pos(&ring), 0.04).with_color(Color::ORANGE).draw();

        // The open one, with its teleport, gone 3 times.
        DrawOutline::new(Curve::new(&jumpy)).with_thickness(0.012).with_color(Color::rgb(0.6, 1., 0.6)).draw();
        let points = jumpy.points();
        if let Some(teleport) = points[2].teleport {
            DashedLine::new(Segment::new(points[2].pos, teleport)).with_thickness(0.006).with_dash(0.03, 0.03).with_color(Color::GRAY).draw();
        }
        jumper.advance(&jumpy, 0.9 * dt);
        if jumper.is_at_end(&jumpy) && Input.is_pressed(MouseButton::Left) {
            jumper = TrajectoryCursor::new(0.);
        }
        DrawCircle::new(jumper.pos(&jumpy), 0.035).with_color(Color::CYAN).draw();

        let lap = (around.distance / ring.lap_length()).floor() + 1.;
        let jumps = (jumper.distance / jumpy.lap_length()).floor().min(2.) + 1.;
        let done = if jumper.is_at_end(&jumpy) { "done, click to start again" } else { "going" };
        text.clear();
        let _ = write!(
            text,
            "loop: lap {lap}, closest point to the mouse: coef {:.2}, {:.2} away\nbelow: lap {jumps} of 3, {done}",
            ring.coef_of(mouse),
            nearest.distance_to
        );
        DrawText::new(text.as_str(), vec2(WORLD.pos.x + 0.08, -0.88), 0.045).with_color(Color::GRAY).draw();
    }
}
