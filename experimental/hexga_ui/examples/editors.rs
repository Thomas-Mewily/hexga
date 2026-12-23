//! The editors of values over time in `hexga_ui`: a curve, a gradient and a timeline.
//!
//! - Drag a point, a stop or a key to move it.
//! - Double click a curve, a gradient or a track to add a point, a stop or a key; a click with the right button removes it.
//! - Click the ruler of the timeline to move its time.
//!
//! Run with `cargo run -p hexga_ui --example editors`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: editors".to_string());
    let m = UiFloat::monitor_min;
    let mut curve = vec![vec2(0., 0.), vec2(0.3, 0.6), vec2(1., 1.)];
    let mut stops = vec![(0., Color::rgba(0.1, 0.2, 0.6, 1.)), (0.5, Color::rgba(0.9, 0.4, 0.3, 1.)), (1., Color::rgba(1., 0.9, 0.5, 1.))];
    let mut time = 1.;
    let mut tracks = vec![UiTrack::new("Position", [0., 1., 2.5]), UiTrack::new("Rotation", [0.5, 2.]), UiTrack::new("Color", [1.5, 3.5])];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        ui.ui_root().with_color(Color::rgba(0.004, 0.005, 0.008, 1.)).draw();
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);

        // A curve.
        {
            let mut left = columns.ui_panel(UiVec::new(m(0.7), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Curve");
            left.ui_add(UiText::caption("The dim line: x * x, to compare"));
            UiCurveEditor::new().with_preview(|x| x * x).with_size(UiVec::new(UiFloat::ZERO, m(0.5))).show(&mut *left, &mut curve);
            left.ui_add(UiText::caption(ui_format!("y at 0.5: {:.2}", UiCurveEditor::sample(&curve, 0.5, true))));
        }

        // A gradient, a timeline.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Gradient");
        UiGradientEditor::new().show(&mut *right, &mut stops);
        right.ui_title("Timeline");
        UiTimeline::new(4.).show(&mut *right, &mut time, &mut tracks);
        right.ui_add(UiText::caption(ui_format!("Time {time:.2}s")));
    }
}
