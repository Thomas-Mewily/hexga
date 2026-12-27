//! The corners of a polygon, one by one: a general [`TrajectoryCorner`], and the points with their own one.
//!
//! - Left click on a point: it gets the current corner. If it already has its own one: the next kind (sharp, round, curve, bevel).
//! - Right click on a point: its own corner is removed, it turns like the general one again.
//! - Drag a point to move it.
//!
//! The general corner and the current one are chosen on the right, with their size.
//!
//! Run with `cargo run -p hexga_trajectory --example polygon_corners`
use hexga_engine::prelude::*;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);
/// The ui, on the right.
const PANEL: Rect2 = rect2(16. / 9. - 1., -0.97, 0.97, 1.94);
/// How close to a point a click is on it.
const REACH: float = 0.07;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Sharp,
    Round,
    Curve,
    Bevel,
}
impl Kind {
    const CHOICES: [(Kind, &str); 4] = [(Kind::Sharp, "Sharp"), (Kind::Round, "Round"), (Kind::Curve, "Curve"), (Kind::Bevel, "Bevel")];

    fn corner(self, size: float) -> TrajectoryCorner {
        match self {
            Kind::Sharp => TrajectoryCorner::Sharp,
            Kind::Round => TrajectoryCorner::Round(size),
            Kind::Curve => TrajectoryCorner::Curve(size),
            Kind::Bevel => TrajectoryCorner::Bevel(size),
        }
    }
    fn next(self) -> Self {
        match self {
            Kind::Sharp => Kind::Round,
            Kind::Round => Kind::Curve,
            Kind::Curve => Kind::Bevel,
            Kind::Bevel => Kind::Sharp,
        }
    }
    fn color(self) -> Color {
        match self {
            Kind::Sharp => Color::rgb(1., 0.45, 0.4),
            Kind::Round => Color::rgb(0.45, 0.9, 0.5),
            Kind::Curve => Color::rgb(0.45, 0.7, 1.),
            Kind::Bevel => Color::rgb(1., 0.8, 0.3),
        }
    }
}
impl From<TrajectoryCorner> for Kind {
    fn from(corner: TrajectoryCorner) -> Self {
        match corner {
            TrajectoryCorner::Sharp => Kind::Sharp,
            TrajectoryCorner::Round(_) => Kind::Round,
            TrajectoryCorner::Curve(_) => Kind::Curve,
            TrajectoryCorner::Bevel(_) => Kind::Bevel,
        }
    }
}

/// The left button is down on a point: a click, or a drag once it moved.
struct Grab {
    point: usize,
    start: Vec2,
    moved: bool,
}

#[hexga_engine::main]
async fn main() {
    let mut polygon = Trajectory::polygon([vec2(-1.5, -0.65), vec2(-1.3, 0.35), vec2(-0.95, 0.05), vec2(-0.6, 0.75), vec2(0.45, 0.6), vec2(0.1, 0.1), vec2(0.55, -0.7), vec2(-0.5, -0.4)]);
    let (mut general, mut general_size): (Kind, float) = (Kind::Round, 0.1);
    let (mut current, mut current_size): (Kind, float) = (Kind::Curve, 0.3);
    let mut grab: Option<Grab> = None;

    loop {
        AppLoop.next_frame().await;
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);

        polygon.set_corner(general.corner(general_size));
        let mouse = Input.mouse_pos_world();
        // Not through the ui.
        let hovered = match Draw.with_ui(|ui| ui.memory.is_hovered()) {
            true => None,
            false => polygon.points().iter().position(|point| (point.pos - mouse).length() < REACH),
        };
        if Input.is_pressed(MouseButton::Left) {
            grab = hovered.map(|point| Grab { point, start: mouse, moved: false });
        }
        if let Some(grabbed) = &mut grab {
            grabbed.moved |= (mouse - grabbed.start).length() > 0.02;
            let point = &mut polygon.points_mut()[grabbed.point];
            if grabbed.moved {
                point.pos = mouse;
            }
            if !Input.is_down(MouseButton::Left) {
                if !grabbed.moved {
                    point.corner = Some(match point.corner {
                        None => current.corner(current_size),
                        // `Sharp` has no size: the current one.
                        Some(corner) => Kind::from(corner).next().corner(corner.size().unwrap_or(current_size)),
                    });
                }
                grab = None;
            }
        }
        if let Some(i) = hovered.filter(|_| Input.is_pressed(MouseButton::Right)) {
            polygon.points_mut()[i].corner = None;
        }

        DrawPolygon::new(&polygon).with_color(Color::rgb(0.16, 0.22, 0.36)).draw();
        // Its points, without the corners.
        let points: Vec<Vec2> = polygon.points().iter().map(|point| point.pos).collect();
        DrawOutline::new(&points).with_thickness(0.003).with_color(Color::rgba(1., 1., 1., 0.25)).draw();
        DrawOutline::new(&polygon).with_thickness(0.014).with_color(Color::rgb(0.75, 0.85, 1.)).draw();
        for (i, point) in polygon.points().iter().enumerate() {
            let kind = point.corner.map(Kind::from);
            let radius = if hovered == Some(i) { 0.03 } else { 0.022 };
            // Full with its own corner, empty with the general one.
            match kind {
                Some(kind) => DrawCircle::new(point.pos, radius).with_color(kind.color()).draw(),
                None => DrawOutline::new(Circle::new(point.pos, radius)).with_thickness(0.007).with_color(Color::WHITE).draw(),
            }
            if let Some(kind) = kind {
                let (_, name) = Kind::CHOICES[kind as usize];
                DrawText::new(name, point.pos + vec2(0.04, 0.03), 0.05).with_color(kind.color()).draw();
            }
        }
        DrawText::new("left click: set the current corner, then the next one. Right click: remove it. Drag: move", vec2(WORLD.pos.x + 0.05, 0.9), 0.045).with_color(Color::GRAY).draw();

        let ui = &mut Draw;
        ui.ui_place_next(PANEL);
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        for (title, kind, size) in [("General corner", &mut general, &mut general_size), ("Current corner (left click)", &mut current, &mut current_size)] {
            panel.ui_title(title);
            panel.ui_id((title, "kind")).ui_radios(kind, &Kind::CHOICES, UiChoiceLook::Button);
            panel.ui_text(match *kind {
                Kind::Sharp => "No size".to_string(),
                Kind::Round => format!("Radius: {size:.2}"),
                Kind::Curve | Kind::Bevel => format!("Distance: {size:.2}"),
            });
            panel.ui_id((title, "size")).ui_slider(size, 0. ..=1.);
        }
        panel.ui_separator();
        if panel.ui_button("Remove all the own corners").is_clicked() {
            for point in polygon.points_mut() {
                point.corner = None;
            }
        }
    }
}
