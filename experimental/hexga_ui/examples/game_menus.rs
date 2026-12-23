//! The choices of a game with `hexga_ui`: a dialogue revealed char by char with choices (and a prompt that follows the device
//! used last), and a radial menu.
//!
//! - Click the dialogue (or press `Enter`) to show the whole line, then to go on.
//! - Point at a part of the radial menu, click to choose it.
//!
//! Run with `cargo run -p hexga_ui --example game_menus`
use hexga_engine::prelude::*;

/// Who speaks, and the line.
const LINES: &[(&str, &str)] = &[
    ("Guard", "Halt! Who goes there?"),
    ("You", "A traveler, looking for the old tower in the north."),
    ("Guard", "The tower? Nobody came back from it. Do you still want to go?"),
];
const ACTIONS: &[&str] = &["Heal", "Attack", "Defend", "Flee", "Item", "Magic"];

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: game menus".to_string());
    let m = UiFloat::monitor_min;
    let mut line = 0;
    let mut pointed = None;

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        ui.ui_root().with_color(Color::rgba(0.004, 0.005, 0.008, 1.)).draw();
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);

        // A dialogue.
        {
            let mut left = columns.ui_panel(UiVec::new(m(0.95), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Dialogue");
            let (speaker, text) = LINES[line];
            let last = line + 1 == LINES.len();
            let choices: &[&str] = if last { &["Yes, I go", "No, I stay"] } else { &[] };
            // Another id for each line: it is revealed again.
            left.ui_id(line);
            let dialogue = left.ui_add(UiDialogueBox::new(text).with_speaker(speaker).with_choices(choices).with_speed(30.)).value;
            if dialogue.next {
                line += 1;
            }
            if let Some(choice) = dialogue.choice {
                left.ui_toast(ui_format!("You chose: {}", choices[choice]));
                line = 0;
            }
            let device = left.ui_device();
            left.ui_add(UiInputIcon::prompt(device, KeyCode::Enter, GamepadButton::South).with_text("Go on"));
        }

        // A radial menu.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Radial menu");
        let radial = right.ui_add(UiRadialMenu::new(ACTIONS).with_size(UiVec::new(m(0.42), m(0.42)))).value;
        pointed = radial.hot.or(pointed);
        if let Some(chosen) = radial.chosen {
            right.ui_toast(ui_format!("{}", ACTIONS[chosen]));
        }
        match pointed {
            Some(action) => right.ui_add(UiText::caption(ui_format!("Pointed at: {}", ACTIONS[action]))),
            None => right.ui_add(UiText::caption("Point at a part")),
        };
    }
}
