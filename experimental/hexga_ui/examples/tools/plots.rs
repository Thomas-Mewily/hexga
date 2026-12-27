//! The plots of `hexga_ui`: a line, bars, and a sparkline in a row of text.
//!
//! - Hover a plot to see its value.
//!
//! Run with `cargo run -p hexga_ui --example plots`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: plots".to_string());
    let m = UiFloat::monitor_min;
    let mut frames = Vec::new();
    let bars = [3., 5., 2., 8., 6., 9., 4., 7.];

    loop {
        AppLoop.next_frame().await;
        let time = Draw.ui_time();
        // A value over time, as if it were the time of the frames.
        frames.push(0.016 + 0.004 * (time * 3.).sin() + 0.003 * (time * 11.).sin().max(0.));
        if frames.len() > 120 {
            frames.remove(0);
        }

        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Plots");
        panel.ui_add(UiPlot::new(&frames).with_range(0., 0.03).with_size(UiVec::new(UiFloat::ZERO, m(0.22))));
        panel.ui_add(UiPlot::new(&bars).with_kind(UiPlotKind::Bar).with_size(UiVec::new(UiFloat::ZERO, m(0.18))));
        let mut row = panel.ui_container(UiVec::new(UiFloat::ZERO, m(0.04)), UiSeparatorAxis::X);
        row.ui_add(UiText::new("A sparkline"));
        row.ui_add(UiPlot::sparkline(&frames));
    }
}
