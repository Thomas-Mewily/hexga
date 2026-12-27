//! The editors of a gradient and of a timeline in `hexga_ui`.
//!
//! - Drag a stop or a key to move it.
//! - Double click a gradient or a track to add a stop or a key; a click with the right button removes it.
//! - Click the ruler of the timeline to move its time.
//!
//! Run with `cargo run -p hexga_ui --example timeline`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: timeline".to_string());
    let mut stops = vec![(0., Color::rgba(0.1, 0.2, 0.6, 1.)), (0.5, Color::rgba(0.9, 0.4, 0.3, 1.)), (1., Color::rgba(1., 0.9, 0.5, 1.))];
    let mut time = 1.;
    let mut tracks = vec![UiTrack::new("Position", [0., 1., 2.5]), UiTrack::new("Rotation", [0.5, 2.]), UiTrack::new("Color", [1.5, 3.5])];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Gradient");
        UiGradientEditor::new().show(&mut *panel, &mut stops);
        panel.ui_title("Timeline");
        UiTimeline::new(4.).show(&mut *panel, &mut time, &mut tracks);
        panel.ui_add(UiText::caption(ui_format!("Time {time:.2}s")));
    }
}
