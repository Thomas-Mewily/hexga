//! Waits for events with `AppLoop.next_event()`, then draws with `AppLoop.next_frame()`.
//!
//! `cargo run -p hexga_engine --example next_event`
#![recursion_limit = "256"]
use hexga_engine::event_loop::prelude::KeyCode;
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    // Wait until space is pressed. Escape is not handled, so the exit shortcut still works.
    loop {
        let event = AppLoop.next_event().await;
        if let AppEvent::Event(AppEventAction::Key(key)) = &*event
            && key.code == KeyCode::Space
            && key.is_down()
        {
            event.mark_handled();
            break;
        }
    }

    // Then draw a triangle each frame.
    loop {
        AppLoop.next_frame().await;

        let triangle = [
            Vertex::new().with_position(vec3(0.0, 0.75, 0.0)).with_color(Color::RED),
            Vertex::new().with_position(vec3(-0.9, -0.75, 0.0)).with_color(Color::GREEN),
            Vertex::new().with_position(vec3(0.9, -0.75, 0.0)).with_color(Color::BLUE),
        ];
        Pen.geometry(&triangle, &[0, 1, 2]);
    }
}
