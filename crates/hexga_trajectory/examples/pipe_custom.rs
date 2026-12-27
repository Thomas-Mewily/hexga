//! A pipe to customise, point by point: its elbows, and where it goes at each point. See the example `pipe` for the simplest one.
//!
//! - The whole image of the pipe (its start, its middle, its end) is repeated along the path with a single [`DrawAlong::whole`]: the
//!   joints are an end next to a start.
//! - The pipe goes in straight lines with elbows ([`TrajectoryCorner`]), one axis at a time, or along a smooth curve
//!   ([`TrajectoryInterpolation`]). It can be closed.
//! - Drag a point to move it. Click it to select it: its own options are on the right.
//! - A point can have its own elbow ([`TrajectoryPoint::corner`]), and its own way to the next one
//!   ([`TrajectoryPoint::interpolation`]).
//! - Along a curve, a point can have a tangent ([`TrajectoryPoint::tangent`]): drag its arrow, to choose where the pipe goes there and
//!   how strongly.
//!
//! Run with `cargo run -p hexga_trajectory --example pipe_custom`
use hexga_engine::prelude::*;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);
/// The ui, on the right.
const PANEL: Rect2 = rect2(16. / 9. - 1., -0.97, 0.97, 1.94);
/// More of it, at the top.
const BAR: Rect2 = rect2(-16. / 9. + 0.03, 0.85, 2.5, 0.12);
/// How close to a point (or an arrow) a click is on it.
const REACH: float = 0.07;
/// The arrow of a tangent is shorter than it, to stay near its point.
const ARROW: float = 0.35;

const WAYS: [(TrajectoryInterpolation, &str); 3] = [(TrajectoryInterpolation::Linear, "Lines"), (TrajectoryInterpolation::AXIS, "Axes"), (TrajectoryInterpolation::CatmullRom, "Curve")];

#[derive(Clone, Copy, PartialEq)]
enum Elbow {
    Sharp,
    Round,
    Curve,
    Bevel,
}
impl Elbow {
    const CHOICES: [(Elbow, &str); 4] = [(Elbow::Sharp, "Sharp"), (Elbow::Round, "Round"), (Elbow::Curve, "Curve"), (Elbow::Bevel, "Bevel")];
}

/// The kind and the size of a corner. `Sharp` has no size: `size` is kept for the next kind.
fn edit_corner(ui: &mut Draw, corner: &mut TrajectoryCorner, size: &mut float) {
    let mut elbow = match corner {
        TrajectoryCorner::Sharp => Elbow::Sharp,
        TrajectoryCorner::Round(_) => Elbow::Round,
        TrajectoryCorner::Curve(_) => Elbow::Curve,
        TrajectoryCorner::Bevel(_) => Elbow::Bevel,
    };
    ui.ui_radios(&mut elbow, &Elbow::CHOICES, UiChoiceLook::Button);
    ui.ui_slider(size, 0. ..=0.6);
    *corner = match elbow {
        Elbow::Sharp => TrajectoryCorner::Sharp,
        Elbow::Round => TrajectoryCorner::Round(*size),
        Elbow::Curve => TrajectoryCorner::Curve(*size),
        Elbow::Bevel => TrajectoryCorner::Bevel(*size),
    };
}

#[derive(Clone, Copy, PartialEq)]
enum Handle {
    Point(usize),
    Tangent(usize),
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("../../experimental/hexga_engine/asset", "experimental/hexga_engine/asset");
    let pipe = Texture::load("experimental/hexga_engine/asset/pipe").expect("failed to read the pipe");

    let mut path = Trajectory::from_points([vec2(-1.55, 0.6), vec2(-0.9, 0.6), vec2(-0.9, -0.1), vec2(-1.4, -0.65), vec2(-0.2, -0.65), vec2(-0.2, 0.35), vec2(0.55, 0.6)]).with_corner(TrajectoryCorner::Round(0.2));
    path.points_mut()[1].corner = Some(TrajectoryCorner::Bevel(0.2));
    // The end of the pipe is a curve, leaving its last elbow to the left.
    path.points_mut()[5] = TrajectoryPoint::new(vec2(-0.2, 0.35)).with_interpolation(TrajectoryInterpolation::CatmullRom).with_tangent(vec2(-0.1, 0.9));
    path.points_mut()[6].tangent = Some(vec2(0.2, -1.));

    let mut general_size: float = 0.2;
    let mut own_size: float = 0.2;
    let mut thickness: float = 0.16;
    let mut stretch: float = 1.;
    let (mut triangles, mut line) = (false, false);
    let mut selected: usize = 1;
    let mut dragged: Option<Handle> = None;

    loop {
        AppLoop.next_frame().await;
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);

        // The points, and the arrow of the tangents.
        let mouse = Input.mouse_pos_world();
        if Input.is_pressed(MouseButton::Left) && !Draw.with_ui(|ui| ui.memory.is_hovered()) {
            let arrow = |point: &TrajectoryPoint| point.tangent.is_some_and(|tangent| (point.pos + tangent * ARROW - mouse).length() < REACH);
            let points = path.points();
            let tangent = points.iter().position(arrow).map(Handle::Tangent);
            dragged = tangent.or_else(|| points.iter().position(|point| (point.pos - mouse).length() < REACH).map(Handle::Point));
            if let Some(Handle::Point(i) | Handle::Tangent(i)) = dragged {
                selected = i;
                own_size = points[i].corner.and_then(TrajectoryCorner::size).unwrap_or(own_size);
            }
        }
        if !Input.is_down(MouseButton::Left) {
            dragged = None;
        }
        match dragged {
            Some(Handle::Point(i)) => path.points_mut()[i].pos = mouse,
            Some(Handle::Tangent(i)) => {
                let point = &mut path.points_mut()[i];
                point.tangent = Some((mouse - point.pos) / ARROW);
            }
            None => {}
        }

        // The image has 3 square parts.
        let along = DrawAlong::whole(&path, thickness);
        along.with_texture_every(thickness * 3. * stretch, &pipe).with(Sampler::NEAREST.with_address(SamplerAddress::Repeat)).draw();
        if triangles {
            DrawWireframe::new(along).with_triangles(true).draw();
        }
        if line {
            DrawOutline::new(&path).with_thickness(0.005).with_color(Color::rgba(1., 1., 1., 0.6)).draw();
        }
        for (i, point) in path.points().iter().enumerate() {
            if let Some(tangent) = point.tangent {
                let tip = point.pos + tangent * ARROW;
                DrawLine::new(point.pos, tip).with_thickness(0.008).with_color(Color::rgb(0.4, 1., 0.6)).draw();
                DrawCircle::new(tip, 0.02).with_color(Color::rgb(0.4, 1., 0.6)).draw();
            }
            let own = point.corner.is_some() || point.interpolation.is_some();
            DrawCircle::new(point.pos, 0.024).with_color(if own { Color::rgb(1., 0.7, 0.3) } else { Color::WHITE }).draw();
            if i == selected {
                DrawOutline::new(Circle::new(point.pos, 0.04)).with_thickness(0.008).with_color(Color::YELLOW).draw();
            }
        }

        let ui = &mut Draw;
        {
            ui.ui_place_next(BAR);
            let mut bar = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
            let width = UiVec::new(UiFloat::value(bar.rect().size.x / 5.1), UiFloat::ZERO);
            let mut closed = path.is_closed();
            for (on, name) in [(&mut closed, "Closed"), (&mut triangles, "Triangles"), (&mut line, "Line")] {
                bar.ui_set_next_size(width);
                bar.ui_checkbox(on, name);
            }
            path.set_closed(closed);
            bar.ui_set_next_size(width);
            if bar.ui_button("Add").is_clicked() {
                // In the middle of the way to the next one, or after the end.
                let points = path.points_mut();
                let pos = match points.get(selected + 1) {
                    Some(next) => (points[selected].pos + next.pos) / 2.,
                    None => points[selected].pos + vec2(0.15, -0.15),
                };
                selected += 1;
                points.insert(selected, TrajectoryPoint::new(pos));
            }
            bar.ui_set_next_size(width);
            if bar.ui_button("Remove").is_clicked() && path.points().len() > 2 {
                path.points_mut().remove(selected);
                selected = Ord::min(selected, path.points().len() - 1);
            }
        }
        ui.ui_place_next(PANEL);
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Pipe");
        let mut way = path.interpolation();
        if panel.ui_id("way").ui_radios(&mut way, &WAYS, UiChoiceLook::Button).value {
            path.set_interpolation(way);
        }
        let mut corner = path.corner();
        edit_corner(panel.ui_id("corner"), &mut corner, &mut general_size);
        path.set_corner(corner);
        panel.ui_text("Thickness");
        panel.ui_slider(&mut thickness, 0.04..=0.3);
        panel.ui_text("Length of a part");
        panel.ui_slider(&mut stretch, 0.4..=3.);

        panel.ui_title(ui_format!("Point {}", selected + 1));
        let is_last = selected + 1 == path.points().len();
        let default_tangent = {
            // Along the pipe, as far as the next point.
            let points = path.points();
            let (before, after) = (points[selected.saturating_sub(1)].pos, points[Ord::min(selected + 1, points.len() - 1)].pos);
            (after - before) / if selected == 0 || is_last { 1. } else { 2. }
        };
        let point = &mut path.points_mut()[selected];

        let mut own_corner = point.corner.is_some();
        panel.ui_checkbox(&mut own_corner, "Its own elbow");
        match own_corner {
            true => {
                let mut own = point.corner.unwrap_or(TrajectoryCorner::Round(own_size));
                edit_corner(panel.ui_id("own corner"), &mut own, &mut own_size);
                point.corner = Some(own);
            }
            false => point.corner = None,
        }
        let mut own_way = point.interpolation.is_some();
        panel.ui_checkbox(&mut own_way, "Its own way to the next");
        match own_way {
            true => {
                let mut own = point.interpolation.unwrap_or(way);
                panel.ui_id("own way").ui_radios(&mut own, &WAYS, UiChoiceLook::Button);
                point.interpolation = Some(own);
            }
            false => point.interpolation = None,
        }
        let mut tangent = point.tangent.is_some();
        panel.ui_checkbox(&mut tangent, "Tangent (along a curve)");
        point.tangent = tangent.then(|| point.tangent.unwrap_or(default_tangent));
    }
}
