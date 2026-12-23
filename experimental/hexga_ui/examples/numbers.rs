//! The numbers of `hexga_ui`: a number dragged or typed, a spin box, and sliders (one or two thumbs, by steps, vertical).
//!
//! - Drag a number to the left or to the right, or click it to type.
//! - Drag a thumb of a slider, or click its track. Focused (with `Tab`), the arrows change it by a step.
//!
//! Run with `cargo run -p hexga_ui --example numbers`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: numbers".to_string());
    let m = UiFloat::monitor_min;
    let mut speed = 1.5;
    let mut lives = 3.;
    let (mut volume, mut low, mut high, mut level, mut height) = (0.7, 20., 80., 3., 0.4);

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        ui.ui_root().with_color(Color::rgba(0.004, 0.005, 0.008, 1.)).draw();
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);

        // The numbers, the sliders.
        {
            let mut left = columns.ui_panel(UiVec::new(m(0.95), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Numbers");
            left.ui_property("Speed").ui_number(&mut speed, 0., 10.);
            {
                let mut row = left.ui_property("Lives (spin box)");
                let output = UiNumberInput::new(lives).with_range(0., 9.).with_continuity(Continuity::Discrete).with_buttons().show(&mut *row);
                lives = output.value.value;
            }
            left.ui_title("Sliders");
            left.ui_property("Volume").ui_slider(&mut volume, 0., 1.);
            left.ui_property("Range").ui_range_slider(&mut low, &mut high, 0., 100.);
            {
                let mut row = left.ui_property("Level (by steps)");
                level = row.ui_add(UiSlider::new(level, 1., 10.).with_continuity(Continuity::Discrete).with_value_shown(0)).value.value;
            }
        }

        // A vertical slider, and the values.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Vertical");
        height = right.ui_add(UiSlider::new(height, 0., 1.).with_vertical(true).with_size(UiVec::new(m(0.05), m(0.3)))).value.value;
        right.ui_progress_bar(height);
        right.ui_separator();
        right.ui_add(UiText::caption(ui_format!("Speed {speed:.2}, lives {lives}")));
        right.ui_add(UiText::caption(ui_format!("Volume {volume:.2}, level {level}")));
        right.ui_add(UiText::caption(ui_format!("Range {low:.0} to {high:.0}, height {height:.2}")));
    }
}
