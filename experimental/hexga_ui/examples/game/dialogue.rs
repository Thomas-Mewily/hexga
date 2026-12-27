//! A dialogue of a game with `hexga_ui`: revealed char by char, with choices, and a prompt that follows the device used last.
//!
//! - Click the dialogue (or press `Enter`) to show the whole line, then to go on.
//!
//! Run with `cargo run -p hexga_ui --example dialogue`
use hexga_engine::prelude::*;

/// Who speaks, and the line.
const LINES: &[(&str, &str)] = &[
    ("Guard", "Halt! Who goes there?"),
    ("You", "A traveler, looking for the old tower in the north."),
    ("Guard", "The tower? Nobody came back from it. Do you still want to go?"),
];

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: dialogue".to_string());
    let mut line = 0;

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Dialogue");
        let (speaker, text) = LINES[line];
        let last = line + 1 == LINES.len();
        let choices: &[&str] = if last { &["Yes, I go", "No, I stay"] } else { &[] };
        // Another id for each line: it is revealed again.
        panel.ui_id(line);
        let dialogue = panel.ui_add(UiDialogueBox::new(text).with_speaker(speaker).with_choices(choices).with_speed(30.)).value;
        if dialogue.next {
            line += 1;
        }
        if let Some(choice) = dialogue.choice {
            panel.ui_toast(ui_format!("You chose: {}", choices[choice]));
            line = 0;
        }
        let device = panel.ui_device();
        panel.ui_add(UiInputIcon::prompt(device, KeyCode::Enter, GamepadButton::South).with_text("Go on"));
    }
}
