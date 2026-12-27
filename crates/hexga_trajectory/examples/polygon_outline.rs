//! The outline of polygons: a closed [`Trajectory`] ([`Trajectory::polygon`]) drawn with [`DrawOutline`].
//!
//! - Each column turns its corners in its own way ([`TrajectoryCorner`]): sharp, round, curve, bevel.
//! - First row: a star, its general corner for all of its points.
//! - Second row: an arrow. One of its points has its own corner ([`TrajectoryPoint::with_corner`], in yellow), whatever the general one.
//! - Third row: an open line, and the outline outside or inside of the edges ([`DrawOutline::with_align`]).
//!
//! The corners get bigger, then smaller: when they are too big for the edges, they share them.
//!
//! Run with `cargo run -p hexga_trajectory --example polygon_outline`
use hexga_engine::prelude::*;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);
const NAMES: [&str; 4] = ["sharp", "round", "curve", "bevel"];
const LINE: float = 0.014;

#[hexga_engine::main]
async fn main() {
    let star: Vec<Vec2> = (0..10).map(|i| (0.25 + i as float / 10.).turn().to_vec2(if i % 2 == 0 { 0.26 } else { 0.12 })).collect();
    let arrow = [vec2(0.28, 0.), vec2(0.05, 0.22), vec2(0.05, 0.09), vec2(-0.28, 0.09), vec2(-0.28, -0.09), vec2(0.05, -0.09), vec2(0.05, -0.22)];
    let zigzag = [vec2(-0.32, -0.08), vec2(-0.16, 0.08), vec2(0., -0.08), vec2(0.16, 0.08), vec2(0.32, -0.08)];
    let house = [vec2(-0.12, -0.12), vec2(0.12, -0.12), vec2(0.12, 0.04), vec2(0., 0.14), vec2(-0.12, 0.04)];
    let mut time: float = 1.;

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);

        let size = 0.045 - 0.045 * time.cos();
        let corners = [TrajectoryCorner::Sharp, TrajectoryCorner::Round(size), TrajectoryCorner::Curve(size), TrajectoryCorner::Bevel(size)];
        for (i, (corner, name)) in corners.into_iter().zip(NAMES).enumerate() {
            let x = WORLD.pos.x + WORLD.size.x * (i as float + 0.5) / 4.;
            let blue = Color::rgb(0.4, 0.6, 1.);
            DrawText::new(name, vec2(x - 0.32, 0.88), 0.06).with_color(Color::GRAY).draw();

            let polygon = Trajectory::polygon(star.iter().map(|pos| *pos + vec2(x, 0.55))).with_corner(corner);
            DrawOutline::new(&polygon).with_thickness(LINE).with_color(blue).draw();

            // Its tip is always round.
            let tip = TrajectoryCorner::Round(0.06);
            let mut polygon = Trajectory::polygon(arrow.map(|pos| pos + vec2(x, 0.))).with_corner(corner);
            polygon.points_mut()[0].corner = Some(tip);
            DrawOutline::new(&polygon).with_thickness(LINE).with_color(blue).draw();
            DrawCircle::new(polygon.points()[0].pos, 0.014).with_color(Color::YELLOW).draw();

            let line = Trajectory::from_points(zigzag.map(|pos| pos + vec2(x, -0.4))).with_corner(corner);
            DrawOutline::new(&line).with_thickness(LINE).with_color(blue).draw();

            for (align, dx) in [(1., -0.18), (-1., 0.18)] {
                let polygon = Trajectory::polygon(house.map(|pos| pos + vec2(x + dx, -0.76))).with_corner(corner);
                DrawOutline::new(&polygon).with_thickness(LINE * 2.5).with_align(align).with_color(Color::rgb(0.3, 0.4, 0.6)).draw();
                DrawOutline::new(&polygon).with_thickness(0.004).with_color(Color::WHITE).draw();
            }
        }
    }
}
