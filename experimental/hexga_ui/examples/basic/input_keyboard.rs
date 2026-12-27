//! A keyboard in `hexga_ui`, with what its keys do. The key clicked is written. Its letters (QWERTY, AZERTY, QWERTZ) and its
//! numeric keypad can be changed.
//!
//! Run with `cargo run -p hexga_ui --example input_keyboard`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: input keyboard".to_string());
    let m = UiFloat::monitor_min;

    // Where the keys are: `W` is written `Z` on an AZERTY keyboard.
    let labels = [
        (KeyCode::Escape, "Menu"),
        (KeyCode::Digit1, "Sword"),
        (KeyCode::Digit2, "Bow"),
        (KeyCode::Digit3, "Bomb"),
        (KeyCode::Tab, "Inventory"),
        (KeyCode::W, "Forward"),
        (KeyCode::E, "Open"),
        (KeyCode::R, "Reload"),
        (KeyCode::A, "Left"),
        (KeyCode::S, "Backward"),
        (KeyCode::D, "Right"),
        (KeyCode::ShiftLeft, "Run"),
        (KeyCode::ControlLeft, "Crouch"),
        (KeyCode::Space, "Jump"),
        (KeyCode::Up, "Look up"),
        (KeyCode::Down, "Look down"),
        // Only shown with the numeric keypad.
        (KeyCode::Numpad5, "Center the view"),
        (KeyCode::NumpadAdd, "Zoom"),
    ];
    let keyboard = UiTutoKeyboard::new().with_labels(&labels);
    // Another look: only the names of the keys with a label.
    let mut used = UiTutoKeyboard::new().with_names(UiTutoNames::Used).with_layout(UiKeyboardLayout::Azerty);
    for (code, text) in [(KeyCode::W, "Forward"), (KeyCode::Enter, "Chat")] {
        if let Some(key) = used.get_mut(code) {
            key.label = UiTutoLabel::new(UiTutoText::new(text).with_color(Color::rgba(1., 0.75, 0.2, 1.))).with_line(UiTutoLine::new().with_dashed(true));
        }
    }
    let layouts = [(UiKeyboardLayout::System, "System"), (UiKeyboardLayout::Qwerty, "QWERTY"), (UiKeyboardLayout::Azerty, "AZERTY"), (UiKeyboardLayout::Qwertz, "QWERTZ")];
    let (mut layout, mut numpad) = (UiKeyboardLayout::System, false);
    let mut clicked = None;

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        // Pressed half of the time, to show it.
        let pressed: &[KeyCode] = if (ui.ui_time() * 1.5).fract() < 0.5 { &[KeyCode::W, KeyCode::Space] } else { &[] };
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Keyboard");
        {
            let mut row = panel.ui_container(UiVec::new(UiFloat::ZERO, m(0.06)), UiSeparatorAxis::X);
            row.ui_checkbox(&mut numpad, "Numeric keypad");
            row.ui_radios(&mut layout, &layouts, UiChoiceLook::Button);
        }
        clicked = panel.ui_add(keyboard.with_layout(layout).with_numpad(numpad).with_pressed(pressed).with_size(UiVec::new(UiFloat::ZERO, m(0.47)))).value.or(clicked);
        match clicked {
            Some(code) => panel.ui_text(ui_format!("Clicked: {code:?}")),
            None => panel.ui_text("Click a key"),
        };
        panel.ui_separator();
        panel.ui_add(used.with_size(UiVec::new(UiFloat::ZERO, m(0.17))));
    }
}
