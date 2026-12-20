//! The matrix stack: each pushed matrix is the previous one moved, turned and scaled, so every next shape is drawn
//! relative to the last one. Popping them all goes back to the start.
//!
//! - left: a spiral of squares, each one in the space of the previous one: a little smaller, a little turned;
//! - right: circles orbiting circles: each moon turns around its planet, and the angles add up.
//!
//! No recursion: a loop pushes the matrices, then a loop pops them.
//!
//! Run with `cargo run -p hexga_engine --example matrix_stack`
use hexga_engine::prelude::*;

/// Moves, turns, then scales the current space: the next shapes are drawn in the new one.
fn push_transform(pos: Vec2, angle: Angle, scale: float) {
    let local = Mat4::from_translation(vec4(pos.x, pos.y, 0., 0.)) * Mat4::from_rotation_z(angle) * Mat4::from_scale(vec4(scale, scale, 1., 1.));
    Draw.push_matrix(Draw.matrix() * local);
}

fn hue(turn: float) -> Color {
    hsla(turn, 0.8, 0.55, 1.).to_rgba_of::<float>()
}

#[hexga_engine::main]
async fn main() {
    let mut time: float = 0.0;

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();
        Draw.clear_target(Color::BLACK);

        Draw.focus_scope_fn(rect2(0., 0., 16., 9.), |_| {
            // The spiral: one unit square centered on the origin of each space.
            const SQUARES: usize = 24;
            push_transform(vec2(4.5, 4.5), Angle::ZERO, 7.);
            for i in 0..SQUARES {
                Draw.push_color(hue(i as float / SQUARES as float + time * 0.05));
                Draw.quad(rect2(-0.5, -0.5, 1., 1.));
                Draw.pop_color();
                // The next square: smaller, turned, in the space of this one.
                push_transform(Vec2::ZERO, ((time * 0.1).sin() * 0.04).turn(), 0.9);
            }
            for _ in 0..=SQUARES {
                Draw.pop_matrix();
            }

            // The orbits: each circle is a moon of the previous one.
            const MOONS: usize = 5;
            push_transform(vec2(11.5, 4.5), Angle::ZERO, 1.);
            for i in 0..MOONS {
                Draw.push_color(hue(0.1 + i as float * 0.18));
                Draw.circle(Vec2::ZERO, 0.9);
                Draw.pop_color();
                // Turns around this circle, faster each time, at a smaller distance.
                push_transform(Vec2::ZERO, (time * 0.1 * (i + 1) as float).turn(), 0.55);
                push_transform(vec2(2.4, 0.), Angle::ZERO, 1.);
            }
            for _ in 0..=MOONS * 2 {
                Draw.pop_matrix();
            }
        });
    }
}
