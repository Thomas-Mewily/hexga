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
    Draw.ui_style_mut(|s| {
        let v = UiFloat::viewport_min;
        s.text.body = v(0.025);
        s.text.title = v(0.035);
        s.text.caption = v(0.022);
        s.field.size.y = v(0.065);
        s.slider.size.y = v(0.04);
        s.slider.thumb = v(0.01);
        s.button.size.y = v(0.05);
        s.button.padding = UiVec::splat(v(0.004));
        s.margin = UiVec::splat(v(0.003));
    });
    let m = UiFloat::viewport_min;
    let mut speed = 1.5;
    let mut lives = 3.;
    let (mut volume, mut low, mut high, mut level, mut height) = (0.7, 50., 50., 3., 0.4);

    let mut bounds = UiRange::new(0. ..=100.).with_ui(20. ..=80.);
    let mut adjustable = 0. ..=1.;

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);

        // The numbers, the sliders.
        {
            let width = columns.rect().size.x * 0.58;
            let mut left = columns.ui_panel(UiVec::new(UiFloat::value(width), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Numbers");
            left.ui_property("Speed").ui_number(&mut speed, 0. ..=10.);
            {
                let mut row = left.ui_property("Lives (spin box)");
                let output = UiNumberInput::new(lives).with_range(0., 9.).with_continuity(Continuity::Discrete).with_buttons().show(&mut *row);
                lives = output.value.value;
            }
            left.ui_title("Sliders");
            left.ui_property("Volume (reset)").ui_slider_default(&mut volume, &mut adjustable, 0.7);
            left.ui_property("Editable bounds").ui_range_slider(&mut low, &mut high, &mut bounds);
            left.ui_add(UiText::caption("Overlap: drag left for min, right for max."));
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
