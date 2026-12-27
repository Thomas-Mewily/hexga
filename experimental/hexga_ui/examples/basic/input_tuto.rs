//! What the buttons do in `hexga_ui`: the ways to give the labels of a gamepad and of a mouse, their look, and their parts alone.
//!
//! Run with `cargo run -p hexga_ui --example input_tuto`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: input tuto".to_string());
    let m = UiFloat::monitor_min;
    let (gold, blue) = (Color::rgba(1., 0.75, 0.2, 1.), Color::rgba(0.35, 0.65, 1., 1.));

    // By editing the buttons. Only the names of the ones with a label are shown.
    let mut edited = UiTutoGamepad::new().with_names(UiTutoNames::Used).with_battery(UiBatterie::new(0.15));
    edited.south.label = "Jump".into();
    edited.right_trigger2.label = UiTutoLabel::new(UiTutoText::new("Shoot").with_color(gold));
    edited.left_stick.button.label = UiTutoLabel::new("Move").with_line(UiTutoLine::new().with_dashed(true).with_color(blue));
    edited.dpad.up.label = UiTutoLabel::new("Torch").with_line(None);
    // Elsewhere than in the columns: under the gamepad.
    let line = UiTutoLine::new().with_diagonal(true).with_dashed(true);
    edited.right_stick.button.label = UiTutoLabel::new("Look").with_offset(UiVec::new(m(-0.05), m(0.1))).with_line(line);

    // By the index of the buttons, in the order of `GamepadButton`: an empty text isn't shown. No name on the buttons.
    let by_index = UiTutoGamepad::new().with_names(UiTutoNames::None).with_texts(&["Jump", "Dodge", "Swap", "Attack", "", "", "Previous", "Aim", "Next", "Shoot"]);
    // Left, right, middle, back, forward.
    let mouse = UiTutoMouse::new().with_texts(&["Shoot", "Aim", "Weapon"]);

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("What the buttons do");
        {
            let mut row = panel.ui_container(UiVec::new(UiFloat::ZERO, m(0.46)), UiSeparatorAxis::X);
            row.ui_add(edited.with_size(UiVec::new(m(0.72), m(0.4))));
            row.ui_add(by_index.with_size(UiVec::new(m(0.72), m(0.4))));
        }
        panel.ui_separator();
        let mut row = panel.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        row.ui_add(mouse.with_size(UiVec::new(m(0.45), m(0.24))));
        row.ui_add(UiTutoDpad::new().with_texts(&["Torch", "Potion", "Previous", "Next"]));
        row.ui_add(UiTutoStick::left().with_label("Move"));
        let mut column = row.ui_container(UiVec::ZERO, UiSeparatorAxis::Y);
        column.ui_add(UiTutoButton::new(KeyCode::Space).with_label("Jump"));
        column.ui_add(UiTutoButton::new(GamepadButton::West).with_label(UiTutoText::new("Attack").with_size(m(0.04))).with_pressed(true));
        column.ui_add(UiTutoButton::new(MouseButton::Left).with_label(UiTutoLabel::new("Shoot").with_line(None)));
        column.ui_add(UiBatterie::new(0.45).with_percent(true));
    }
}
