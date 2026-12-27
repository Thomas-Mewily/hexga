//! The elements of `hexga_ui` that show where you are: a stepper (the steps of a task) and a breadcrumb (a path of folders).
//!
//! - Click a step done to go back to it, or use `Back` and `Next`.
//! - Click a folder of the breadcrumb to go back to it.
//!
//! Run with `cargo run -p hexga_ui --example navigation`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: navigation".to_string());
    let m = UiFloat::monitor_min;
    let steps = ["Account", "Profile", "Theme", "Done"];
    let mut step = 1;
    let mut path = vec!["Home", "Games", "Hexga", "Saves"];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Stepper");
        if let Some(back) = panel.ui_stepper(&steps, step).value {
            step = back;
        }
        {
            let mut row = panel.ui_container(UiVec::new(UiFloat::ZERO, m(0.05)), UiSeparatorAxis::X);
            // A button takes all the room left in a row: sized.
            if row.ui_set_next_size(UiVec::new(m(0.12), UiFloat::ZERO)).ui_button("Back").is_clicked() {
                step = step.saturating_sub(1);
            }
            if row.ui_set_next_size(UiVec::new(m(0.12), UiFloat::ZERO)).ui_button("Next").is_clicked() {
                step = Ord::min(step + 1, steps.len() - 1);
            }
        }
        panel.ui_add(UiText::caption(ui_format!("Step: {}", steps[step])));
        panel.ui_separator();
        panel.ui_title("Breadcrumb");
        if let Some(back) = panel.ui_breadcrumb(&path).value {
            path.truncate(back + 1);
        }
        if panel.ui_button("Open a folder").is_clicked() {
            path.push("Folder");
        }
    }
}
