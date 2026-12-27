//! A table in `hexga_ui`, sorted by a click on the header of a column, and the row chosen.
//!
//! - Click the header of a column to sort the table (again to reverse it).
//! - Drag the bars between the headers to resize the columns.
//! - Click a row to choose it.
//!
//! Run with `cargo run -p hexga_ui --example table`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: table".to_string());
    let m = UiFloat::monitor_min;
    let players = [("Ada", 1200, 42), ("Alan", 950, 37), ("Grace", 1430, 51), ("Linus", 780, 29), ("Margaret", 1610, 58), ("Ken", 1010, 40), ("Tim", 660, 22)];
    let best = players.iter().map(|player| player.1).max().unwrap_or(1);
    // The index of a player, not of a row.
    let mut selected = None;
    let mut sort: Option<(usize, bool)> = None;

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);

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

        {
            let mut left = columns.ui_panel(UiVec::new(m(1.), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Players");
            let row_selected = selected.and_then(|player| order.iter().position(|index| *index == player));
            let table = UiTable::new(&["Name", "Score", "Level"], players.len()).with_selected(row_selected).with_widths(&[0.5, 0.25, 0.25]);
            let output = table.show(&mut *left, |ui, row, column| {
                let (name, score, level) = players[order[row]];
                match column {
                    0 => ui.ui_text(name),
                    1 => ui.ui_text(score),
                    _ => ui.ui_text(level),
                };
            });
            sort = output.value.sort;
            if let Some(row) = output.value.clicked {
                selected = Some(order[row]);
            }
        }

        // The player chosen.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Chosen");
        match selected {
            Some(player) => {
                let (name, score, level) = players[player];
                right.ui_title(name);
                right.ui_add(UiText::caption(ui_format!("Level {level}")));
                right.ui_add(UiText::caption(ui_format!("Score {score}, of the best one:")));
                right.ui_add(UiProgressBar::new(score as float / best as float));
            }
            None => {
                right.ui_add(UiText::caption("Click a row"));
            }
        }
    }
}
