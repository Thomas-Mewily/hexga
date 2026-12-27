//! The states of a button with a `ColorMix`: it is drawn once, in its own colors, and the mix does the rest.
//!
//! - Top: each state. Normal, hovered (the brightness), pressed (more black), disabled (no saturation, half transparent).
//! - Bottom: real buttons. The first one enables or disables the second one, and each click on the second one shifts the hue of
//!   every button.
//!
//! Run with `cargo run -p hexga_engine --example color_mix_button`
use hexga_engine::prelude::*;

#[derive(Clone, Copy)]
enum State {
    Normal,
    Hovered,
    Pressed,
    Disabled,
}
impl State {
    fn color_mix(self) -> ColorMix {
        match self {
            State::Normal => ColorMix::IDENTITY,
            State::Hovered => ColorMix::brightness(0.15),
            State::Pressed => ColorMix::black(0.4),
            State::Disabled => ColorMix::saturation(0.).with_opacity(0.5),
        }
    }
}

/// Doesn't know anything about the states, but all its colors follow them: the border, the background, the icon and the text.
fn draw_button(rect: Rect2, text: &str, color: Color) {
    let border = 0.1;
    Draw.quad().rect(rect).color(Color::WHITE);
    Draw.quad().rect(rect2(rect.pos.x + border, rect.pos.y + border, rect.size.x - 2. * border, rect.size.y - 2. * border)).color(color);
    Draw.circle().center(rect.pos + vec2(0.65, rect.size.y / 2.)).radius(0.3).color(Color::YELLOW);
    Draw.text(text).pos(rect.pos + vec2(1.15, 0.55)).size(0.5).color(Color::WHITE);
}

#[hexga_engine::main]
async fn main() {
    let blue = Color::rgb(0.05, 0.15, 0.6);
    let mut enabled = true;
    let mut hue = Angle::ZERO;

    loop {
        AppLoop.next_frame().await;
        Draw.clear_target(Color::rgb(0.02, 0.02, 0.03));

        let focused = Draw.focus(Rect2::ASPECT_16_9);
        let mouse = focused.pixel_to_world(Input.mouse_pos());

        // Added to the mix of each button below.
        let _hue = Draw.scope_hue(hue);

        let states = [("Normal", State::Normal), ("Hovered", State::Hovered), ("Pressed", State::Pressed), ("Disabled", State::Disabled)];
        for (i, (text, state)) in states.into_iter().enumerate() {
            let _state = Draw.scope_color_mix(state.color_mix());
            draw_button(rect2(0.5 + 3.8 * i as float, 5.5, 3.6, 1.4), text, blue);
        }

        // `true` when it is clicked.
        let button = |rect: Rect2, text: &str, enabled: bool| {
            let hovered = rect.is_inside(mouse);
            let state = match (enabled, hovered, Input.is_down(MouseButton::Left)) {
                (false, _, _) => State::Disabled,
                (true, true, true) => State::Pressed,
                (true, true, false) => State::Hovered,
                (true, false, _) => State::Normal,
            };
            let _state = Draw.scope_color_mix(state.color_mix());
            draw_button(rect, text, blue);
            enabled && hovered && Input.is_pressed(MouseButton::Left)
        };
        if button(rect2(1.5, 2., 6., 1.4), if enabled { "Disable" } else { "Enable" }, true) {
            enabled = !enabled;
        }
        if button(rect2(8.5, 2., 6., 1.4), "Shift the hue", enabled) {
            hue = hue + 45.degree();
        }
    }
}
