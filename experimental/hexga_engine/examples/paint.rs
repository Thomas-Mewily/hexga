//! A mini paint: pixels drawn on a texture, in real time.
//!
//! - Left button: paint with a square brush. It is drawn from a pixel to the next one, so a fast move has no holes.
//! - Right or middle button, drag: move the camera.
//! - Wheel: zoom, around the cursor.
//! - Ctrl + wheel: change the size of the brush.
//! - Click or drag on the color wheel (top right): pick the color of the brush.
//! - C: clear the canvas. R: reset the camera.
//!
//! The canvas is a [`GpuImage`], read with the nearest sampler to see its pixels: each frame, only the rectangle the brush
//! changed is uploaded to the gpu.
//!
//! Run with `cargo run -p hexga_engine --example paint`.
use hexga_engine::prelude::*;

const CANVAS_SIZE: Vec2i = vec2i(320, 200);
const WHITE: ColorU8 = ColorU8::new(255, 255, 255, 255);

const WHEEL_RADIUS: float = 70.;
const WHEEL_MARGIN: float = 24.;
const WHEEL_SEGMENTS: usize = 72;
const TAU: float = std::f32::consts::TAU;

/// The camera: the world is the canvas, one unit for each of its pixels.
struct View {
    center: Vec2,
    /// The visible half-height, in world units: the smaller, the closer.
    half_height: float,
}

impl View {
    fn new() -> Self {
        Self {
            center: CANVAS_SIZE.to_float() / 2.,
            half_height: CANVAS_SIZE.y as float * 0.6,
        }
    }

    /// From the world to the window (from -1 to 1 on each axis), the aspect ratio kept.
    fn scale(&self, window: Vec2) -> Vec2 {
        vec2(window.y / (window.x * self.half_height), 1. / self.half_height)
    }

    fn camera(&self, window: Vec2) -> Camera {
        let scale = self.scale(window);
        Camera::CAMERA_2D.with_matrix(Mat4::from_col(vector4(
            vec4(scale.x, 0., 0., 0.),
            vec4(0., scale.y, 0., 0.),
            vec4(0., 0., 1., 0.),
            vec4(-self.center.x * scale.x, -self.center.y * scale.y, 0., 1.),
        )))
    }

    /// The position in the world of a pixel of the window (its y goes down).
    fn to_world(&self, window: Vec2, pixel: Vec2) -> Vec2 {
        let ndc = vec2(2. * pixel.x / window.x - 1., 1. - 2. * pixel.y / window.y);
        let scale = self.scale(window);
        self.center + vec2(ndc.x / scale.x, ndc.y / scale.y)
    }

    fn pixels_per_unit(&self, window: Vec2) -> float {
        window.y / (2. * self.half_height)
    }
}

/// A hue between `0` and `1` as a color.
fn hue_color(hue: float) -> [float; 3] {
    let h = hue * 6.;
    [((h - 3.).abs() - 1.).clamp(0., 1.), (2. - (h - 2.).abs()).clamp(0., 1.), (2. - (h - 4.).abs()).clamp(0., 1.)]
}

/// The hue turned around the wheel, white in its center.
fn wheel_color(hue: float, saturation: float) -> [float; 3] {
    hue_color(hue).map(|channel| 1. + (channel - 1.) * saturation)
}

fn to_u8(channel: float) -> u8 {
    (channel.clamp(0., 1.) * 255.).round() as u8
}

/// A disc of colors in a corner of the window: the angle is the hue, the distance to the center the saturation.
struct ColorWheel {
    /// In pixels of the window, its y goes down.
    center: Vec2,
}

impl ColorWheel {
    fn new(window: Vec2) -> Self {
        Self {
            center: vec2(window.x - WHEEL_MARGIN - WHEEL_RADIUS, WHEEL_MARGIN + WHEEL_RADIUS),
        }
    }

    fn contains(&self, pixel: Vec2) -> bool {
        let d = pixel - self.center;
        d.x.hypot(d.y) <= WHEEL_RADIUS
    }

    /// The hue and the saturation under a pixel of the window: also outside of the wheel, the closest ones.
    fn pick(&self, pixel: Vec2) -> (float, float) {
        let d = pixel - self.center;
        let hue = ((-d.y).atan2(d.x) / TAU).rem_euclid(1.);
        (hue, (d.x.hypot(d.y) / WHEEL_RADIUS).min(1.))
    }

    fn draw(&self, window: Vec2, hue: float, saturation: float) {
        let ndc = |pixel: Vec2| vec2(2. * pixel.x / window.x - 1., 1. - 2. * pixel.y / window.y);
        let center = ndc(self.center);
        // A circle in pixels, an ellipse in the window.
        let radius = vec2(2. * WHEEL_RADIUS / window.x, 2. * WHEEL_RADIUS / window.y);
        let vertex = |position: Vec2, color: [float; 3]| Vertex::new().with_position(vec3(position.x, position.y, 0.)).with_color(rgb(color[0], color[1], color[2]));

        // A fan of triangles from the white center: the gpu blends the colors between the vertices.
        let mut vertices = vec![vertex(center, [1., 1., 1.])];
        for i in 0..=WHEEL_SEGMENTS {
            let turn = i as float / WHEEL_SEGMENTS as float;
            let direction = vec2((turn * TAU).cos(), (turn * TAU).sin());
            vertices.push(vertex(center + direction * radius, hue_color(turn)));
        }
        let indices: Vec<_> = (0..WHEEL_SEGMENTS as u32).flat_map(|i| [0, i + 1, i + 2]).map(|i| i as _).collect();
        Draw.geometry_indexed(&vertices, &indices);

        // Where the current color is.
        let direction = vec2((hue * TAU).cos(), (hue * TAU).sin());
        let marker = center + direction * radius * saturation;
        Draw.ellipse(DrawEllipse::new(marker, radius * 0.1, Color::BLACK));
        Draw.ellipse(DrawEllipse::new(marker, radius * 0.07, Color::WHITE));
    }
}

/// Fills a rectangle of the canvas (the part outside of it is ignored): a cropped view, that tells the canvas what it changes.
fn fill(canvas: &mut GpuImage, rect: Rect2i, color: ColorU8) {
    let mut view = canvas.view_mut();
    view.crop(rect);
    view.fill_uniform(color);
}

/// Calls `f` on each pixel from `from` to `to`, both included.
fn stroke(from: Vec2i, to: Vec2i, mut f: impl FnMut(Vec2i)) {
    let d = to - from;
    let steps = Max::max(d.x.abs(), d.y.abs());
    if steps == 0 {
        f(to);
        return;
    }
    for i in 0..=steps {
        f(from + vec2i(d.x * i / steps, d.y * i / steps));
    }
}

#[hexga_engine::main]
async fn main() {
    println!("Left: paint | Right or middle drag: move | Wheel: zoom | Ctrl + wheel: brush size | Wheel on the top right: color | C: clear | R: reset");

    let mut canvas = Sampled::new(GpuImage::new(Image::new_uniform(CANVAS_SIZE, WHITE)), Sampler::NEAREST);
    let mut view = View::new();
    let (mut hue, mut saturation) = (0., 1.);
    let mut brush: float = 4.;

    let mut painting = false;
    let mut picking = false;
    let mut last: Option<Vec2i> = None;

    loop {
        AppLoop.next_frame().await;
        let window = CurrentWindow.size().to_float();
        if window.x < 1. || window.y < 1. {
            continue;
        }
        let mouse = Input.mouse_pos();
        let scroll = Input.mouse_wheel().y;
        let ctrl = Input.is_down(KeyCode::ControlLeft) || Input.is_down(KeyCode::ControlRight);
        let wheel = ColorWheel::new(window);

        if Input.is_pressed(KeyCode::R) {
            view = View::new();
        }
        if Input.is_pressed(KeyCode::C) {
            let all = canvas.rect();
            fill(&mut canvas, all, WHITE);
        }

        if scroll != 0. {
            if ctrl {
                brush = (brush + scroll).clamp(1., 64.);
            } else {
                // The point under the cursor stays under the cursor.
                let before = view.to_world(window, mouse);
                view.half_height = (view.half_height * (-scroll * 0.1).exp()).clamp(4., 2000.);
                view.center += before - view.to_world(window, mouse);
            }
        }

        let panning = Input.is_down(MouseButton::Right) || Input.is_down(MouseButton::Middle);
        let pan_started = Input.is_pressed(MouseButton::Right) || Input.is_pressed(MouseButton::Middle);
        if panning && !pan_started {
            let d = Input.mouse_delta();
            view.center -= vec2(d.x, -d.y) / view.pixels_per_unit(window);
        }

        if Input.is_pressed(MouseButton::Left) {
            picking = wheel.contains(mouse);
            painting = !picking;
        }
        if !Input.is_down(MouseButton::Left) {
            (picking, painting, last) = (false, false, None);
        }
        if picking {
            (hue, saturation) = wheel.pick(mouse);
        }

        let [r, g, b] = wheel_color(hue, saturation);
        let size = brush.round() as int;
        let cell_of = |mouse: Vec2| {
            let world = view.to_world(window, mouse);
            vec2i(world.x.floor() as int, world.y.floor() as int)
        };
        // The brush is centered on the pixel under the cursor.
        let brush_rect = |cell: Vec2i| Rect2i::new(cell - vec2i(size / 2, size / 2), vec2i(size, size));

        // Also outside of the window: a drag that leaves it keeps painting.
        if painting {
            let cell = cell_of(mouse);
            stroke(last.unwrap_or(cell), cell, |cell| {
                fill(&mut canvas, brush_rect(cell), ColorU8::new(to_u8(r), to_u8(g), to_u8(b), 255));
            });
            last = Some(cell);
        }

        // The world: the canvas on a dark table, and the brush under the cursor.
        Draw.set_camera(view.camera(window));
        Draw.set_blend_mode(BlendMode::Alpha);
        Draw.quad(DrawQuad::new(Rect2::new(vec2(-1e5, -1e5), vec2(2e5, 2e5)), rgb(0.12, 0.12, 0.14)));
        Draw.draw(&canvas);
        if Input.is_mouse_inside() && !wheel.contains(mouse) {
            let rect = brush_rect(cell_of(mouse));
            Draw.quad(DrawQuad::new(Rect2::new(rect.pos.to_float(), rect.size.to_float()), rgba(r, g, b, 0.5)));
        }

        // The interface: in the window, whatever the camera.
        Draw.set_camera(Camera::CAMERA_2D);
        wheel.draw(window, hue, saturation);
    }
}
