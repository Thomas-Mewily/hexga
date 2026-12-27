//! Switch a UI window between embedded and native mode, with the button with an arrow in its title bar.
//!
//! Native mode opens a separate platform window on desktop. Web uses embedded mode.
//!
//! Run with `cargo run -p hexga_ui --example window_mode`.
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: window mode".to_string());
    let mut open = true;
    let native = std::env::args().any(|arg| arg == "--native");
    let mut clicks = 0;

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        let background = ui.ui_style().color.background;
        Draw.quad().rect(ui.ui_root()).color(background);

        if ui.ui_button("Open window").is_clicked() {
            open = true;
        }

        // Its mode at first: the user changes it with the button of its title bar.
        let mode = if native { UiWindowMode::Native } else { UiWindowMode::Ui };
        let window = UiWindow::new(UiText::title("Window mode"))
            .with_mode(mode)
            .with_align(UiAlign::CENTER)
            .with_switchable(true);
        ui.ui_text(ui_format!("At first: {:?}", window.shown_mode(ui)));

        if let Some(mut content) = ui.ui_id("mode-window").ui_window(&window, &mut open) {
            content.ui_text("Move or close this window.");
            if content.ui_button(ui_format!("Clicked {clicks} times")).is_clicked() {
                clicks += 1;
            }
        }
    }
}
