//! Drag and drop in `hexga_ui`: tasks dragged from a column to another one. A column shows an outline while a task is
//! dragged over it.
//!
//! - Drag a task, and drop it in another column.
//!
//! Run with `cargo run -p hexga_ui --example drag_and_drop`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: drag and drop".to_string());
    let lanes = ["To do", "Doing", "Done"];
    // Each task, and its column.
    let mut tasks = vec![("Draw the hero", 0), ("Write the music", 0), ("Fix the jump", 1), ("Add a menu", 0), ("Test on the web", 2), ("Make a level", 1)];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        ui.ui_root().with_color(Color::rgba(0.004, 0.005, 0.008, 1.)).draw();
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        let board = columns.rect();
        let width = board.size.x / lanes.len() as float;
        for (lane, title) in lanes.into_iter().enumerate() {
            // Share the available width, including each panel's margin, even in a small window.
            columns.ui_set_next_world(Some(Rect2::new(board.pos + vec2(width * lane as float, 0.), vec2(width, board.size.y))));
            let mut column = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
            let rect = column.rect();
            column.ui_title(title);
            for (index, (task, at)) in tasks.iter().enumerate() {
                if *at != lane {
                    continue;
                }
                column.ui_id(task);
                let card = column.ui_button(*task);
                // The payload: the index of the task.
                column.ui_drag(&card.value, card.rect, index as u64);
            }
            if column.ui_drag_over(rect).is_some() {
                column.ui_paint(|_, painter, style| painter.paint_outline(rect, painter.paint_world(style.line) * 2., style.color.accent));
            }
            if let Some(drag) = column.ui_drop(rect)
                && let Some(task) = tasks.get_mut(drag.payload as usize)
            {
                task.1 = lane;
            }
        }
    }
}
