//! Drag and drop in `hexga_ui`: tasks moved in their column, or to another one, at any place. The task dragged follows the
//! cursor, a gap shows where it would go, and the caller knows it while it is dragged: the column is outlined, and the bar at
//! the bottom says where it would go.
//!
//! - Drag a task, and drop it between two tasks: of another column, or of its own.
//!
//! Run with `cargo run -p hexga_ui --example drag_and_drop`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: drag and drop".to_string());
    let lanes = ["To do", "Doing", "Done"];
    // Each task and its column, in the order they are shown.
    let mut tasks = vec![("Draw the hero", 0), ("Write the music", 0), ("Fix the jump", 1), ("Add a menu", 0), ("Test on the web", 2), ("Make a level", 1)];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        // What is dragged, and where it would go: known before the columns are drawn.
        let dragged = ui.ui_dragged();
        let mut page = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::Y);

        // The hint, at the bottom.
        {
            let mut status = page.ui_bar(true);
            let hint = match dragged {
                Some(drag) => {
                    let task = tasks[drag.payload as usize].0;
                    match drag.over {
                        Some(over) => status.ui_str(ui_format!("Move \"{task}\" to {}, at the place {}", lanes[over.zone as usize], over.index + 1)),
                        None => status.ui_str(ui_format!("Drop \"{task}\" in a column")),
                    }
                }
                None => status.ui_str("Drag a task to move it"),
            };
            status.ui_add(UiText::caption(hint));
        }

        let mut columns = page.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        let board = columns.rect();
        let width = board.size.x / lanes.len() as float;
        for (lane, title) in lanes.into_iter().enumerate() {
            // Share the available width, including each panel's margin, even in a small window.
            columns.ui_set_next_world(Some(Rect2::new(board.pos + vec2(width * lane as float, 0.), vec2(width, board.size.y))));
            let mut column = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
            let rect = column.rect();
            column.ui_title(title);
            // The column takes the tasks: its tasks are its places.
            column.ui_drop_zone(lane as u64, rect, Some(UiAxis::Y));
            let mut place = 0;
            for (index, (task, at)) in tasks.iter().enumerate() {
                if *at != lane {
                    continue;
                }
                // The task dragged leaves its place: it follows the cursor.
                if dragged.is_some_and(|drag| drag.payload == index as u64) {
                    continue;
                }
                if dragged.is_some_and(|drag| drag.is_over(lane as u64, place)) {
                    column.ui_drag_placeholder();
                }
                column.ui_id(task);
                let card = column.ui_button(*task);
                // The payload: the index of the task.
                column.ui_drag(&card.value, card.rect, index as u64);
                column.ui_drop_item(card.rect);
                place += 1;
            }
            // After its last task.
            if dragged.is_some_and(|drag| drag.is_over(lane as u64, place)) {
                column.ui_drag_placeholder();
            }
            if dragged.is_some_and(|drag| drag.is_over_zone(lane as u64)) {
                column.ui_paint(|_, ui, style| {
                    let line = ui.ui_world(&style.line);
                    ui.outline(rect).thickness(line * 2.).align(-1.).color(style.color.accent);
                });
            }
        }
        drop(columns);
        drop(page);

        // The task dragged, at the cursor, over the rest.
        if let Some(drag) = dragged
            && let Some(mut ghost) = ui.ui_drag_ghost()
        {
            ghost.ui_button(tasks[drag.payload as usize].0);
        }
        // Dropped in a column: it goes there.
        if let Some(drag) = ui.ui_dropped()
            && let Some(over) = drag.over
        {
            let (task, _) = tasks.remove(drag.payload as usize);
            // Before the task of the column at this place (the task moved left out), else after its last one.
            let places = tasks.iter().enumerate().filter(|(_, (_, at))| *at == over.zone as usize).map(|(index, _)| index);
            let at = match places.clone().nth(over.index) {
                Some(index) => index,
                None => places.last().map_or(tasks.len(), |index| index + 1),
            };
            tasks.insert(at, (task, over.zone as usize));
        }
    }
}
