//! The pickers of `hexga_ui`: a combo box, a color, a date, a key binding and a rating.
//!
//! - Click the color or the date to choose another one. The date can be typed too (`2027-01-31`, `2027/1/31` or `20270131`), then `Enter`.
//! - Click the key binding, then press a key (or a button of the mouse): it takes it. `Escape` cancels.
//!
//! Run with `cargo run -p hexga_ui --example pickers`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: pickers".to_string());
    let m = UiFloat::monitor_min;
    let qualities = ["Low", "Medium", "High", "Ultra"];
    let mut quality = 1;
    let mut color = Color::rgba(0.2, 0.55, 0.9, 1.);
    let mut date = Date::new(2026, 12, 25).unwrap_or_default();
    let mut jump = UiInputButton::Key(KeyCode::Space);
    let mut stars = 3;

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);

        // The pickers.
        {
            let mut left = columns.ui_panel(UiVec::new(m(0.95), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Pickers");
            left.ui_property("Quality").ui_combo_box(&mut quality, &qualities);
            left.ui_property("Color").ui_color(&mut color);
            left.ui_property("Date").ui_date(&mut date);
            {
                let mut row = left.ui_property("Jump");
                // All the height of the row.
                row.ui_set_next_size(UiVec::new(m(0.25), UiFloat::ZERO));
                if let Some(button) = row.ui_add(UiKeyBinding::new(jump.clone())).value {
                    jump = button;
                }
            }
            left.ui_property("Rating").ui_rating(&mut stars, 5);
        }

        // What was chosen.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Chosen");
        right.ui_add(UiText::caption(ui_format!("Quality: {}", qualities[quality])));
        right.ui_add(UiText::caption(ui_format!("Date: {date}")));
        right.ui_add(UiText::caption(ui_format!("Jump with {}", jump.name())));
        right.ui_add(UiText::caption(ui_format!("{stars} stars")));
        right.ui_add(UiText::caption("The color, a button that picks it too:"));
        color = right.ui_add(UiColorButton::new(color).with_size(UiVec::new(UiFloat::ZERO, m(0.08)))).value;
    }
}
