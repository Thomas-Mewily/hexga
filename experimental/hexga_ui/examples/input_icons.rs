//! The icons of the buttons to press in `hexga_ui`: keys, the mouse, a gamepad, a prompt that follows the device used last,
//! and a whole gamepad and a mouse with what their buttons do.
//!
//! - Press a key, then a button of a gamepad: the prompt `Back` follows the device used last.
//!
//! Run with `cargo run -p hexga_ui --example input_icons`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: input icons".to_string());
    let m = UiFloat::monitor_min;
    let labels = [(GamepadButton::South, "Jump"), (GamepadButton::West, "Attack"), (GamepadButton::RightTrigger, "Shield")];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        let time = ui.ui_time();
        // Pressed half of the time, to show it.
        let pressed = (time * 1.5).fract() < 0.5;
        ui.ui_root().with_color(Color::rgba(0.004, 0.005, 0.008, 1.)).draw();
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);

        // Buttons.
        {
            let mut left = columns.ui_panel(UiVec::new(m(0.7), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Buttons");
            left.ui_add(UiInputIcon::new(KeyCode::E).with_text("Open"));
            left.ui_add(UiInputIcon::new(KeyCode::Space).with_pressed(pressed).with_text("Jump"));
            left.ui_add(UiInputIcon::new(MouseButton::Left).with_text("Shoot"));
            left.ui_add(UiInputIcon::new(GamepadButton::South).with_text("Confirm"));
            // The key, or the button of the gamepad: from the device used last.
            let device = left.ui_device();
            left.ui_add(UiInputIcon::prompt(device, KeyCode::Escape, GamepadButton::East).with_text("Back (the last device)"));
        }

        // Devices.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Devices");
        let buttons: &[GamepadButton] = if pressed { &[GamepadButton::South, GamepadButton::RightTrigger] } else { &[] };
        let stick = vec2(time.cos(), time.sin()) * 0.8;
        right.ui_add(UiController::new().with_pressed(buttons).with_sticks(stick, Vec2::ZERO).with_labels(&labels).with_battery(Some(0.7)).with_size(UiVec::new(UiFloat::ZERO, m(0.42))));
        let clicks: &[MouseButton] = if pressed { &[MouseButton::Left] } else { &[] };
        right.ui_add(UiMouse::new().with_pressed(clicks).with_labels(&[(MouseButton::Left, "Shoot"), (MouseButton::Right, "Aim")]).with_size(UiVec::new(UiFloat::ZERO, m(0.26))));
    }
}
