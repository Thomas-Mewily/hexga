//! The editor of a curve in `hexga_ui`.
//!
//! - Drag a point to move it.
//! - Double click the curve to add a point; a click with the right button removes it.
//!
//! Run with `cargo run -p hexga_ui --example curve_editor`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: curve editor".to_string());
    let m = UiFloat::monitor_min;
    let mut curve = vec![vec2(0., 0.), vec2(0.3, 0.6), vec2(1., 1.)];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Curve");
        panel.ui_add(UiText::caption("The dim line: x * x, to compare"));
        UiCurveEditor::new().with_preview(|x| x * x).with_size(UiVec::new(UiFloat::ZERO, m(0.5))).show(&mut *panel, &mut curve);
        panel.ui_add(UiText::caption(ui_format!("y at 0.5: {:.2}", UiCurveEditor::sample(&curve, 0.5, true))));
    }
}
