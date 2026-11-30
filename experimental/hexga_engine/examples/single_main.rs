//! A single async main, macroquad style: a spinning RGB triangle. Escape quits.
//!
//! `cargo run -p hexga_engine --example single_main`
#![recursion_limit = "256"]
use hexga_engine::event_loop::input::prelude::*;
use hexga_engine::prelude::*;

const TAU: float = std::f64::consts::TAU as float;

#[hexga_engine::main]
async fn main() {
    let mut angle: float = 0.0;

    loop {
        // Waits for the next frame. Its time and its events come back by value.
        let frame = AppLoop.next_frame().await;

        for event in &frame.events {
            println!("{:?}", event);
        }
        let escape = frame
            .events
            .iter()
            .any(|event| matches!(event, AppEventAction::Key(key) if key.code == KeyCode::Escape && key.is_down()));
        if escape {
            // Returning from main exits the app.
            return;
        }

        // A quarter turn per second.
        angle += frame.time.dt.secs() * TAU / 4.0;

        let corner = |i: float| {
            let a = angle + i * TAU / 3.0;
            vec3(0.8 * a.cos(), 0.8 * a.sin(), 0.0)
        };
        let triangle = [
            Vertex::new().with_position(corner(0.0)).with_color(Color::RED),
            Vertex::new().with_position(corner(1.0)).with_color(Color::GREEN),
            Vertex::new().with_position(corner(2.0)).with_color(Color::BLUE),
        ];
        Pen.geometry(&triangle, &[0, 1, 2]);
    }
}
