//! How a pushed color is mixed with the current one: the same shapes, drawn with each `ColorMix`.
//!
//! Each column pushes a color changing over time, then draws 3 circles that push their own color (red, green, blue):
//! - left, `Replace` (the default): the circles ignore the color pushed before;
//! - middle, `Multiply`: it darkens the circles;
//! - right, `Add`: it lightens the circles.
//!
//! The policy is also on a stack: after its scope, the previous one is back.
//!
//! Run with `cargo run -p hexga_engine --example color_mix`
use hexga_engine::prelude::*;

/// Doesn't know how its colors are mixed.
fn circles(x: float) {
    for (i, color) in [Color::RED, Color::GREEN, Color::BLUE].into_iter().enumerate() {
        Draw.with_color(color, |pen| pen.circle(vec2(x, 2. + 2.5 * i as float), 1.));
    }
}

#[hexga_engine::main]
async fn main() {
    let mut time: float = 0.0;

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();
        Draw.clear_target(Color::BLACK);

        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let wave = time.sin() * 0.5 + 0.5;
        for (mix, x) in [(ColorMix::Replace, 3.), (ColorMix::Multiply, 8.), (ColorMix::Add, 13.)] {
            // Replaces the first color, white, before mixing anything.
            let _color = Draw.scope_color(Color::rgba(wave, wave, wave, 1.));
            let _mix = Draw.scope_color_mix(mix);
            circles(x);
        }
    }
}
