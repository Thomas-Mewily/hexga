//! The other shapes of a progress in `hexga_ui`: a ring, a pie, a cooldown that shades an icon, and without a value, a ring that
//! spins.
//!
//! Run with `cargo run -p hexga_ui --example progress_shapes`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: progress shapes".to_string());
    let m = UiFloat::monitor_min;

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        // From 0 to 1, again and again.
        let value = (ui.ui_time() * 0.2).fract();
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Shapes");
        let side = UiVec::new(m(0.16), m(0.16));
        // To the next line when the line is full.
        let mut row = panel.ui_flow(UiVec::new(UiFloat::ZERO, m(0.4)), UiFlow::WRAP);
        row.ui_add(UiProgressBar::new(value).with_shape(UiProgressShape::Ring).with_size(side));
        row.ui_add(UiProgressBar::new(value).with_shape(UiProgressShape::Pie).with_size(side));
        // A cooldown: the time left shades an icon, in a stack.
        {
            let mut icon = row.ui_flow(side, UiFlow::Stack);
            let rect = icon.ui_alloc(UiVec::ZERO).rect;
            icon.ui_fill(&rect, Color::rgba(0.85, 0.45, 0.2, 1.));
            icon.ui_align(UiAlign::CENTER).ui_title("Q");
            icon.ui_add(UiProgressBar::new(value).with_shape(UiProgressShape::Pie).with_shade(true));
        }
        row.ui_add(UiProgressBar::indeterminate().with_shape(UiProgressShape::Ring).with_size(side));
    }
}
