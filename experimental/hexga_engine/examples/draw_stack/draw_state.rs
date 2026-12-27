//! Draws shapes of `hexga_math` directly, with the current color and thickness: they are stacks, changed by drawing a color, or with
//! [`DrawPush`], [`DrawPop`], [`DrawDup`], and [`DrawWith`]. Then lines made of dashes, and sizes that depend on the screen.
//!
//! - Resize the window: the frame around the view is always 12 pixels thick, and the blue square has the same size on the screen.
//!
//! Run with `cargo run -p hexga_engine --example draw_state`
use hexga_engine::graphics::drawable::prelude::*;
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("Draw state".to_string());
    loop {
        AppLoop.next_frame().await;
        let focused = Draw.focus(Rect2::ASPECT_16_9);
        Draw.shape((Color::rgb(0.005, 0.006, 0.012), focused.got, LineThickness(0.08)));

        // A line and a ray go up to the sides of the window. The bounds: a ring for an end that continues, else a disk.
        let line = Line2::new(vec2(1., 7.4), vec2(4., 8.));
        let ray = Ray2::new(vec2(1., 6.2), vec2(4., 6.8));
        let segment = Segment2::new(vec2(1., 5.), vec2(4., 5.6));
        Draw.shape((Color::RED, line, line.start_bound(), line.end_bound()));
        Draw.shape((Color::YELLOW, ray, ray.start_bound(), ray.end_bound()));
        Draw.shape((Color::GREEN, segment, segment.start_bound(), segment.end_bound()));

        // Filled, or only the edges.
        let triangle = Triangle::<Vec2>::new(vec2(0., 0.), vec2(1.6, 0.), vec2(0.8, 1.4));
        let shapes = [vec2(6., 5.), vec2(8.2, 5.)].map(|offset| Triangle::from_array(triangle.points.map(|point| point + offset)));
        Draw.shape((Color::ORANGE, shapes[0], DrawOutline::new(shapes[1])));
        Draw.shape((Color::CYAN, DrawOutline::new(Circle::new(vec2(11.5, 5.7), 0.7)), DrawOutline::new(rect2(12.8, 5., 2., 1.4)).with_thickness(0.2)));

        // The state is restored by a pop. Any color works.
        Draw.set_color(Color::WHITE);
        let bar = |x: float| Segment2::new(vec2(x, 3.2), vec2(x, 4.4));
        Draw.shape((
            bar(1.),
            DrawPush((RgbaU8::RED, LineThickness(0.3))),
            bar(1.6),
            (DrawDup::<Color>::new(), hsla(0.6, 1., 0.5, 1.), bar(2.2), DrawPop::<Color>::new()),
            bar(2.8),
            DrawPop::<(Color, LineThickness)>::new(),
            bar(3.4),
            DrawWith::new(Color::GREEN, bar(3.9)),
        ));
        Draw.shape(bar(4.4));

        // The dashes move from the center, at a quarter of the line for the last two.
        let directions = [DashDirection::Forward, DashDirection::Backward, DashDirection::Outward, DashDirection::Inward];
        for (i, direction) in directions.into_iter().enumerate() {
            let y = 4.2 - i as float * 0.5;
            let center = if i < 2 { 0. } else { 0.25 };
            let line = Segment2::new(vec2(6., y), vec2(15., y));
            Draw.dashed_line().line(line).dash(0.4, 0.2).center(center).moving(direction, 0.5);
            Draw.shape((Color::MAGENTA, LineBound::Included(vec2(6. + 9. * center, y)), Color::WHITE));
        }
        Draw.dashed_line().line(Line2::new(vec2(0., 2.), vec2(16., 2.))).thickness(0.03).color(Color::GRAY);

        // 8% of the smallest side of the monitor, plus one unit of the world on the right for the second one.
        let square = UiVec::splat(UiFloat::monitor_min(0.08));
        let wider = square + vector2(UiFloat::value(1.), UiFloat::ZERO);
        Draw.shape((Color::BLUE, Rect2::new(vec2(1., 0.5), square.to_world()), Rect2::new(vec2(4., 0.5), wider.to_world())));

        let frame = UiFloat::pixel(12.).to_world();
        Draw.outline(focused.got.expand(-frame / 2.)).thickness(frame).color(Color::GRAY);
    }
}
