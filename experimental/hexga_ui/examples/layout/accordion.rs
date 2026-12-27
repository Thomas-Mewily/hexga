//! An accordion in `hexga_ui`: headers that open and close, one part open at a time.
//!
//! - Click a header (or focus it with `Tab` and press `Enter`) to open or close it.
//!
//! Run with `cargo run -p hexga_ui --example accordion`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: accordion".to_string());
    // A text doesn't wrap: a line of it is a line on the screen.
    let parts = [
        ("What is it?", "An immediate ui: the elements are drawn\nagain at each frame, from the game state."),
        ("Is it fast?", "The text is laid out once, and only the\nvisible elements of a long list are drawn."),
        ("Can I change its look?", "The style holds the sizes and the colors,\nthe theme draws the elements."),
    ];
    let mut part = Some(0);

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Accordion");
        for (i, (title, text)) in parts.iter().enumerate() {
            if let Some(mut answer) = panel.ui_accordion(&mut part, i, *title) {
                answer.ui_add(UiText::caption(*text));
            }
        }
    }
}
