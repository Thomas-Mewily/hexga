//! A non-linear transformation of the positions: `target = (pos - center)^exponent + center`, with [`PowWarp`] in a
//! [`DrawTransformed`]. Its triangles are cut in smaller ones, so that their edges bend, with the texture.
//!
//! - The center follows the mouse (it turns around the middle when the mouse is outside). The exponent goes from 0.5 (pushed away) to 2 (pulled in): the points at the radius
//!   (the circle) don't move.
//! - Space: from the center (the circles stay circles) to on each axis apart (the lines of the grid stay straight), and back:
//!   the `kind` of the warp goes from 1 to 0 in half a second, a mix of the two in between.
//! - Left click: stops the exponent where it is, scroll to change it.
//!
//! Run with `cargo run -p hexga_engine --example shader_warp`.
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let ferris = Texture::load("experimental/hexga_engine/asset/ferris").expect("failed to read ferris");
    // `kind` goes toward 1 (from the center) or 0 (on each axis apart).
    let (mut radial, mut kind, mut frozen, mut exponent, mut last) = (true, 1., false, 1., 0.);

    // A checkerboard, and the outlines of circles.
    let mut squares = Vec::new();
    for x in 0..16 {
        for y in 0..9 {
            let color = if (x + y) % 2 == 0 { Color::rgb(0.02, 0.05, 0.12) } else { Color::rgb(0.08, 0.12, 0.25) };
            squares.push((color, rect2(x as float, y as float, 1., 1.)));
        }
    }
    let rings: Vec<_> = (1..5).map(|i| DrawOutline::new(Circle::new(vec2(8., 4.5), i as float)).with_color(Color::rgb(0.6, 0.3, 0.)).with_thickness(0.08)).collect();
    let size = ferris.size().to_float();
    let crab = DrawQuad::new(Rect2::new_centered(vec2(12., 4.5), vec2(5., 5. * size.y / size.x)), Color::WHITE).with_texture(&ferris);

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        let dt = time - last;
        last = time;
        radial ^= Input.is_pressed(KeyCode::Space);
        kind = if radial { float::min(kind + dt * 2., 1.) } else { float::max(kind - dt * 2., 0.) };
        frozen ^= Input.is_pressed(MouseButton::Left);
        if frozen {
            exponent = (exponent * (1. + Input.mouse_wheel().y * 0.1)).clamp(0.2, 4.);
        } else {
            // From 0.5 to 2, as long in each side of 1.
            exponent = float::powf(2., (time * 0.8).sin());
        }

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::BLACK).draw();
        let center = match Input.is_mouse_inside() {
            true => focused.pixel_to_world(Input.mouse_pos()),
            false => vec2(8., 4.5) + (time * 0.1).turn().to_vec2(2.5),
        };
        let warp = PowWarp::new(center, exponent).with_radius(3.).with_kind(kind);

        DrawTransformed::new(warp, (&squares, &rings)).with_subdivisions(8).draw();
        DrawTransformed::new(warp, crab.clone()).with_subdivisions(32).draw();

        // Not moved: the radius.
        (DrawOutline::new(Circle::new(center, 3.)).with_color(Color::WHITE).with_thickness(0.03), DrawCircle::new(center, 0.08, Color::WHITE)).draw();
        CurrentWindow.set_title(format!("Pow warp: kind {kind:.2} (0: axis, 1: radial), exponent {exponent:.2} | Space: kind, click: freeze, scroll: exponent"));
    }
}
