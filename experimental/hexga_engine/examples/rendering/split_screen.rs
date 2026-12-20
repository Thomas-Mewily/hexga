//! Splits the window in several viewports, and shows a rectangle of a given size in each one with `Draw.focus_scope_in`.
//!
//! In each viewport: the checkerboard is the rectangle asked (one cell is one unit), and the colors around it are the bonus
//! space on each side. The white hand is too long on purpose: clipping cuts it at the edge of the checkerboard.
//!
//! - Left / right click: one more / one less viewport
//! - Space: how to scale (the same scale on both axes, whole pixels, stretched)
//! - C: clip, to draw nothing outside of the rectangle asked
//! - WASD or arrows: where the extra space goes
//!
//! Run with `cargo run -p hexga_engine --example split_screen`
use hexga_engine::prelude::*;

/// The sizes asked, one for each viewport.
const SIZES: [Vec2; 9] = [vec2(16., 9.), vec2(4., 4.), vec2(3., 8.), vec2(8., 6.), vec2(12., 2.), vec2(5., 7.), vec2(10., 10.), vec2(2., 3.), vec2(20., 5.)];
/// Between the viewports, in pixels.
const GAP: float = 4.;

/// `nb` parts of `viewport`, in rows as square as possible. Every part of a row has the same size.
fn split_screen(viewport: Viewport, nb: usize) -> Vec<Viewport> {
    let columns = (nb as float).sqrt().ceil() as usize;
    let rows = nb.div_ceil(columns);
    let in_row = |row: usize| Ord::min(nb - row * columns, columns);
    viewport.split_y(rows as float).enumerate().flat_map(|(row, part)| part.split_x(in_row(row) as float)).collect()
}

fn draw_scene(focused: &FocusedRect, time: float) {
    let (left, below) = (rgb(0.45, 0.2, 0.25), rgb(0.2, 0.4, 0.3));
    let bonus = focused.bonus;
    for (rect, color) in [(bonus.left, left), (bonus.right, rgb(0.5, 0.35, 0.2)), (bonus.down, below), (bonus.up, rgb(0.25, 0.3, 0.5))] {
        Draw.quad(DrawQuad::new(rect, color));
    }

    let rect = focused.expected;
    Draw.quad(DrawQuad::new(rect, rgb(0.12, 0.13, 0.18)));
    for y in 0..rect.size.y as i32 {
        for x in (y % 2..rect.size.x as i32).step_by(2) {
            let cell = Rect2::new(rect.pos + vec2(x as float, y as float), Vec2::ONE);
            Draw.quad(DrawQuad::new(cell, rgb(0.17, 0.19, 0.26)));
        }
    }

    // A ball bouncing on the edges.
    let radius = 0.5;
    let bounce = |size: float, speed: float| {
        let length = size - 2. * radius;
        radius + length - ((time * speed) % (2. * length) - length).abs()
    };
    Draw.circle(DrawCircle::new(rect.pos + vec2(bounce(rect.size.x, 2.), bounce(rect.size.y, 1.3)), radius, Color::ORANGE));

    // Longer than the rectangle.
    let hand = (Angle::FULL * (time / 8.)).to_vec2(rect.size.x.max(rect.size.y));
    Draw.line(DrawLine::new(rect.center(), rect.center() + hand, Color::WHITE).with_thickness(0.1));

    let mouse = Input.mouse_pos();
    if Input.is_mouse_inside() && focused.viewport.is_inside(mouse) {
        Draw.circle(DrawCircle::new(focused.pixel_to_world(mouse), 0.25, Color::CYAN));
    }
}

#[hexga_engine::main]
async fn main() {
    let dpad = DpadActions::arrows_wasd();
    let mut nb = 6;
    let mut focus = FocusRect::new(Rect2::default());
    let mut time = 1.;

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();

        if Input.is_pressed(MouseButton::Left) {
            nb = Ord::min(nb + 1, SIZES.len());
        }
        if Input.is_pressed(MouseButton::Right) {
            nb = Ord::max(nb - 1, 1);
        }
        if Input.is_pressed(KeyCode::Space) {
            focus.aspect = focus.aspect.with_aspect(match focus.aspect.aspect {
                FocusAspect::Uniform => FocusAspect::Stretch,
                FocusAspect::Stretch => FocusAspect::Uniform,
            });
        }
        if Input.is_pressed(KeyCode::C) {
            focus.aspect = focus.aspect.with_quantization(match focus.aspect.quantization {
                Continuity::Continuous => Continuity::Discrete,
                Continuity::Discrete => Continuity::Continuous,
            });
        }
        // To go up, the extra space is put below.
        let margin = focus.center + Input.direction_float(dpad) * frame.dt.secs();
        focus.center = vec2(margin.x.clamp(0., 1.), margin.y.clamp(0., 1.));
        CurrentWindow.set_title(format!("Split screen | aspect: {:?} (space) | quantization: {:?} (c) | margin: {:.1}, {:.1} (wasd)", focus.aspect.aspect, focus.aspect.quantization, focus.center.x, focus.center.y));

        // The whole window, with the default camera: from -1 to 1.
        Draw.quad(DrawQuad::new(Rect2::NDC, Color::BLACK));

        for (mut viewport, size) in split_screen(Draw.viewport(), nb).into_iter().zip(SIZES) {
            viewport.rect = viewport.rect.expand(-GAP / 2.);
            focus.asked = Rect2::new_centered(Vec2::ZERO, size);
            Draw.focus_scope_in(viewport, focus, |focused| draw_scene(focused, time));
        }
        // Each focus is over: the camera and the viewport are the ones of the window again.
        Draw.line(DrawLine::new(vec2(-1., -1.), vec2(1., -1.), Color::WHITE).with_thickness(0.01));
    }
}
