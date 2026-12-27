//! Polygons filled with a uniform color ([`DrawPolygon`]), convex or not.
//!
//! - Anything with an outline can be filled: the points of an array, a polygon with its corners, a closed curve, a circle.
//! - "Triangles" shows how they are cut. The slider changes their corners.
//!
//! Run with `cargo run -p hexga_trajectory --example polygon_fill`
use hexga_engine::prelude::*;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);

#[hexga_engine::main]
async fn main() {
    // Around the origin, about 0.35 wide on each side.
    let star: Vec<Vec2> = (0..10).map(|i| (0.25 + i as float / 10.).turn().to_vec2(if i % 2 == 0 { 0.36 } else { 0.15 })).collect();
    let cross = [(1, 3), (1, 1), (3, 1), (3, -1), (1, -1), (1, -3), (-1, -3), (-1, -1), (-3, -1), (-3, 1), (-1, 1), (-1, 3)].map(|(x, y)| vec2(x as float, y as float) * 0.11);
    let comb = [vec2(-0.35, -0.3), vec2(0.35, -0.3), vec2(0.35, 0.3), vec2(0.21, 0.3), vec2(0.21, -0.1), vec2(0.07, -0.1), vec2(0.07, 0.3), vec2(-0.07, 0.3), vec2(-0.07, -0.1), vec2(-0.21, -0.1), vec2(-0.21, 0.3), vec2(-0.35, 0.3)];
    let hook = [vec2(-0.3, -0.33), vec2(0.3, -0.33), vec2(0.3, 0.33), vec2(-0.1, 0.33), vec2(-0.1, 0.12), vec2(0.08, 0.12), vec2(0.08, -0.12), vec2(-0.3, -0.12)];
    let blob = [vec2(0.35, 0.05), vec2(0.1, 0.12), vec2(0., 0.34), vec2(-0.12, 0.08), vec2(-0.36, -0.05), vec2(-0.1, -0.12), vec2(0.05, -0.33), vec2(0.12, -0.08)];
    let mut size: float = 0.05;
    let mut triangles = false;

    loop {
        AppLoop.next_frame().await;
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);

        let at = |column: usize, row: usize| vec2(-1.25 + column as float * 0.85, 0.42 - row as float * 0.85);
        let round = TrajectoryCorner::Round(size);
        let polygons = [
            (Trajectory::polygon(star.iter().map(|pos| *pos + at(0, 0))).with_corner(round), Color::rgb(1., 0.75, 0.25)),
            (Trajectory::polygon(cross.map(|pos| pos + at(1, 0))).with_corner(round), Color::rgb(0.9, 0.35, 0.35)),
            (Trajectory::polygon(comb.map(|pos| pos + at(2, 0))).with_corner(round), Color::rgb(0.4, 0.75, 0.5)),
            (Trajectory::polygon(hook.map(|pos| pos + at(3, 0))).with_corner(round), Color::rgb(0.35, 0.6, 1.)),
            // A closed curve through its points.
            (Trajectory::polygon(blob.map(|pos| pos + at(0, 1))).with_interpolation(TrajectoryInterpolation::CatmullRom), Color::rgb(0.7, 0.45, 0.95)),
            // Bevels, a side of the comb.
            (Trajectory::polygon(comb.map(|pos| pos * vec2(1., -1.) + at(1, 1))).with_corner(TrajectoryCorner::Bevel(size)), Color::rgb(0.3, 0.75, 0.8)),
        ];
        for (polygon, color) in &polygons {
            let fill = DrawPolygon::new(polygon);
            fill.with_color(*color).draw();
            if triangles {
                DrawWireframe::new(fill).with_triangles(true).draw();
            }
        }
        // Without a trajectory: only its points, or any shape with an outline.
        let points = hook.map(|pos| pos * vec2(-1., 1.) + at(2, 1));
        let circle = Circle::new(at(3, 1), 0.33);
        DrawPolygon::new(&points).with_color(Color::rgb(0.95, 0.55, 0.3)).draw();
        DrawPolygon::new(circle).with_color(Color::rgb(0.6, 0.65, 0.75)).draw();
        if triangles {
            DrawWireframe::new(DrawPolygon::new(&points)).with_triangles(true).draw();
            DrawWireframe::new(DrawPolygon::new(circle)).with_triangles(true).draw();
        }

        let ui = &mut Draw;
        ui.ui_place_next(rect2(WORLD.pos.x + 0.05, 0.86, 1.6, 0.11));
        let mut options = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        options.ui_set_next_size(UiVec::new(UiFloat::value(0.45), UiFloat::ZERO));
        options.ui_checkbox(&mut triangles, "Triangles");
        options.ui_slider(&mut size, 0. ..=0.3);
    }
}
