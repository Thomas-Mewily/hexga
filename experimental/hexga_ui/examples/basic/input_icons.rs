//! The icons of the buttons to press in `hexga_ui`: keys, the mouse, a gamepad, and a prompt that follows the device used last.
//!
//! - Press a key, then a button of a gamepad: the prompt `Back` follows the device used last.
//!
//! Run with `cargo run -p hexga_ui --example input_icons`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: input icons".to_string());

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        // Pressed half of the time, to show it.
        let pressed = (ui.ui_time() * 1.5).fract() < 0.5;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Buttons");
        panel.ui_add(UiInputIcon::new(KeyCode::E).with_text("Open"));
        panel.ui_add(UiInputIcon::new(KeyCode::Space).with_pressed(pressed).with_text("Jump"));
        panel.ui_add(UiInputIcon::new(MouseButton::Left).with_text("Shoot"));
        panel.ui_add(UiInputIcon::new(GamepadButton::South).with_text("Confirm"));
        // The key, or the button of the gamepad: from the device used last.
        let device = panel.ui_device();
        panel.ui_add(UiInputIcon::prompt(device, KeyCode::Escape, GamepadButton::East).with_text("Back (the last device)"));
    }
}
