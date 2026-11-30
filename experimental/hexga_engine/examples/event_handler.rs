//! An app as a struct implementing [`EventHandler`], run with [`AppRun::run`]: a spinning RGB triangle.
//!
//! Unlike `#[hexga_engine::main]`, the engine calls `handle_event` for each event, and the state lives in the struct.
//! Escape quits with the default exit shortcut, because the events are returned unhandled.
//!
//! `cargo run -p hexga_engine --example event_handler`
#![recursion_limit = "256"]
use hexga_engine::event_loop::window::traits::Windowable;
use hexga_engine::prelude::*;
use std::convert::Infallible;

const TAU: float = std::f64::consts::TAU as float;

#[derive(Default)]
struct SpinningTriangle {
    angle: float,
}

impl SpinningTriangle {
    fn draw(&mut self, dt: Duration) {
        // A quarter turn per second.
        self.angle += dt.secs() * TAU / 4.0;

        let corner = |i: float| {
            let a = self.angle + i * TAU / 3.0;
            vec3(0.8 * a.cos(), 0.8 * a.sin(), 0.0)
        };
        let triangle = [
            Vertex::new().with_position(corner(0.0)).with_color(Color::RED),
            Vertex::new().with_position(corner(1.0)).with_color(Color::GREEN),
            Vertex::new().with_position(corner(2.0)).with_color(Color::BLUE),
        ];
        Pen.geometry(&triangle, &[0, 1, 2]);

        // Keep drawing: the engine only draws when requested.
        CurrentWindow.request_draw();
    }
}

impl EventHandler<AppEventCustom> for SpinningTriangle {
    type Error = Infallible;

    fn handle_event(&mut self, event: AppEventCustom) -> EventResult<AppEventCustom, Self::Error> {
        match event {
            AppEventCustom::Flow(AppFlow::Draw(dt)) => {
                self.draw(dt);
                Ok(None)
            }
            AppEventCustom::Event(action) => {
                println!("{:?}", action);
                // Not handled: the engine applies its default behavior (like the exit shortcut).
                Ok(Some(AppEventCustom::Event(action)))
            }
            event => Ok(Some(event)),
        }
    }
}

fn main() -> AppResult {
    SpinningTriangle::run(SpinningTriangle::default)
}
