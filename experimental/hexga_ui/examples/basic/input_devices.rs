//! A whole gamepad and a mouse in `hexga_ui`, with what each of their buttons does.
//!
//! Run with `cargo run -p hexga_ui --example input_devices`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: input devices".to_string());
    let m = UiFloat::monitor_min;

    // What each button does.
    let gamepad_labels = [
        (GamepadButton::LeftTrigger2, "Aim"),
        (GamepadButton::LeftTrigger, "Previous weapon"),
        (GamepadButton::RightTrigger2, "Shoot"),
        (GamepadButton::RightTrigger, "Next weapon"),
        (GamepadButton::Select, "Map"),
        (GamepadButton::Start, "Pause"),
        (GamepadButton::Mode, "Home"),
        (GamepadButton::DPadUp, "Torch"),
        (GamepadButton::DPadDown, "Potion"),
        (GamepadButton::DPadLeft, "Previous spell"),
        (GamepadButton::DPadRight, "Next spell"),
        (GamepadButton::North, "Swap"),
        (GamepadButton::South, "Jump"),
        (GamepadButton::West, "Attack"),
        (GamepadButton::East, "Dodge"),
        (GamepadButton::LeftThumb, "Move / Run"),
        (GamepadButton::RightThumb, "Look / Lock"),
    ];
    let mouse_labels = [
        (MouseButton::Left, "Shoot"),
        (MouseButton::Right, "Aim"),
        (MouseButton::Middle, "Change weapon"),
        (MouseButton::Forward, "Next spell"),
        (MouseButton::Back, "Previous spell"),
    ];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        let time = ui.ui_time();
        // Pressed half of the time, to show it.
        let pressed = (time * 1.5).fract() < 0.5;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Devices");
        let buttons: &[GamepadButton] = if pressed { &[GamepadButton::South, GamepadButton::RightTrigger] } else { &[] };
        let stick = vec2(time.cos(), time.sin()) * 0.8;
        panel.ui_add(UiTutoGamepad::new().with_pressed(buttons).with_sticks(stick, Vec2::ZERO).with_labels(&gamepad_labels).with_battery(UiBatterie::new(0.7).with_percent(true)).with_size(UiVec::new(UiFloat::ZERO, m(0.49))));
        panel.ui_separator();
        let clicks: &[MouseButton] = if pressed { &[MouseButton::Left] } else { &[] };
        panel.ui_add(UiTutoMouse::new().with_pressed(clicks).with_labels(&mouse_labels).with_size(UiVec::new(UiFloat::ZERO, m(0.24))));
    }
}
