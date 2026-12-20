//! A dummy example: draws a rectangle whose size depends on the screen.
//!
//! - Resize the window: the rectangle stays 200 pixels wide, and half of the smallest side of the window high.
//!
//! Run with `cargo run -p hexga_ui --example rectangle`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: rectangle".to_string());
    loop {
        AppLoop.next_frame().await;

        /*
        let _focused = Draw.focus(Rect2::ASPECT_16_9);
        let size = VecUi::new(UiNumber::pixel(200.), UiNumber::window_min(0.5));
        let rect = RectUi::new(VecUi::splat(UiNumber::value(1.)), size);
        (Color::CYAN, rect.to_world()).draw();
        */

        Draw.draw(Checkbox::new(&mut true));
    }
}
