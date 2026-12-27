//! The progress bars of `hexga_ui`: from 0 to 1, from a range, and without a value, a bar that spins.
//!
//! Run with `cargo run -p hexga_ui --example progress`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: progress".to_string());

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        // From 0 to 1, again and again.
        let value = (ui.ui_time() * 0.2).fract();
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Bars");
        panel.ui_add(UiProgressBar::new(value));
        panel.ui_add(UiText::caption(ui_format!("From a range: {:.0} of 100", value * 100.)));
        panel.ui_add(UiProgressBar::from_range(value * 100., 0., 100.));
        panel.ui_add(UiText::caption("Without a value: it spins"));
        panel.ui_add(UiProgressBar::indeterminate());
    }
}
