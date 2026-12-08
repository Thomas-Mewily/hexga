//! A gamepad on screen: the sticks move the dots, the face buttons, the D-pad, the triggers and the menu buttons light up.
//!
//! The first connected gamepad is the one read. Connect or disconnect one while it runs: the count is printed.
//! The sticks have a dead zone, so they stay still when released.
//!
//! Needs the `engine_controller` feature (enabled by default). Run with `cargo run -p hexga_engine --example controller`
use hexga_engine::prelude::*;

/// The colour of a button: its own colour when down, dark grey when up.
fn lit(down: bool, color: Color) -> Color {
    if down { color } else { Color::rgb(0.2, 0.2, 0.2) }
}

/// A stick as a 2D vector, in `[-1, 1]` on each axis, with a dead zone around the center.
fn stick(input: &InputState, pad: Option<GamepadId>, x: GamepadAxis, y: GamepadAxis) -> Vec2 {
    let Some(pad) = pad else {
        return Vec2::ZERO;
    };
    let v = vec2(input.gamepad_axis(pad, x), input.gamepad_axis(pad, y));
    let dead_zone = 0.1;
    if (v.x * v.x + v.y * v.y).sqrt() < dead_zone { Vec2::ZERO } else { v }
}

#[hexga_engine::main]
async fn main() {
    println!("Connect a gamepad, then press its buttons.");
    let mut connected = 0;

    loop {
        AppLoop.next_frame().await;

        // A copy of the state of this frame, so the axes and the buttons are read consistently.
        let input = Input.state();
        let pad = input.gamepads().next();

        let count = input.gamepads().count();
        if count != connected {
            println!("{count} gamepad(s) connected");
            connected = count;
        }

        // Sticks: the left one moves the left dot, the right one the right dot. Pressing a stick lights its base.
        let left = stick(&input, pad, GamepadAxis::LeftStickX, GamepadAxis::LeftStickY);
        let right = stick(&input, pad, GamepadAxis::RightStickX, GamepadAxis::RightStickY);
        let sticks = [
            (vec2(-0.5, 0.0), left, GamepadButton::LeftThumb),
            (vec2(0.5, 0.0), right, GamepadButton::RightThumb),
        ];
        for (center, offset, thumb) in sticks {
            Draw.circle(DrawCircle::new(center, 0.4, lit(input.is_down(thumb), Color::CYAN)));
            Draw.circle(DrawCircle::new(center + offset * 0.4, 0.08, Color::WHITE));
        }

        // Face buttons, bottom right: South (A) is green, East (B) red, North (Y) yellow, West (X) blue.
        let face = vec2(0.8, -0.7);
        let spacing = 0.13;
        let face_buttons = [
            (vec2(0.0, -1.0), GamepadButton::South, Color::GREEN),
            (vec2(1.0, 0.0), GamepadButton::East, Color::RED),
            (vec2(0.0, 1.0), GamepadButton::North, Color::YELLOW),
            (vec2(-1.0, 0.0), GamepadButton::West, Color::BLUE),
        ];
        for (dir, button, color) in face_buttons {
            Draw.circle(DrawCircle::new(face + dir * spacing, 0.05, lit(input.is_down(button), color)));
        }

        // D-pad, bottom left.
        let dpad = vec2(-0.8, -0.7);
        let dpad_buttons = [
            (vec2(0.0, 1.0), GamepadButton::DPadUp),
            (vec2(0.0, -1.0), GamepadButton::DPadDown),
            (vec2(-1.0, 0.0), GamepadButton::DPadLeft),
            (vec2(1.0, 0.0), GamepadButton::DPadRight),
        ];
        for (dir, button) in dpad_buttons {
            let center = dpad + dir * 0.13;
            Draw.quad(DrawQuad::new(Rect2::new(center - vec2(0.05, 0.05), vec2(0.1, 0.1)), lit(input.is_down(button), Color::WHITE)));
        }

        // Shoulder buttons, triggers, menu buttons: a row at the top, from left to right.
        let row = [
            GamepadButton::LeftTrigger2,
            GamepadButton::LeftTrigger,
            GamepadButton::Select,
            GamepadButton::Mode,
            GamepadButton::Start,
            GamepadButton::RightTrigger,
            GamepadButton::RightTrigger2,
        ];
        for (i, button) in row.into_iter().enumerate() {
            let x = -0.6 + i as float * 0.2;
            Draw.quad(DrawQuad::new(Rect2::new(vec2(x - 0.07, 0.8), vec2(0.14, 0.1)), lit(input.is_down(button), Color::ORANGE)));
        }
    }
}
