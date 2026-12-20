//! The color stack: a pushed color is the one of every next shape, until it is popped.
//!
//! Each row draws the same shapes (a quad, a circle, an ellipse, a line) without giving them a color:
//! - top: the first color of the stack, white;
//! - middle: after `push_color(cyan)`, all of them are cyan;
//! - inside it, a nested `push_color` (a hue changing over time) for two shapes, then `pop_color` goes back to cyan;
//! - bottom: after the last `pop_color`, white again.
//!
//! Run with `cargo run -p hexga_engine --example color_stack`
use hexga_engine::prelude::*;

/// A row of shapes, drawn in the current color.
fn shapes(y: float) {
    Draw.quad(rect2(1., y - 0.8, 1.6, 1.6));
    Draw.circle(vec2(4., y), 0.8);
    Draw.ellipse(vec2(6.5, y), vec2(1.2, 0.6));
    DrawLine::new(vec2(8.5, y - 0.8), vec2(10.5, y + 0.8)).with_thickness(0.2).draw();
}

#[hexga_engine::main]
async fn main() {
    let mut time: float = 0.0;

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();
        Draw.clear_target(Color::BLACK);

        Draw.focus_scope_fn(rect2(0., 0., 16., 9.), |_| {
            // The first color of the stack.
            shapes(7.5);

            Draw.push_color(Color::CYAN);
            shapes(5.);

            // Nested: only the next two shapes, the color changing over time.
            Draw.push_color(hsla(time * 0.2, 1., 0.5, 1.).to_rgba_of::<float>());
            Draw.circle(vec2(12.5, 5.), 0.8);
            Draw.quad(rect2(14., 4.2, 1.6, 1.6));
            Draw.pop_color();

            // Back to cyan.
            Draw.circle(vec2(12.5, 3.), 0.5);
            Draw.pop_color();

            // Back to white.
            shapes(1.5);
        });
    }
}
