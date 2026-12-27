//! The repartitions of `hexga_ui`: a pie, a donut, and a bar of parts.
//!
//! - Hover a part to see its value.
//!
//! Run with `cargo run -p hexga_ui --example repartitions`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: repartitions".to_string());
    let m = UiFloat::monitor_min;
    let time_spent = [("Code", 45.), ("Art", 25.), ("Music", 15.), ("Tests", 10.), ("Sleep", 5.)];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Repartitions");
        panel.ui_add(UiRepartition::new(&time_spent).with_legend(true).with_size(UiVec::new(UiFloat::ZERO, m(0.25))));
        panel.ui_add(UiRepartition::new(&time_spent).with_shape(UiRepartitionShape::Donut).with_legend(true).with_size(UiVec::new(UiFloat::ZERO, m(0.25))));
        panel.ui_add(UiRepartition::new(&time_spent).with_shape(UiRepartitionShape::Bar).with_legend(false).with_size(UiVec::new(UiFloat::ZERO, m(0.05))));
    }
}
