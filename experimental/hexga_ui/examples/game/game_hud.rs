//! The hud of a game with `hexga_ui`: an arena where a click shows a floating damage, a health bar, abilities with a cooldown
//! over their icon (a stack), and a stick on the screen that moves the player.
//!
//! - Drag the stick on the screen to move the player (a touch screen works too).
//! - Click the arena to hit it, click an ability to use it.
//!
//! Run with `cargo run -p hexga_ui --example game_hud`
use hexga_engine::prelude::*;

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
    CurrentWindow.set_title("hexga_ui: game hud".to_string());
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

        // The arena, the health, the abilities.
        {
            let mut left = columns.ui_panel(UiVec::new(m(1.05), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Arena");
            let arena = left.ui_alloc(UiVec::new(UiFloat::ZERO, m(0.55)));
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
                clip.ui_paint(|_, ui, style| {
                    DrawWith::new(style.color.accent, DrawEllipse::new(at, Vec2::splat(radius))).draw_in(ui);
                    DrawOutline::new(arena.rect).with_thickness(ui.ui_world(&style.line)).with_align(-1.).with_color(style.color.text_dim).draw_in(ui);
                });
                // Above the player.
                let bar = Rect2::new(vec2(at.x - radius * 1.5, if y_up { at.y + radius * 1.4 } else { at.y - radius * 1.8 }), vec2(radius * 3., radius * 0.4));
                clip.ui_fill(&bar, Color::rgba(0.2, 0.05, 0.05, 1.));
                clip.ui_fill(&Rect2::new(bar.pos, vec2(bar.size.x * health, bar.size.y)), Color::rgba(0.85, 0.2, 0.2, 1.));
                floating.retain(|(_, _, since)| time - since < 1.2);
                for (pos, text, since) in &floating {
                    clip.ui_floating_text(*pos, text.as_str(), Duration::from_secs(time - since), Duration::from_secs(1.2));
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

        // A stick.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Stick");
        let direction = right.ui_add(UiVirtualJoystick::new().with_size(UiVec::new(m(0.3), m(0.3)))).value;
        player = (player + direction * dt * 0.5).clamp(Vec2::ZERO, Vec2::ONE);
        right.ui_add(UiText::caption(ui_format!("{:.2}, {:.2}", direction.x, direction.y)));
    }
}
