//! The ui of a game with `hexga_ui`: an arena where a click shows a floating damage, a stick on the screen that moves the
//! player, a health bar, abilities with a cooldown over their icon (a stack), a prompt that follows the device used last, a
//! dialogue revealed char by char with choices, and a radial menu.
//!
//! - Drag the stick on the screen to move the player (a touch screen works too).
//! - Click the arena to hit it, click an ability to use it.
//! - Click the dialogue (or press `Enter`) to show the whole line, then to go on.
//!
//! Run with `cargo run -p hexga_ui --example game_ui`
use hexga_engine::prelude::*;

/// Who speaks, and the line.
const LINES: &[(&str, &str)] = &[
    ("Guard", "Halt! Who goes there?"),
    ("You", "A traveler, looking for the old tower in the north."),
    ("Guard", "The tower? Nobody came back from it. Do you still want to go?"),
];

struct Ability {
    name: &'static str,
    key: KeyCode,
    color: Color,
    /// In seconds.
    cooldown: float,
    used: float,
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: game ui".to_string());
    let m = UiFloat::monitor_min;
    // From 0 to 1 in the arena, `y` going up.
    let mut player = vec2(0.5, 0.5);
    let mut health: float = 0.8;
    // Where, what, and when.
    let mut floating: Vec<(Vec2, String, float)> = Vec::new();
    let mut abilities = [
        Ability { name: "Fire", key: KeyCode::Q, color: Color::rgba(0.85, 0.35, 0.2, 1.), cooldown: 2., used: -10. },
        Ability { name: "Ice", key: KeyCode::W, color: Color::rgba(0.3, 0.6, 0.9, 1.), cooldown: 4., used: -10. },
        Ability { name: "Heal", key: KeyCode::E, color: Color::rgba(0.35, 0.75, 0.4, 1.), cooldown: 6., used: -10. },
    ];
    let mut line = 0;
    let mut pointed = None;
    let mut first = true;

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        let (time, dt) = (ui.ui_time(), ui.ui_dt());
        if first {
            // In its cooldown at the start, to show it.
            abilities[1].used = time;
            first = false;
        }
        ui.ui_root().with_color(Color::rgba(0.004, 0.005, 0.008, 1.)).draw();
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        let column = UiVec::new(m(0.6), UiFloat::ZERO);

        // The arena, the health, the abilities.
        {
            let mut left = columns.ui_panel(column, UiSeparatorAxis::Y);
            left.ui_title("Arena");
            let arena = left.ui_alloc(UiVec::new(UiFloat::ZERO, m(0.5)));
            let interaction = left.ui_interact(&arena, UiSense::BLOCK);
            let y_up = left.ui_y_up();
            let to_world = |p: Vec2| vec2(arena.rect.pos.x + arena.rect.size.x * p.x, if y_up { arena.rect.pos.y + arena.rect.size.y * p.y } else { arena.rect.pos.y + arena.rect.size.y * (1. - p.y) });
            let at = to_world(player);
            if interaction.clicked
                && let Some(cursor) = left.ui_input().cursor
            {
                let damage = 10 + (time * 37.) as i32 % 20;
                floating.push((left.ui_pixel_to_world(cursor), format!("-{damage}"), time));
            }
            {
                let mut clip = left.ui_clip(arena.clip);
                clip.ui_fill(&arena.rect, Color::rgba(0.08, 0.11, 0.09, 1.));
                let radius = arena.rect.size.y * 0.04;
                clip.ui_paint(|_, painter, style| {
                    painter.paint_ellipse(at, Vec2::splat(radius), style.color.accent);
                    painter.paint_outline(arena.rect, painter.paint_world(style.line), style.color.text_dim);
                });
                // Above the player.
                let bar = Rect2::new(vec2(at.x - radius * 1.5, if y_up { at.y + radius * 1.4 } else { at.y - radius * 1.8 }), vec2(radius * 3., radius * 0.4));
                clip.ui_fill(&bar, Color::rgba(0.2, 0.05, 0.05, 1.));
                clip.ui_fill(&Rect2::new(bar.pos, vec2(bar.size.x * health, bar.size.y)), Color::rgba(0.85, 0.2, 0.2, 1.));
                floating.retain(|(_, _, since)| time - since < 1.2);
                for (pos, text, since) in &floating {
                    clip.ui_floating_text(*pos, text.as_str(), time - since, 1.2);
                }
            }
            {
                let mut row = left.ui_property("Health");
                row.ui_add(UiProgressBar::from_range(health * 100., 0., 100.));
            }
            health = (health + dt * 0.02).min(1.);

            left.ui_add(UiText::caption("Abilities: click one, then wait for its cooldown"));
            let mut row = left.ui_container(UiVec::new(UiFloat::ZERO, m(0.11)), UiSeparatorAxis::X);
            for ability in &mut abilities {
                let mut slot = row.ui_flow(UiVec::new(m(0.11), UiFloat::ZERO), UiFlow::Stack);
                let icon = slot.ui_alloc(UiVec::ZERO);
                let ready = time - ability.used >= ability.cooldown;
                if slot.ui_interact(&icon, UiSense::CLICK).clicked && ready {
                    ability.used = time;
                    if ability.name == "Heal" {
                        health = (health + 0.3).min(1.);
                        floating.push((at, "+30".to_string(), time));
                    } else {
                        floating.push((at, ability.name.to_string(), time));
                    }
                }
                slot.ui_fill(&icon.rect, ability.color);
                slot.ui_align(UiAlign::CENTER).ui_add(UiText::new(ability.name));
                if !ready {
                    slot.ui_add(UiProgressBar::new((time - ability.used) / ability.cooldown).with_shape(UiProgressShape::Pie).with_shade(true));
                }
                slot.ui_align(UiAlign::TOP_LEFT).ui_add(UiInputIcon::new(ability.key));
            }
        }

        // A dialogue, a radial menu, a stick.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Dialogue");
        let (speaker, text) = LINES[line];
        let last = line + 1 == LINES.len();
        let choices: &[&str] = if last { &["Yes, I go", "No, I stay"] } else { &[] };
        right.ui_id(line);
        let dialogue = right.ui_add(UiDialogueBox::new(text).with_speaker(speaker).with_choices(choices).with_speed(30.)).value;
        if dialogue.next {
            line += 1;
        }
        if let Some(choice) = dialogue.choice {
            right.ui_toast(ui_format!("You chose: {}", choices[choice]));
            line = 0;
        }
        {
            let device = right.ui_device();
            right.ui_add(UiInputIcon::prompt(device, KeyCode::Enter, GamepadButton::South).with_text("Go on"));
        }
        let mut row = right.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        {
            let mut menu = row.ui_container(UiVec::new(m(0.38), UiFloat::ZERO), UiSeparatorAxis::Y);
            menu.ui_title("Radial menu");
            let radial = menu.ui_add(UiRadialMenu::new(&["Heal", "Attack", "Defend", "Flee", "Item", "Magic"]).with_size(UiVec::new(m(0.3), m(0.3)))).value;
            pointed = radial.hot.or(pointed);
            if let Some(chosen) = radial.chosen {
                menu.ui_toast(ui_format!("Action {chosen}"));
            }
            menu.ui_add(UiText::caption(ui_format!("Pointed at: {pointed:?}")));
        }
        let mut stick = row.ui_container(UiVec::ZERO, UiSeparatorAxis::Y);
        stick.ui_title("Stick");
        let direction = stick.ui_add(UiVirtualJoystick::new().with_size(UiVec::new(m(0.22), m(0.22)))).value;
        player = (player + direction * dt * 0.5).clamp(Vec2::ZERO, Vec2::ONE);
        stick.ui_add(UiText::caption(ui_format!("{:.2}, {:.2}", direction.x, direction.y)));
    }
}
