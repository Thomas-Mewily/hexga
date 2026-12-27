//! A masonry in `hexga_ui`: each element goes under the shortest column.
//!
//! Run with `cargo run -p hexga_ui --example masonry`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: masonry".to_string());
    let m = UiFloat::monitor_min;
    let heights = [0.12, 0.18, 0.09, 0.15, 0.1, 0.2, 0.13, 0.09, 0.16, 0.11, 0.14, 0.08];
    let colors = [
        Color::rgba(0.25, 0.47, 0.85, 1.),
        Color::rgba(0.85, 0.35, 0.4, 1.),
        Color::rgba(0.3, 0.7, 0.45, 1.),
        Color::rgba(0.9, 0.7, 0.25, 1.),
        Color::rgba(0.6, 0.4, 0.85, 1.),
    ];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Masonry");
        let mut wall = panel.ui_flow(UiVec::ZERO, UiFlow::masonry(3));
        for (i, height) in heights.iter().enumerate() {
            let alloc = wall.ui_alloc(UiVec::new(UiFloat::ZERO, m(*height)));
            wall.ui_fill(&alloc.rect, colors[i % colors.len()]);
        }
    }
}
