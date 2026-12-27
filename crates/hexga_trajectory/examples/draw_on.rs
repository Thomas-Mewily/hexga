//! Any shape on the points of a trajectory ([`DrawOn`]): circles, textures, texts, arrows... Each one is drawn around its origin,
//! moved on the trajectory, turned with it.
//!
//! - How many: one every distance ([`Spread::Every`], moving along the loop with [`DrawOn::offset`]), a number of them
//!   ([`Spread::Count`]), side by side ([`Spread::Fit`], as many as fit), or one at a distance ([`Spread::At`]).
//! - Where, from their point: [`DrawOn::align`] times half their size (`(0, 1)`: on the trajectory, on the side of its normal,
//!   outside the loop).
//! - Turned with the trajectory (`turn = 1`), or not (`turn = 0`, the squares and the letters of the wave).
//!
//! Run with `cargo run -p hexga_trajectory --example draw_on`
use hexga_engine::graphics::drawable::prelude::*;
use hexga_engine::prelude::*;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("../../experimental/hexga_engine/asset", "experimental/hexga_engine/asset");
    let rock = Texture::load("experimental/hexga_engine/asset/rock").expect("failed to read the rock");
    let ring = Trajectory::from_points([vec2(-1.3, 0.35), vec2(-0.8, 0.8), vec2(0.0, 0.6), vec2(0.6, 0.75), vec2(0.7, 0.15), vec2(-0.2, 0.0), vec2(-0.9, -0.05)])
        .with_interpolation(TrajectoryInterpolation::CatmullRom)
        .with_closed(true);
    let wave = Trajectory::from_points((0..=7).map(|i| vec2(-1.5 + i as float * 0.45, -0.6 + if i % 2 == 0 { 0.12 } else { -0.12 }))).with_interpolation(TrajectoryInterpolation::CatmullRom);
    // Drawn around their origin.
    let rock_shape = Rect2::new_centered(Vec2::ZERO, vec2(0.12, 0.12)).with_texture(&rock);
    let arrow = Triangle::from_array([vec2(0.04, 0.), vec2(-0.03, 0.03), vec2(-0.03, -0.03)]);
    let square = Rect2::new_centered(Vec2::ZERO, vec2(0.05, 0.05));
    let letter = DrawText::new("A", vec2(-0.025, -0.02), 0.07);
    let mut time: float = 0.;

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);

        // The loop: rocks side by side outside it, circles moving along it, arrows inside it.
        Draw.outline(Curve::new(&ring)).thickness(0.006).color(Color::rgb(0.3, 0.4, 0.6));
        Draw.on(&ring).drawn(&rock_shape).size(vec2(0.12, 0.12)).align(vec2(0., 1.));
        Draw.on(&ring).drawn(Circle::new(Vec2::ZERO, 0.02)).every(0.15).offset(time * 0.2).color(Color::YELLOW);
        Draw.on(&ring).drawn(arrow).count(10).size(vec2(0.06, 0.06)).align(vec2(0., -1.5)).color(Color::ORANGE);

        // The wave: squares turned with it and not turned, letters upright, a rock rolling along it.
        Draw.outline(Curve::new(&wave)).thickness(0.006).color(Color::rgb(0.3, 0.4, 0.6));
        Draw.on(&wave).drawn(square).count(9).color(Color::rgb(0.4, 1., 0.5));
        Draw.on(&wave).drawn(square).count(9).size(vec2(0.05, 0.05)).align(vec2(0., -3.)).turn(0.).color(Color::rgb(0.4, 0.8, 1.));
        Draw.on(&wave).drawn(&letter).count(15).size(vec2(0.05, 0.07)).align(vec2(0., 2.5)).turn(0.).color(Color::WHITE);
        // Rolling: the rock turns as it goes forward (its turn added to the matrix of its point).
        let distance = (time * 0.4).rem_euclid(wave.lap_length());
        let radius = 0.06;
        let rolling = Draw.matrix() * DrawOn::at(&wave, (), distance).with_size(vec2(0., radius * 2.)).with_align(vec2(0., 1.)).matrix_at(distance) * Mat4::from_rotation_z((-distance / radius).radian());
        Draw.push_matrix(rolling);
        Draw.circle().center(Vec2::ZERO).radius(radius).texture(&rock);
        Draw.pop_matrix();

        Draw.text("every 0.15, moving / side by side, outside / 10, inside\n9 turned / 9 upright / 15 letters / one rolling").pos(vec2(WORLD.pos.x + 0.08, -0.88)).size(0.04).color(Color::GRAY);
    }
}
