//! Switch a UI window between embedded and native mode.
//!
//! Native mode opens a separate platform window on desktop. Web uses embedded mode.
//!
//! Run with `cargo run -p hexga_ui --example window_mode`.
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: window mode".to_string());
    let mut open = true;
    let mut native_requested = std::env::args().any(|arg| arg == "--native");
    let mut clicks = 0;

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        let background = ui.ui_style().color.background;
        ui.ui_root().with_color(background).draw();

        if ui.ui_button("Open window").is_clicked() {
            open = true;
        }
        if ui.ui_button("Switch window mode").is_clicked() {
            native_requested = !native_requested;
        }

        let mode = if native_requested { UiWindowMode::Native } else { UiWindowMode::Ui };
        let window = UiWindow::new(UiText::title("Window mode"))
            .with_mode(mode)
            .with_align(UiAlign::CENTER);
        ui.ui_text(ui_format!("Requested: {mode:?}; shown: {:?}", window.shown_mode(ui)));

        if let Some(mut content) = ui.ui_id("mode-window").ui_window(&window, &mut open) {
            content.ui_text("Move or close this window.");
            if content.ui_button(ui_format!("Clicked {clicks} times")).is_clicked() {
                clicks += 1;
            }
            if content.ui_button("Switch window mode").is_clicked() {
                native_requested = !native_requested;
            }
        }
    }
}
