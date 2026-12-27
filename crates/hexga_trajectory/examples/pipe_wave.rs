//! A pipe moved by a wave: the one of the `pipe` example, whose points go across the curve ([`AlongPoint::with_offset`]) before they are
//! drawn.
//!
//! - The curve editor has one period of the wave: along the pipe, from left to right, and across it, from bottom to top. Drag its points,
//!   double click to add one, click one with the right button to remove it. The buttons under it give some waves to start from.
//! - "Height", "Length" and "Speed": how far across the wave goes, how long a period is along the pipe, and how fast it moves.
//! - "Swell": the pipe gets wider and narrower instead of going from side to side.
//! - Drag the white points to change the curve.
//!
//! Run with `cargo run -p hexga_trajectory --example pipe_wave`
use hexga_engine::prelude::*;
use std::f32::consts::{PI, TAU};

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);
/// The ui, on the right.
const PANEL: Rect2 = rect2(16. / 9. - 1.05, -0.97, 1.02, 1.94);
/// The height of the pipe: each part is as long as high (its pixels are square).
const THICKNESS: float = 0.16;

/// How many heights of a period are read from its points.
const SAMPLES: usize = 128;

struct Wave {
    /// A period: `x` along it, `y` across, both from `0` to `1`. The middle of `y` doesn't move the pipe.
    period: Vec<Vec2>,
    /// The heights of the period, from -1 to 1, read once each frame.
    heights: [float; SAMPLES + 1],
    height: float,
    length: float,
    speed: float,
    swell: bool,
}
impl Wave {
    /// Points on a period of `f`, that goes from -1 to 1.
    fn points(f: impl Fn(float) -> float) -> Vec<Vec2> {
        (0..=8).map(|i| i as float / 8.).map(|x| vec2(x, f(x) / 2. + 0.5)).collect()
    }
    /// The first and the last of its points: they can be in any order.
    fn ends(&self) -> [usize; 2] {
        let by_x = |a: &usize, b: &usize| self.period[*a].x.total_cmp(&self.period[*b].x);
        [(0..self.period.len()).min_by(by_x).unwrap_or(0), (0..self.period.len()).max_by(by_x).unwrap_or(0)]
    }
    /// From -1 to 1, at a distance along the pipe.
    fn at(&self, distance: float, time: float) -> float {
        let x = ((distance - time * self.speed) / self.length).rem_euclid(1.) * SAMPLES as float;
        let i = Ord::min(x as usize, SAMPLES - 1);
        self.heights[i].lerp(self.heights[i + 1], x - i as float)
    }
    /// The point of the pipe, moved.
    fn moved(&self, point: AlongPoint, time: float) -> AlongPoint {
        let wave = self.at(point.distance, time) * self.height;
        // A wave higher than the half of the pipe would turn it inside out.
        point.with_offset(if self.swell { point.offset * float::max(1. + wave * 2. / THICKNESS, 0.05) } else { point.offset + wave })
    }
}

/// The triangles of a part of the pipe, moved. Counterclockwise: the wave can turn one over in a sharp turn, and it wouldn't be visible.
fn moved_triangles(part: &DrawAlong<&Trajectory>, wave: &Wave, time: float, drawer: &impl Drawer) -> impl Iterator<Item = Triangle<AlongPoint>> {
    part.triangles_in(drawer).map(move |triangle| {
        let [a, b, c] = triangle.points.map(|point| wave.moved(point, time));
        let is_over = (b.pos() - a.pos()).cross(c.pos() - a.pos()) < 0.;
        if is_over { Triangle::new(a, c, b) } else { Triangle::new(a, b, c) }
    })
}

/// A part of the pipe with the wave: its texture is stretched like the one of the [`DrawAlong`].
struct Waved<'a> {
    part: DrawAlong<&'a Trajectory>,
    wave: &'a Wave,
    time: float,
}
impl DrawShape for Waved<'_> {
    fn draw_textured_in<D: Drawer>(&self, textures: &DrawTextures<D::Texture>, drawer: &mut D) {
        let color = drawer.mixed_color();
        let vertices: Vec<Vertex> = moved_triangles(&self.part, self.wave, self.time, drawer).flatten().map(|point| {
            let uv = point.uv();
            Vertex { uv: std::array::from_fn(|t| textures[t].uv_of(uv)), ..point.vertex(color) }
        }).collect();
        let indices: Vec<VertexIndex> = (0..vertices.len() as VertexIndex).collect();
        drawer.geometry_indexed_with_textures(textures.each_ref().map(DrawTexture::texture), &vertices, &indices);
    }
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("../../experimental/hexga_engine/asset", "experimental/hexga_engine/asset");
    let pipe = Texture::load("experimental/hexga_engine/asset/pipe").expect("failed to read the pipe");
    let part = |i: float| TextureRegion::new(pipe.clone_handle(), Rect2::new(vec2(i * 32., 0.), vec2(32., 32.)));
    let parts = [part(0.), part(1.), part(2.)];
    let mut curve = Trajectory::from_points([vec2(-1.6, 0.5), vec2(-0.7, 0.7), vec2(0.4, 0.3), vec2(-0.5, -0.1), vec2(-1.4, -0.4), vec2(-0.5, -0.75), vec2(0.5, -0.6)]).with_interpolation(TrajectoryInterpolation::CatmullRom);
    let mut wave = Wave { period: Wave::points(|x| (x * TAU).sin()), heights: [0.; SAMPLES + 1], height: 0.05, length: 0.6, speed: 0.4, swell: false };
    let mut dragged: Option<usize> = None;
    let mut triangles = false;
    let mut time: float = 0.;

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);

        let mouse = Input.mouse_pos_world();
        if Input.is_pressed(MouseButton::Left) {
            dragged = curve.points().iter().position(|p| (p.pos - mouse).length() < 0.08);
        }
        if !Input.is_down(MouseButton::Left) {
            dragged = None;
        }
        if let Some(i) = dragged {
            curve.points_mut()[i].pos = mouse;
        }

        wave.heights = std::array::from_fn(|i| UiCurveEditor::sample(&wave.period, i as float / SAMPLES as float, true) * 2. - 1.);

        // The start, the middles, the end, as in the `pipe` example.
        let length = curve.lap_length();
        let end = float::min(THICKNESS, length / 2.);
        let between = length - 2. * end;
        let middles = (between / THICKNESS).ceil() as usize;
        for i in 0..middles + 2 {
            let (region, middle, long) = if i == 0 {
                (&parts[0], end / 2., end)
            } else if i == middles + 1 {
                (&parts[2], length - end / 2., end)
            } else {
                let long = between / middles as float;
                (&parts[1], end + long * (i as float - 0.5), long)
            };
            // The curve doesn't know the wave: cut everywhere, not only where the curve turns.
            let part = DrawAlong::new(&curve, middle, vec2(long, THICKNESS)).with_splits(SegmentSpacing::Even);
            Waved { part, wave: &wave, time }.with_texture(region).with(Sampler::NEAREST).draw();
            if triangles {
                for triangle in moved_triangles(&part, &wave, time, &Draw) {
                    DrawOutline::new(triangle.map_into(|point| point.pos())).with_thickness(0.003).draw();
                }
            }
        }
        DrawOutline::new(Curve::new(&curve)).with_thickness(0.004).with_color(Color::rgba(1., 1., 1., 0.4)).draw();
        for (i, p) in curve.points().iter().enumerate() {
            DrawCircle::new(p.pos, 0.025).with_color(if dragged == Some(i) { Color::YELLOW } else { Color::WHITE }).draw();
        }

        let ui = &mut Draw;
        ui.ui_place_next(PANEL);
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Wave");
        let end = wave.period[wave.ends()[1]].y;
        UiCurveEditor::new().with_size(UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.3))).show(&mut *panel, &mut wave.period);
        // A period ends where the next one starts: the end that moved gives its height to the other one.
        let [first, last] = wave.ends();
        if wave.period[last].y != end {
            wave.period[first].y = wave.period[last].y;
        } else {
            wave.period[last].y = wave.period[first].y;
        }
        {
            let mut row = panel.ui_grid(UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.05)), UiVec::new(UiFloat::monitor_min(0.125), UiFloat::monitor_min(0.05)));
            if row.ui_button("Sine").is_clicked() {
                wave.period = Wave::points(|x| (x * TAU).sin());
            }
            if row.ui_button("Bumps").is_clicked() {
                wave.period = Wave::points(|x| (x * PI).sin().powi(4));
            }
            if row.ui_button("Flat").is_clicked() {
                wave.period = Wave::points(|_| 0.);
            }
        }
        panel.ui_property("Height").ui_slider(&mut wave.height, 0. ..=0.2);
        panel.ui_property("Length").ui_slider(&mut wave.length, 0.1..=2.);
        panel.ui_property("Speed").ui_slider(&mut wave.speed, -2. ..=2.);
        panel.ui_checkbox(&mut wave.swell, "Swell");
        panel.ui_checkbox(&mut triangles, "Triangles");
    }
}
