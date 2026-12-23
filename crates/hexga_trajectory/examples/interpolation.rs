//! The interpolations of a [`Trajectory`]: the same points, joined in 9 ways.
//!
//! - Linear: straight lines. Step: it waits at a point, then jumps to the next one.
//! - Axis: one axis after the other ([`AxisOrder`]): `x` then `y`, the other way, the longest one first, the shortest one first,
//!   or the axis with the most left to go at each moment (a staircase).
//! - Catmull-Rom: a curve through every point. B-spline: a smoother curve, pulled toward the points without going through them.
//!
//! On each one, a dot goes back and forth (ping-pong, see [`IteratorStep::ping_pong`]), with its tangent (red) and its normal
//! (green, the tangent turned left).
//!
//! Run with `cargo run -p hexga_engine --example trajectory_interpolation`
use hexga_engine::prelude::*;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`. The aspect ratio is kept, so the curves aren't stretched.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);

/// The points, from `(0, 0)` to `(1, 1)` in a panel.
const POINTS: [Vec2; 5] = [vec2(0.08, 0.2), vec2(0.3, 0.8), vec2(0.5, 0.3), vec2(0.72, 0.85), vec2(0.92, 0.15)];

/// How long a dot takes to go from one end to the other.
const DURATION: float = 3.;

#[hexga_engine::main]
async fn main() {
    let interpolations = [
        ("linear", TrajectoryInterpolation::Linear),
        ("step", TrajectoryInterpolation::Step),
        ("catmull-rom", TrajectoryInterpolation::CatmullRom),
        ("axis: x then y", TrajectoryInterpolation::Axis(AxisOrder::Forward)),
        ("axis: y then x", TrajectoryInterpolation::Axis(AxisOrder::Backward)),
        ("b-spline", TrajectoryInterpolation::BSpline),
        ("axis: longest first", TrajectoryInterpolation::Axis(AxisOrder::LongestFirst)),
        ("axis: shortest first", TrajectoryInterpolation::Axis(AxisOrder::ShortestFirst)),
        ("axis: most left first", TrajectoryInterpolation::Axis(AxisOrder::LongestLeft)),
    ];
    // A panel for each one, 3 by 3.
    let cell = WORLD.size / 3.;
    let panels: [Rect2; 9] = std::array::from_fn(|i| {
        let (column, row) = ((i % 3) as float, (i / 3) as float);
        let pos = vec2(WORLD.pos.x + column * cell.x, WORLD.pos.y + WORLD.size.y - (row + 1.) * cell.y);
        Rect2::new(pos + cell * vec2(0.1, 0.12), cell * vec2(0.8, 0.7))
    });
    let trajectories: [Trajectory; 9] = std::array::from_fn(|i| {
        let panel = panels[i];
        Trajectory::from_points(POINTS.map(|p| panel.pos + p * panel.size)).with_interpolation(interpolations[i].1)
    });
    // Going back and forth along each one.
    let mut walks = trajectories.each_ref().map(|trajectory| trajectory.walk().ping_pong());

    loop {
        let frame = AppLoop.next_frame().await;
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);

        for (i, trajectory) in trajectories.iter().enumerate() {
            let panel = panels[i];
            DrawText::new(interpolations[i].0, panel.pos + vec2(0., panel.size.y + 0.04), 0.05).with_color(Color::GRAY).draw();
            DrawOutline::new(Curve::new(trajectory)).with_thickness(0.008).with_color(Color::rgb(0.4, 0.6, 1.)).draw();
            for p in trajectory.points() {
                DrawCircle::new(p.pos, 0.015).with_color(Color::WHITE).draw();
            }

            let walk = &mut walks[i];
            let length = trajectory.lap_length();
            walk.next_step(length * frame.dt.secs() / DURATION);
            let sample = walk.iter.sample();
            DrawLine::new(sample.pos, sample.pos + sample.tangent * 0.12).with_thickness(0.01).with_color(Color::RED).draw();
            DrawLine::new(sample.pos, sample.pos + sample.normal() * 0.12).with_thickness(0.01).with_color(Color::GREEN).draw();
            DrawCircle::new(sample.pos, 0.025).with_color(Color::YELLOW).draw();
        }
    }
}
