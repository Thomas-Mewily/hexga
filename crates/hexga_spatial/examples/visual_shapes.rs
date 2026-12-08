//! The distance between the [`Shapes`]: 3 points, 3 rectangles, 3 ellipses (circles at first) and 3 lines (a
//! segment, a ray and a line, with a thickness that can differ at its two ends), of 3 different sizes.
//!
//! - Left click on a shape: selects it, and shows its bounding box (magenta). Drag it to move it.
//! - Drag a handle (the white squares) of the selected shape to edit it: the corners of a rectangle, the two radii of
//!   an ellipse, the two ends of a line. The round handle of an ellipse scales it, keeping its shape (a circle stays
//!   a circle).
//! - Scroll over the selected rectangle or ellipse: scales it around its center. Scroll over an end of the selected
//!   line: changes its thickness at this end. Scroll elsewhere: zooms.
//! - Tab: changes the kind of the selected line: segment, ray, line.
//! - Middle click on a line: changes its kind (segment, ray, line). On one of its ends: toggles this end between
//!   included and unbounded (a hollow handle), the kind follows.
//! - Left mouse button held on the background: drags the view. A click on the background, Right click or Escape:
//!   deselects.
//! - R: resets the scene.
//!
//! The shortest segment from the selected shape to every other shape is drawn, the nearest one in yellow. The shapes
//! overlapping it are tinted red. The window title shows the nearest shape and its distance.
//!
//! `cargo run -p hexga_spatial --example visual_shapes`
use hexga_engine::prelude::*;
use hexga_math::collision::Shapes;

/// A drag shorter than this, in pixels, is a click.
const CLICK_DISTANCE: float = 4.;
/// The distance to grab a shape or a handle, in pixels.
const GRAB_DISTANCE: float = 8.;
/// The half size of a handle, in pixels.
const HANDLE_SIZE: float = 4.;
/// The thickness of an outline or of a distance segment, in pixels.
const LINE_PIXELS: float = 2.;
/// The scale of a rectangle or an ellipse per scroll step.
const SCALE_STEP: float = 1.1;
/// The thickness added to an end of a line per scroll step.
const THICKNESS_STEP: float = 0.1;
/// The smallest size of a rectangle and radius of an ellipse.
const MIN_SIZE: float = 0.1;
/// The number of sides of a drawn circle or ellipse.
const ROUND_SEGMENTS: usize = 48;

type Shape = Shapes<float, 2>;

struct Object {
    shape: Shape,
    /// The number of the shape among the shapes of the same kind, from 1.
    number: usize,
}

impl Object {
    fn name(&self) -> String {
        let kind = match &self.shape {
            Shapes::Point(_) => "Point",
            Shapes::Rectangle(_) => "Rectangle",
            Shapes::Ellipse(e) if e.radius.x == e.radius.y => "Circle",
            Shapes::Ellipse(_) => "Ellipse",
            Shapes::Linear(line) => line_kind_name(&line.value),
        };
        format!("{kind} {}", self.number)
    }

    fn color(&self) -> Color {
        match &self.shape {
            Shapes::Point(_) => Color::rgb(0.9, 0.9, 0.9),
            Shapes::Rectangle(_) => Color::rgb(0.25, 0.5, 0.95),
            Shapes::Ellipse(_) => Color::rgb(0.3, 0.8, 0.4),
            Shapes::Linear(_) => Color::rgb(0.95, 0.6, 0.2),
        }
    }
}

fn segment(from: Vec2, to: Vec2, radius: [float; 2]) -> Shape {
    Shapes::Linear(Tickness { value: LineRange::Segment(Segment { from, to }), radius })
}

/// The scene: 3 shapes of each kind, small, medium and big.
fn scene() -> Vec<Object> {
    let shapes = [
        Shapes::Point(vec2(2., 20.)),
        Shapes::Point(vec2(5., 21.)),
        Shapes::Point(vec2(8., 19.5)),
        Shapes::Rectangle(rect2(14., 19., 1., 1.)),
        Shapes::Rectangle(rect2(18., 18., 3., 2.)),
        Shapes::Rectangle(rect2(25., 16., 6., 4.)),
        Shapes::Ellipse(Ellipse::new(vec2(3., 12.), Vec2::splat(0.5))),
        Shapes::Ellipse(Ellipse::new(vec2(8.5, 12.), Vec2::splat(1.5))),
        Shapes::Ellipse(Ellipse::new(vec2(17., 11.), Vec2::splat(3.))),
        segment(vec2(2., 4.), vec2(6., 6.), [0.1, 0.1]),
        segment(vec2(10., 3.), vec2(16., 6.), [0.3, 0.6]),
        segment(vec2(22., 3.), vec2(32., 8.), [1., 0.4]),
    ];
    shapes
        .into_iter()
        .enumerate()
        .map(|(i, shape)| Object { shape, number: i % 3 + 1 })
        .collect()
}

// ---------- Lines ----------

fn line_kind_name(line: &LineRange<float, 2>) -> &'static str {
    if line.is_segment() {
        "Segment"
    } else if line.is_ray() {
        "Ray"
    } else {
        "Line"
    }
}

/// Segment, then ray, then line, then segment again, keeping both points.
fn cycle_line_kind(line: &mut LineRange<float, 2>) {
    if line.is_segment() {
        line.to_ray();
    } else if line.is_ray() {
        line.to_line();
    } else {
        line.to_segment();
    }
}

/// The positions of the two bounds: the start and the end, or two points the line goes through.
fn line_ends(line: &LineRange<float, 2>) -> [Vec2; 2] {
    line.bounds().map(|b| b.pos())
}

/// Toggles a bound (`0` the start, `1` the end) between included and unbounded: the kind follows. A ray always
/// starts at its included bound: making only the end included swaps the two ends, with their thickness.
fn toggle_bound(line: &mut TickLineRange<float, 2>, end: usize) {
    let mut bounds = line.bounds();
    bounds[end].toggle();
    line.set_bounds(bounds[0], bounds[1]);
}

/// The end of the line (`0` the start, `1` the end) at `pos`: within `grab` or its thickness, the nearest.
fn line_end_at(line: &TickLineRange<float, 2>, pos: Vec2, grab: float) -> Option<usize> {
    line_ends(&line.value)
        .into_iter()
        .enumerate()
        .map(|(end, end_pos)| (end, (end_pos - pos).length()))
        .filter(|&(end, distance)| distance <= grab.max(line.radius[end]))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(end, _)| end)
}

/// The `t` range of the line seen, where its thickness is not negative: `from` at `0`, `to` at `1`.
/// `far` is a `t` far enough to leave the view. `None` when nothing is left.
fn line_range(line: &TickLineRange<float, 2>, far: float) -> Option<(float, float)> {
    let [start, end] = line.bounds();
    let mut lo = if start.is_included() { 0. } else { -far };
    let mut hi = if end.is_included() { 1. } else { far };
    // The thickness changes linearly along the line: `r0 + (r1 - r0) * t`.
    let [r0, r1] = line.radius;
    if r0 != r1 {
        let zero = r0 / (r0 - r1);
        if r1 > r0 {
            lo = lo.max(zero);
        } else {
            hi = hi.min(zero);
        }
    } else if r0 < 0. {
        return None;
    }
    (lo <= hi).then_some((lo, hi))
}

// ---------- Geometry helpers ----------

/// A point inside the shape.
fn inside_point(shape: &Shape) -> Vec2 {
    match shape {
        Shapes::Point(p) => *p,
        Shapes::Rectangle(r) => r.pos + r.size / 2.,
        Shapes::Ellipse(e) => e.value,
        Shapes::Linear(l) => line_ends(&l.value)[0],
    }
}

fn translate(shape: &mut Shape, delta: Vec2) {
    match shape {
        Shapes::Point(p) => *p += delta,
        Shapes::Rectangle(r) => r.pos += delta,
        Shapes::Ellipse(e) => e.value += delta,
        Shapes::Linear(l) => {
            let [start, end] = l.bounds();
            l.set_bounds(start.with_pos(start.pos() + delta), end.with_pos(end.pos() + delta));
        }
    }
}

/// The closest point of the shape to `point` (`point` itself when inside).
fn closest_point(shape: &Shape, point: Vec2) -> Vec2 {
    point - shape.direction_to(&point)
}

/// The shortest segment from `a` to `b`: the closest point of `a` to `b`, and of `b` to `a`.
///
/// Found by projecting back and forth from one shape to the other, which converges for convex shapes.
fn shortest_segment(a: &Shape, b: &Shape) -> (Vec2, Vec2) {
    let mut on_a = closest_point(a, inside_point(b));
    let mut on_b = closest_point(b, on_a);
    for _ in 0..64 {
        on_a = closest_point(a, on_b);
        on_b = closest_point(b, on_a);
    }
    (on_a, on_b)
}

// ---------- Handles ----------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Handle {
    /// A corner of a rectangle: bottom left, bottom right, top right, top left.
    Corner(usize),
    /// The radius of an ellipse on an axis.
    Radius(usize),
    /// An end of a line: `0` for `from`, `1` for `to`.
    End(usize),
    /// Scales an ellipse on both axes, keeping its shape: a circle stays a circle. On the ellipse, at 45 degrees.
    Scale,
}

/// Where the [`Handle::Scale`] of an ellipse is, from its center, divided by its radius: at 45 degrees.
fn scale_direction() -> Vec2 {
    Vec2::splat(0.5f32.sqrt() as float)
}

/// Scales a rectangle or an ellipse around its center, by `factor` on both axes, keeping its shape. Never smaller
/// than [`MIN_SIZE`].
fn scale(shape: &mut Shape, factor: float) {
    match shape {
        Shapes::Rectangle(r) => {
            let factor = factor.max(MIN_SIZE / r.size.x.min(r.size.y));
            let center = r.pos + r.size / 2.;
            r.size = r.size * factor;
            r.pos = center - r.size / 2.;
        }
        Shapes::Ellipse(e) => {
            let factor = factor.max(MIN_SIZE / e.radius.x.min(e.radius.y));
            e.radius = e.radius * factor;
        }
        _ => {}
    }
}

fn corners(rect: &Rect2) -> [Vec2; 4] {
    let (min, max) = (rect.pos, rect.pos + rect.size);
    [min, vec2(max.x, min.y), max, vec2(min.x, max.y)]
}

/// The handles of a shape, with their position.
fn handles(shape: &Shape) -> Vec<(Handle, Vec2)> {
    match shape {
        Shapes::Point(_) => Vec::new(),
        Shapes::Rectangle(r) => corners(r).into_iter().enumerate().map(|(i, pos)| (Handle::Corner(i), pos)).collect(),
        Shapes::Ellipse(e) => vec![
            (Handle::Radius(0), e.value + vec2(e.radius.x, 0.)),
            (Handle::Radius(1), e.value + vec2(0., e.radius.y)),
            (Handle::Scale, e.value + e.radius * scale_direction()),
        ],
        Shapes::Linear(l) => line_ends(&l.value).into_iter().enumerate().map(|(i, pos)| (Handle::End(i), pos)).collect(),
    }
}

/// Moves the handle of the shape to `pos`.
fn drag_handle(shape: &mut Shape, handle: Handle, pos: Vec2) {
    if let (Shapes::Ellipse(e), Handle::Scale) = (&*shape, handle) {
        // The handle follows the cursor: scaled by the ratio of their distances to the center.
        let factor = (pos - e.value).length() / (e.radius * scale_direction()).length();
        scale(shape, factor);
        return;
    }
    match (shape, handle) {
        (Shapes::Rectangle(r), Handle::Corner(i)) => {
            // The opposite corner stays.
            let opposite = corners(r)[(i + 2) % 4];
            let (min, max) = (pos.min(opposite), pos.max(opposite));
            *r = Rect2::new(min, (max - min).max(Vec2::splat(MIN_SIZE)));
        }
        (Shapes::Ellipse(e), Handle::Radius(axis)) => {
            e.radius[axis] = (pos[axis] - e.value[axis]).abs().max(MIN_SIZE);
        }
        (Shapes::Linear(l), Handle::End(i)) => {
            let mut bounds = l.bounds();
            bounds[i].set_pos(pos);
            // A line needs two different points.
            if bounds[0].pos() != bounds[1].pos() {
                l.set_bounds(bounds[0], bounds[1]);
            }
        }
        _ => {}
    }
}

// ---------- Camera and drawing ----------

/// The part of a line drawn: its two ends, with their thickness, and whether it ends on both sides (else it is cut
/// out of the view).
struct LineSpan {
    ends: ((Vec2, float), (Vec2, float)),
    bounded: bool,
}

/// A filled convex polygon, in normalized device coordinates.
struct DrawConvex {
    points: Vec<Vec2>,
    color: Color,
}

impl Drawable for DrawConvex {
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer,
    {
        if self.points.len() < 3 {
            return;
        }
        let vertices: Vec<Vertex> = self.points.iter().map(|p| Vertex::new().with_position(vec3(p.x, p.y, 0.)).with_color(self.color)).collect();
        // A triangle fan.
        let indices: Vec<VertexIndex> = (1..self.points.len() - 1).flat_map(|i| [0, i as VertexIndex, (i + 1) as VertexIndex]).collect();
        renderer.with_texture(None, |r| r.geometry_indexed(&vertices, &indices));
    }
}

/// What part of the world is seen: drag the background to move, scroll to zoom.
struct Camera {
    /// The world position at the center of the window.
    center: Vec2,
    /// The world height seen.
    height: float,
    /// The size of the window, in pixels.
    window: Vec2,
}

impl Camera {
    fn half(&self) -> Vec2 {
        let aspect = self.window.x / self.window.y;
        vec2(self.height * aspect, self.height) / 2.
    }

    /// The world rectangle seen in the window.
    fn visible(&self) -> Rect2 {
        let half = self.half();
        Rect2::new(self.center - half, half * 2.)
    }

    /// The world units per pixel.
    fn pixel(&self) -> float {
        self.height / self.window.y
    }

    /// From a pixel of the window (`(0, 0)` top left) to the world.
    fn to_world(&self, pixel: Vec2) -> Vec2 {
        let ndc = vec2(pixel.x / self.window.x * 2. - 1., 1. - pixel.y / self.window.y * 2.);
        self.center + ndc * self.half()
    }

    /// From the world to the normalized device coordinates: `(-1, -1)` bottom left, `(1, 1)` top right.
    fn to_ndc(&self, pos: Vec2) -> Vec2 {
        (pos - self.center) / self.half()
    }

    fn update_window(&mut self) {
        let size = CurrentWindow.size();
        self.window = vec2((size.x as float).max(1.), (size.y as float).max(1.));
    }

    /// The world follows the cursor, moved by `delta` pixels.
    fn drag(&mut self, delta: Vec2) {
        self.center -= vec2(delta.x, -delta.y) * self.pixel();
    }

    /// Zooms around the cursor, which stays above the same world position.
    fn zoom(&mut self, wheel: float, cursor: Vec2) {
        let before = self.to_world(cursor);
        self.height = (self.height * (0.9 as float).powf(wheel.clamp(-3., 3.))).clamp(1., 1000.);
        self.center += before - self.to_world(cursor);
    }

    /// A filled convex polygon, in world coordinates.
    fn convex(&self, points: impl IntoIterator<Item = Vec2>, color: Color) {
        DrawConvex { points: points.into_iter().map(|p| self.to_ndc(p)).collect(), color }.draw();
    }

    fn ellipse(&self, center: Vec2, radius: Vec2, color: Color) {
        self.convex(
            (0..ROUND_SEGMENTS).map(|i| {
                let angle = (std::f64::consts::TAU as float) * (i as float / ROUND_SEGMENTS as float);
                center + vec2(angle.cos() * radius.x, angle.sin() * radius.y)
            }),
            color,
        );
    }

    /// A segment `pixels` thick, in world coordinates.
    fn line(&self, from: Vec2, to: Vec2, pixels: float, color: Color) {
        let delta = to - from;
        let length = delta.length();
        if length == 0. {
            return;
        }
        let normal = vec2(-delta.y, delta.x) * (pixels * self.pixel() / 2. / length);
        self.convex([from - normal, to - normal, to + normal, from + normal], color);
    }

    fn outline(&self, points: &[Vec2], color: Color) {
        for (i, &from) in points.iter().enumerate() {
            self.line(from, points[(i + 1) % points.len()], LINE_PIXELS, color);
        }
    }

    /// A square handle `HANDLE_SIZE` pixels big: hollow when not `filled`.
    fn handle(&self, pos: Vec2, color: Color, filled: bool) {
        let half = Vec2::splat(HANDLE_SIZE * self.pixel());
        let (min, max) = (pos - half, pos + half);
        let square = [min, vec2(max.x, min.y), max, vec2(min.x, max.y)];
        if filled {
            self.convex(square, color);
        } else {
            self.outline(&square, color);
        }
    }

    /// A line every `step` world units on each axis, hidden when they would be too close.
    fn grid_lines(&self, step: float, color: Color) {
        if step / self.pixel() < 6. {
            return;
        }
        let visible = self.visible();
        let (min, max) = (visible.pos, visible.pos + visible.size);
        let mut x = (min.x / step).floor() * step;
        while x <= max.x {
            self.line(vec2(x, min.y), vec2(x, max.y), 1., color);
            x += step;
        }
        let mut y = (min.y / step).floor() * step;
        while y <= max.y {
            self.line(vec2(min.x, y), vec2(max.x, y), 1., color);
            y += step;
        }
    }

    /// The disc of `center` and `radius` and the one of `center2` and `radius2`, and everything between them: a line
    /// with a thickness changing from `radius` to `radius2`.
    fn tapered(&self, center: Vec2, radius: float, center2: Vec2, radius2: float, color: Color) {
        let (radius, radius2) = (radius.max(0.), radius2.max(0.));
        self.ellipse(center, Vec2::splat(radius), color);
        self.ellipse(center2, Vec2::splat(radius2), color);
        let delta = center2 - center;
        let length = delta.length();
        // One disc contains the other.
        if length <= (radius - radius2).abs() {
            return;
        }
        // The two tangents touching both discs, on each side.
        let (along, across) = (delta / length, vec2(-delta.y, delta.x) / length);
        let cos = (radius - radius2) / length;
        let sin = (1. - cos * cos).max(0.).sqrt();
        let (left, right) = (along * cos + across * sin, along * cos - across * sin);
        self.convex([center + right * radius, center2 + right * radius2, center2 + left * radius2, center + left * radius], color);
    }

    fn shape(&self, shape: &Shape, color: Color) {
        match shape {
            Shapes::Point(p) => self.ellipse(*p, Vec2::splat(3. * self.pixel()), color),
            Shapes::Rectangle(r) => self.convex(corners(r), color),
            Shapes::Ellipse(e) => self.ellipse(e.value, e.radius, color),
            Shapes::Linear(l) => {
                if let Some(span) = self.line_span(l) {
                    let ((a, ra), (b, rb)) = span.ends;
                    self.tapered(a, ra, b, rb, color);
                }
                // The axis of the line, even where it is not thick.
                let [from, to] = line_ends(&l.value);
                self.line(from, to, 1., Color::rgb(0.1, 0.1, 0.1));
            }
        }
    }

    /// The part of the line to draw: where its thickness is not negative, and not further than out of the view.
    /// `None` when nothing is left.
    fn line_span(&self, line: &TickLineRange<float, 2>) -> Option<LineSpan> {
        let [from, to] = line_ends(&line.value);
        let length = (to - from).length();
        // Far enough to leave the view from anywhere seen.
        let far = ((from - self.center).length() + self.visible().size.length()) / length.max(1e-6) + 1.;
        let (lo, hi) = line_range(line, far)?;
        let [r0, r1] = line.radius;
        let at = |t: float| (from + (to - from) * t, (r0 + (r1 - r0) * t).max(0.));
        Some(LineSpan { ends: (at(lo), at(hi)), bounded: lo > -far && hi < far })
    }

    /// The bounding box of the shape, and whether it is bounded. An unbounded line is cut out of the view.
    fn bounding_box(&self, shape: &Shape) -> Option<(Rect2, bool)> {
        match shape {
            Shapes::Point(p) => Some((Rect2::new(*p, Vec2::ZERO), true)),
            Shapes::Rectangle(r) => Some((*r, true)),
            Shapes::Ellipse(e) => Some((Rect2::new(e.value - e.radius, e.radius * 2.), true)),
            Shapes::Linear(l) => {
                // The two discs at the ends contain the line between them.
                let span = self.line_span(l)?;
                let ((a, ra), (b, rb)) = span.ends;
                let min = (a - Vec2::splat(ra)).min(b - Vec2::splat(rb));
                let max = (a + Vec2::splat(ra)).max(b + Vec2::splat(rb));
                Some((Rect2::new(min, max - min), span.bounded))
            }
        }
    }

    /// The outline of the shape, to show it is selected.
    fn shape_outline(&self, shape: &Shape, color: Color) {
        match shape {
            Shapes::Point(p) => self.ellipse(*p, Vec2::splat(5. * self.pixel()), color),
            Shapes::Rectangle(r) => self.outline(&corners(r), color),
            Shapes::Ellipse(e) => {
                let points: Vec<Vec2> = (0..ROUND_SEGMENTS)
                    .map(|i| {
                        let angle = (std::f64::consts::TAU as float) * (i as float / ROUND_SEGMENTS as float);
                        e.value + vec2(angle.cos() * e.radius.x, angle.sin() * e.radius.y)
                    })
                    .collect();
                self.outline(&points, color);
            }
            Shapes::Linear(l) => {
                let [from, to] = line_ends(&l.value);
                self.line(from, to, LINE_PIXELS, color);
            }
        }
    }
}

// ---------- Input ----------

/// What the left mouse button is dragging.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Drag {
    None,
    View,
    /// The shape at this index.
    Shape(usize),
    /// A handle of the shape at this index.
    Handle(usize, Handle),
}

/// The handle of the selected shape under the cursor.
fn handle_at(objects: &[Object], selected: Option<usize>, pos: Vec2, grab: float) -> Option<(usize, Handle)> {
    let index = selected?;
    handles(&objects[index].shape)
        .into_iter()
        .filter(|(_, handle_pos)| (*handle_pos - pos).length() <= grab)
        .min_by(|a, b| (a.1 - pos).length().total_cmp(&(b.1 - pos).length()))
        .map(|(handle, _)| (index, handle))
}

/// The shape under the cursor: the one drawn on top (the last one), the selected one first.
fn shape_at(objects: &[Object], selected: Option<usize>, pos: Vec2, grab: float) -> Option<usize> {
    let hit = |i: &usize| objects[*i].shape.distance_to(&pos) <= grab;
    selected.filter(hit).or_else(|| (0..objects.len()).rev().find(hit))
}

/// The distance and the shortest segment from the selected shape to every other one.
struct Nearest {
    index: usize,
    distance: float,
    segment: (Vec2, Vec2),
}

fn nearests(objects: &[Object], selected: usize) -> Vec<Nearest> {
    let shape = &objects[selected].shape;
    (0..objects.len())
        .filter(|&i| i != selected)
        .map(|index| Nearest {
            index,
            distance: shape.distance_to(&objects[index].shape),
            segment: shortest_segment(shape, &objects[index].shape),
        })
        .collect()
}

#[hexga_engine::main]
async fn main() {
    let mut objects = scene();
    let mut camera = Camera { center: vec2(17., 12.), height: 26., window: vec2(1., 1.) };
    let mut selected: Option<usize> = None;
    let mut drag = Drag::None;
    // The distance the cursor moved since the left button was pressed, in pixels: a click when small.
    let mut dragged: float = 0.;
    let mut last_title = String::new();

    loop {
        AppLoop.next_frame().await;
        camera.update_window();

        let cursor = Input.mouse_pos();
        let world = camera.to_world(cursor);
        let grab = GRAB_DISTANCE * camera.pixel();

        // Left button: grabs a handle, a shape, or the view.
        if Input.is_pressed(MouseButton::Left) {
            dragged = 0.;
            drag = if let Some((index, handle)) = handle_at(&objects, selected, world, grab) {
                Drag::Handle(index, handle)
            } else if let Some(index) = shape_at(&objects, selected, world, grab) {
                selected = Some(index);
                Drag::Shape(index)
            } else {
                Drag::View
            };
        }
        if Input.is_down(MouseButton::Left) {
            let delta = Input.mouse_delta();
            dragged += delta.length();
            match drag {
                Drag::None => {}
                Drag::View => camera.drag(delta),
                Drag::Shape(index) => translate(&mut objects[index].shape, vec2(delta.x, -delta.y) * camera.pixel()),
                Drag::Handle(index, handle) => drag_handle(&mut objects[index].shape, handle, world),
            }
        }
        if Input.is_released(MouseButton::Left) {
            if drag == Drag::View && dragged < CLICK_DISTANCE {
                selected = None;
            }
            drag = Drag::None;
        }
        if Input.is_pressed(MouseButton::Right) || Input.is_pressed(KeyCode::Escape) {
            selected = None;
        }

        // Scroll: the thickness of the end of a line under the cursor, the scale of the selected rectangle or ellipse
        // under the cursor, or the zoom.
        let wheel = Input.mouse_wheel().y;
        if wheel != 0. {
            let wheel = wheel.clamp(-3., 3.);
            let hovered_selected = selected.filter(|&index| shape_at(&objects, selected, world, grab) == Some(index));
            match (handle_at(&objects, selected, world, grab), hovered_selected) {
                (Some((index, Handle::End(end))), _) => {
                    if let Shapes::Linear(line) = &mut objects[index].shape {
                        line.radius[end] = (line.radius[end] + wheel * THICKNESS_STEP).max(0.);
                    }
                }
                (_, Some(index)) if matches!(objects[index].shape, Shapes::Rectangle(_) | Shapes::Ellipse(_)) => {
                    scale(&mut objects[index].shape, SCALE_STEP.powf(wheel));
                }
                _ => camera.zoom(wheel, cursor),
            }
        }

        // Middle click on a line: toggles the bound of the end under the cursor, or changes the kind.
        if Input.is_pressed(MouseButton::Middle) {
            if let Some(index) = shape_at(&objects, selected, world, grab) {
                if let Shapes::Linear(line) = &mut objects[index].shape {
                    match line_end_at(line, world, grab) {
                        Some(end) => toggle_bound(line, end),
                        None => cycle_line_kind(&mut line.value),
                    }
                }
            }
        }
        if Input.is_pressed(KeyCode::Tab) {
            if let Some(Shapes::Linear(line)) = selected.map(|index| &mut objects[index].shape) {
                cycle_line_kind(&mut line.value);
            }
        }
        if Input.is_pressed(KeyCode::R) {
            objects = scene();
            selected = None;
            drag = Drag::None;
        }

        let nearests = selected.map(|index| nearests(&objects, index)).unwrap_or_default();
        let nearest = nearests.iter().min_by(|a, b| a.distance.total_cmp(&b.distance));

        let bounding_box = selected.and_then(|index| camera.bounding_box(&objects[index].shape));
        let bounding_text = match bounding_box {
            Some((rect, true)) => format!("bounding box: pos ({:.2}, {:.2}) size ({:.2}, {:.2})", rect.pos.x, rect.pos.y, rect.size.x, rect.size.y),
            Some((_, false)) => "bounding box: unbounded".to_owned(),
            None => "bounding box: empty".to_owned(),
        };
        let title = match (selected, nearest) {
            (Some(index), Some(nearest)) => format!(
                "{} | nearest: {} at {:.3} | overlapping: {} | {bounding_text}",
                objects[index].name(),
                objects[nearest.index].name(),
                nearest.distance,
                nearests.iter().filter(|n| n.distance <= 0.).count(),
            ),
            _ => "Click a shape to see its distance to the others | R: reset".to_owned(),
        };
        if title != last_title {
            CurrentWindow.set_title(title.clone());
            last_title = title;
        }

        // Drawing.
        camera.grid_lines(1., Color::rgb(0.13, 0.13, 0.15));
        camera.grid_lines(10., Color::rgb(0.25, 0.25, 0.3));

        for (i, object) in objects.iter().enumerate() {
            let overlapping = nearests.iter().any(|n| n.index == i && n.distance <= 0.);
            let color = if overlapping { Color::rgb(0.95, 0.25, 0.25) } else { object.color() };
            camera.shape(&object.shape, color);
        }

        for n in nearests.iter().filter(|n| n.distance > 0.) {
            let is_nearest = nearest.is_some_and(|nearest| nearest.index == n.index);
            let color = if is_nearest { Color::rgb(1., 0.9, 0.2) } else { Color::rgb(0.5, 0.5, 0.55) };
            let (from, to) = n.segment;
            camera.line(from, to, if is_nearest { LINE_PIXELS * 1.5 } else { LINE_PIXELS / 2. }, color);
            camera.ellipse(from, Vec2::splat(2. * camera.pixel()), color);
            camera.ellipse(to, Vec2::splat(2. * camera.pixel()), color);
        }

        if let Some((rect, _)) = bounding_box {
            camera.outline(&corners(&rect), Color::MAGENTA);
        }

        if let Some(index) = selected {
            let shape = &objects[index].shape;
            camera.shape_outline(shape, Color::WHITE);
            let hovered = handle_at(&objects, selected, world, grab).map(|(_, handle)| handle);
            for (handle, pos) in handles(shape) {
                let color = if Some(handle) == hovered { Color::rgb(1., 0.9, 0.2) } else { Color::WHITE };
                // An unbounded end of a line is hollow.
                let filled = match (shape, handle) {
                    (Shapes::Linear(line), Handle::End(end)) => line.bounds()[end].is_included(),
                    _ => true,
                };
                if handle == Handle::Scale {
                    // Round: scales without changing the shape.
                    camera.ellipse(pos, Vec2::splat(HANDLE_SIZE * 1.2 * camera.pixel()), color);
                } else {
                    camera.handle(pos, color, filled);
                }
            }
        }
    }
}
