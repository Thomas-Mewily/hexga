//! The inputs of `hexga_ui`: texts (one line, a password, a search, several lines, some code), numbers (dragged or typed, a spin
//! box), sliders (one or two thumbs, by steps, vertical), a combo box, a color, a date, a key binding, a rating, and the looks of
//! the toggles (a toggle button, a segmented control, chips). A keyboard on the screen types in the text focused last.
//!
//! - `Tab` (and `Shift + Tab`) goes from an element to the next one, the arrows (or the d-pad and the stick of a gamepad) move
//!   the focus around, `Enter`, `Space` (or `South`) click the focused element.
//! - Click a text: it takes the keys. Select with the mouse or `Shift` and the arrows, copy and paste, undo with `Ctrl + Z`.
//! - Drag a number to the left or to the right, or click it to type.
//!
//! Run with `cargo run -p hexga_ui --example inputs`
use hexga_engine::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum View {
    List,
    Grid,
    Map,
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: inputs".to_string());
    let (mut name, mut password, mut search) = ("Ada".to_string(), "secret".to_string(), String::new());
    let mut notes = "Several lines.\nThe text scrolls\nto keep the cursor in view.".to_string();
    let mut code = "fn main() {\n    // A comment.\n    let answer = 42;\n    println!(\"{answer}\");\n}".to_string();
    let (mut volume, mut low, mut high, mut level, mut height) = (0.7, 20., 80., 3., 0.4);
    let mut speed = 1.5;
    let mut lives = 3.;
    let mut quality = 1;
    let mut color = Color::rgba(0.2, 0.55, 0.9, 1.);
    let mut date = Date::new(2026, 12, 25).unwrap_or_default();
    let mut jump = UiInputButton::Key(KeyCode::Space);
    let mut stars = 3;
    let (mut bold, mut italic) = (true, false);
    let mut view = View::List;
    let mut tags = [true, false, true, false];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        ui.ui_root().with_color(Color::rgba(0.004, 0.005, 0.008, 1.)).draw();
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        let column = UiVec::new(UiFloat::monitor_min(0.5), UiFloat::ZERO);

        // The texts.
        {
            let mut left = columns.ui_panel(column, UiSeparatorAxis::Y);
            left.ui_title("Texts");
            left.ui_property("Name").ui_text_input(&mut name);
            {
                let mut row = left.ui_property("Password");
                row.ui_set_next_size(UiVec::ZERO);
                UiTextInput::password().show(&mut *row, &mut password);
            }
            if UiTextInput::search().with_placeholder("Search a fruit").show(&mut *left, &mut search).value.changed {
                left.ui_toast(ui_format!("Search: {search}"));
            }
            let fruits = ["Apple", "Banana", "Cherry", "Grape", "Lemon", "Mango", "Orange", "Peach"];
            let found = fruits.iter().filter(|fruit| str::contains(&fruit.to_lowercase(), search.to_lowercase().as_str())).count();
            left.ui_add(UiText::caption(ui_format!("{found} fruits match")));
            UiTextInput::multiline(3).with_placeholder("Notes").show(&mut *left, &mut notes);
            UiTextInput::code(5).show(&mut *left, &mut code);
            left.ui_add(UiText::caption("A keyboard on the screen: it types in the text focused last."));
            left.ui_add(UiVirtualKeyboard::new());
        }

        // The numbers and the choices.
        {
            let mut middle = columns.ui_panel(column, UiSeparatorAxis::Y);
            middle.ui_title("Numbers");
            middle.ui_property("Speed").ui_number(&mut speed, 0., 10.);
            {
                let mut row = middle.ui_property("Lives (spin box)");
                let output = UiNumberInput::new(lives).with_range(0., 9.).with_continuity(Continuity::Discrete).with_buttons().show(&mut *row);
                lives = output.value.value;
            }
            middle.ui_property("Volume").ui_slider(&mut volume, 0., 1.);
            middle.ui_property("Range").ui_range_slider(&mut low, &mut high, 0., 100.);
            {
                let mut row = middle.ui_property("Level");
                level = row.ui_add(UiSlider::new(level, 1., 10.).with_continuity(Continuity::Discrete).with_value_shown(0)).value.value;
            }
            middle.ui_property("Quality").ui_combo_box(&mut quality, &["Low", "Medium", "High", "Ultra"]);
            middle.ui_property("Color").ui_color(&mut color);
            middle.ui_property("Date").ui_date(&mut date);
            {
                let mut row = middle.ui_property("Jump");
                if let Some(button) = row.ui_add(UiKeyBinding::new(jump.clone())).value {
                    jump = button;
                }
            }
            middle.ui_property("Rating").ui_rating(&mut stars, 5);
            middle.ui_separator();
            middle.ui_title("Toggles");
            {
                let mut row = middle.ui_container(UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.045)), UiSeparatorAxis::X);
                bold = row.ui_add(UiCheckbox::new(bold).with_text("Bold").with_look(UiToggleLook::Button)).value.checked;
                italic = row.ui_add(UiCheckbox::new(italic).with_text("Italic").with_look(UiToggleLook::Button)).value.checked;
            }
            middle.ui_add(UiText::caption("A segmented control: radios drawn as buttons"));
            middle.ui_radios(&mut view, &[(View::List, "List"), (View::Grid, "Grid"), (View::Map, "Map")], UiToggleLook::Button);
            middle.ui_add(UiText::caption("Chips"));
            let mut chips = middle.ui_flow(UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.1)), UiFlow::WRAP);
            for (tag, name) in tags.iter_mut().zip(["Rust", "Games", "Ui", "Web"]) {
                chips.ui_id(name);
                *tag = chips.ui_add(UiCheckbox::new(*tag).with_text(name).with_look(UiToggleLook::Chip)).value.checked;
            }
        }

        // A vertical slider, and what was chosen.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Values");
        right.ui_add(UiText::caption(ui_format!("{name}, {} chars of password", password.len())));
        right.ui_add(UiText::caption(ui_format!("Speed {speed:.2}, lives {lives}, volume {volume:.2}")));
        right.ui_add(UiText::caption(ui_format!("Range {low:.0} to {high:.0}, level {level}")));
        right.ui_add(UiText::caption(ui_format!("Date {date}, jump with {}", jump.name())));
        right.ui_add(UiText::caption(ui_format!("View {view:?}, {stars} stars")));
        right.ui_add(UiText::caption("Height:"));
        height = right.ui_add(UiSlider::new(height, 0., 1.).with_vertical(true).with_size(UiVec::new(UiFloat::monitor_min(0.04), UiFloat::monitor_min(0.2)))).value.value;
        right.ui_progress_bar(height);
        let swatch = right.ui_add(UiColorButton::new(color).with_size(UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.05)))).value;
        color = swatch;
    }
}
