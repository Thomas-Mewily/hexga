//! What `hexga_ui` shows: plots (a line, bars, a sparkline), repartitions (a pie, a donut, a bar of parts), the shapes of a
//! progress (a bar, a ring, a pie, a cooldown, a spinner), a badge, a table sorted by a click on a column, the icons of the
//! buttons to press (keys, the mouse, a gamepad, a prompt that follows the device used last), a gamepad and a mouse.
//!
//! - Hover a plot or a part of a repartition to see its value.
//! - Click the header of a column to sort the table, drag the bars between the headers to resize the columns.
//!
//! Run with `cargo run -p hexga_ui --example display`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: display".to_string());
    let m = UiFloat::monitor_min;
    let mut frames = Vec::new();
    let mut selected = None;
    let mut sort = None;
    let players = [("Ada", 1200, 42), ("Alan", 950, 37), ("Grace", 1430, 51), ("Linus", 780, 29), ("Margaret", 1610, 58), ("Ken", 1010, 40), ("Tim", 660, 22)];
    let time_spent = [("Code", 45.), ("Art", 25.), ("Music", 15.), ("Tests", 10.), ("Sleep", 5.)];

    loop {
        AppLoop.next_frame().await;
        let time = Draw.ui_time();
        // A value over time, as if it were the time of the frames.
        frames.push(0.016 + 0.004 * (time * 3.).sin() + 0.003 * (time * 11.).sin().max(0.));
        if frames.len() > 120 {
            frames.remove(0);
        }

        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        ui.ui_root().with_color(Color::rgba(0.004, 0.005, 0.008, 1.)).draw();
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        let column = UiVec::new(m(0.5), UiFloat::ZERO);

        // Plots and repartitions.
        {
            let mut left = columns.ui_panel(column, UiSeparatorAxis::Y);
            left.ui_title("Plots");
            left.ui_add(UiPlot::new(&frames).with_range(0., 0.03).with_size(UiVec::new(UiFloat::ZERO, m(0.14))));
            let bars = [3., 5., 2., 8., 6., 9., 4., 7.];
            left.ui_add(UiPlot::new(&bars).with_kind(UiPlotKind::Bar).with_size(UiVec::new(UiFloat::ZERO, m(0.1))));
            {
                let mut row = left.ui_container(UiVec::new(UiFloat::ZERO, m(0.04)), UiSeparatorAxis::X);
                row.ui_add(UiText::new("A sparkline"));
                row.ui_add(UiPlot::sparkline(&frames));
            }
            left.ui_title("Repartitions");
            {
                let mut row = left.ui_container(UiVec::new(UiFloat::ZERO, m(0.16)), UiSeparatorAxis::X);
                row.ui_add(UiRepartition::new(&time_spent).with_legend(true).with_size(UiVec::new(m(0.3), UiFloat::ZERO)));
                row.ui_add(UiRepartition::new(&time_spent).with_shape(UiRepartitionShape::Donut).with_legend(false).with_size(UiVec::new(m(0.15), UiFloat::ZERO)));
            }
            left.ui_add(UiRepartition::new(&time_spent).with_shape(UiRepartitionShape::Bar).with_legend(false).with_size(UiVec::new(UiFloat::ZERO, m(0.04))));
        }

        // Progress, a badge, a table.
        {
            let mut middle = columns.ui_panel(column, UiSeparatorAxis::Y);
            middle.ui_title("Progress");
            let value = (time * 0.2).fract();
            middle.ui_add(UiProgressBar::new(value));
            {
                let mut row = middle.ui_container(UiVec::new(UiFloat::ZERO, m(0.09)), UiSeparatorAxis::X);
                let side = UiVec::new(m(0.075), m(0.075));
                row.ui_add(UiProgressBar::new(value).with_shape(UiProgressShape::Ring).with_size(side));
                row.ui_add(UiProgressBar::new(value).with_shape(UiProgressShape::Pie).with_size(side));
                // A cooldown: the time left shades an icon, in a stack.
                {
                    let mut icon = row.ui_flow(side, UiFlow::Stack);
                    let rect = icon.ui_alloc(UiVec::ZERO).rect;
                    icon.ui_fill(&rect, Color::rgba(0.85, 0.45, 0.2, 1.));
                    icon.ui_align(UiAlign::CENTER).ui_title("Q");
                    icon.ui_add(UiProgressBar::new(value).with_shape(UiProgressShape::Pie).with_shade(true));
                }
                // Without a value: it spins.
                row.ui_add(UiProgressBar::indeterminate().with_shape(UiProgressShape::Ring).with_size(side));
                let inbox = row.ui_set_next_size(UiVec::new(m(0.12), m(0.05))).ui_button("Inbox").rect;
                row.ui_badge(inbox, (time as i32) % 10);
            }
            middle.ui_add(UiProgressBar::indeterminate());
            middle.ui_title("Table");
            let table = UiTable::new(&["Name", "Score", "Level"], players.len()).with_selected(selected).with_widths(&[0.5, 0.25, 0.25]);
            // The table doesn't sort the rows: sorted by the column chosen in the last frame.
            let mut order: Vec<usize> = (0..players.len()).collect();
            if let Some((column, ascending)) = sort {
                order.sort_by(|a, b| {
                    let (a, b) = (players[*a], players[*b]);
                    match column {
                        0 => a.0.cmp(b.0),
                        1 => a.1.cmp(&b.1),
                        _ => a.2.cmp(&b.2),
                    }
                });
                if !ascending {
                    order.reverse();
                }
            }
            let output = table.show(&mut *middle, |ui, row, column| {
                let (name, score, level) = players[order[row]];
                match column {
                    0 => ui.ui_text(name),
                    1 => ui.ui_text(score),
                    _ => ui.ui_text(level),
                };
            });
            sort = output.value.sort;
            // The index of the player, not of the row.
            if let Some(row) = output.value.clicked {
                selected = Some(row);
                middle.ui_toast(ui_format!("{} chosen", players[order[row]].0));
            }
        }

        // The buttons to press.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Inputs");
        right.ui_add(UiInputIcon::new(KeyCode::E).with_text("Open"));
        right.ui_add(UiInputIcon::new(KeyCode::Space).with_pressed((time * 2.).fract() < 0.5).with_text("Jump"));
        right.ui_add(UiInputIcon::new(MouseButton::Left).with_text("Shoot"));
        right.ui_add(UiInputIcon::new(GamepadButton::South).with_text("Confirm"));
        // The key, or the button of the gamepad: from the device used last.
        let device = right.ui_device();
        right.ui_add(UiInputIcon::prompt(device, KeyCode::Escape, GamepadButton::East).with_text("Back (the last device)"));
        let pressed: &[GamepadButton] = if (time * 1.5).fract() < 0.5 { &[GamepadButton::South, GamepadButton::RightTrigger] } else { &[] };
        let stick = vec2(time.cos(), time.sin()) * 0.8;
        let labels = [(GamepadButton::South, "Jump"), (GamepadButton::West, "Attack"), (GamepadButton::RightTrigger, "Shield")];
        right.ui_add(UiController::new().with_pressed(pressed).with_sticks(stick, Vec2::ZERO).with_labels(&labels).with_battery(Some(0.7)).with_size(UiVec::new(UiFloat::ZERO, m(0.3))));
        let clicks: &[MouseButton] = if (time * 1.5).fract() < 0.5 { &[MouseButton::Left] } else { &[] };
        right.ui_add(UiMouse::new().with_pressed(clicks).with_labels(&[(MouseButton::Left, "Shoot"), (MouseButton::Right, "Aim")]).with_size(UiVec::new(UiFloat::ZERO, m(0.16))));
    }
}
