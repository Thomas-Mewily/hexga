//! The texts of `hexga_ui`: one line, a password, a search, several lines, some code, and a keyboard on the screen that types
//! in the text focused last.
//!
//! - Click a text: it takes the keys. Select with the mouse or `Shift` and the arrows, copy and paste, undo with `Ctrl + Z`.
//! - `Tab` (and `Shift + Tab`) goes from a text to the next one.
//! - The keyboard on the screen: "Shift" for a capital, "?!#" and "àé" show the punctuation and the accents.
//!   Its layout is the one of the system by default (`UiKeyboardLayout::System`: AZERTY in France...), or the one chosen.
//! - The second keyboard only has the digits (`UiKeyboardAllow::Number`): for the code.
//!
//! Run with `cargo run -p hexga_ui --example text_input`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: text input".to_string());
    let m = UiFloat::monitor_min;
    let (mut name, mut password, mut search) = ("Ada".to_string(), "secret".to_string(), String::new());
    let mut notes = "Several lines.\nThe text scrolls\nto keep the cursor in view.\n\nThe wheel scrolls it too,\nor a finger:\nthe cursor doesn't move.".to_string();
    let mut code = "fn main() {\n    // A comment.\n    let answer = 42;\n    println!(\"{answer}\");\n}".to_string();
    let mut pin = String::new();
    let mut layout = UiKeyboardLayout::System;
    let layouts = [(UiKeyboardLayout::System, "System"), (UiKeyboardLayout::Qwerty, "QWERTY"), (UiKeyboardLayout::Azerty, "AZERTY"), (UiKeyboardLayout::Qwertz, "QWERTZ")];
    let fruits = ["Apple", "Banana", "Cherry", "Grape", "Lemon", "Mango", "Orange", "Peach"];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);

        // The texts.
        {
            let mut left = columns.ui_panel(UiVec::new(m(0.85), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("One line");
            left.ui_property("Name").ui_text_input(&mut name);
            {
                let mut row = left.ui_property("Password");
                row.ui_set_next_size(UiVec::ZERO);
                UiTextInput::password().show(&mut *row, &mut password);
            }
            left.ui_property("Code").ui_text_input(&mut pin);
            left.ui_title("Search");
            UiTextInput::search().with_placeholder("Search a fruit").show(&mut *left, &mut search);
            {
                let mut found = left.ui_flow(UiVec::new(UiFloat::ZERO, m(0.06)), UiFlow::WRAP);
                for fruit in fruits.iter().filter(|fruit| str::contains(&fruit.to_lowercase(), search.to_lowercase().as_str())) {
                    found.ui_add(UiText::caption(*fruit));
                }
            }
            left.ui_title("Several lines");
            UiTextInput::multiline(3).with_placeholder("Notes").show(&mut *left, &mut notes);
            left.ui_add(UiText::caption("Some code"));
            UiTextInput::code(5).show(&mut *left, &mut code);
        }

        // A keyboard on the screen, and the texts.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Keyboard");
        right.ui_add(UiText::caption("It types in the text focused last."));
        right.ui_radios(&mut layout, &layouts, UiChoiceLook::Button);
        right.ui_add(UiVirtualKeyboard::new().with_layout(layout));
        right.ui_add(UiText::caption("Only the digits, for the code:"));
        right.ui_add(UiVirtualKeyboard::new().with_allow(UiKeyboardAllow::Number));
        right.ui_separator();
        right.ui_add(UiText::caption(ui_format!("Hello {name}!")));
        right.ui_add(UiText::caption(ui_format!("The password has {} chars", password.len())));
        right.ui_add(UiText::caption(ui_format!("The notes have {} lines", notes.lines().count())));
    }
}
