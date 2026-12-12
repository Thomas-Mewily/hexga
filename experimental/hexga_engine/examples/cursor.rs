//! All the mouse cursors: a grid with one cell per [`CursorIcon`].
//!
//! Hover a cell to get its cursor: its name is in the window title.
//! Some cursors look the same, or fall back to the default one, depending on the platform.
//!
//! Run with `cargo run -p hexga_engine --example cursor`
use hexga_engine::event_loop::window::{CursorIcon, Windowable};
use hexga_engine::prelude::*;

const COLUMNS: usize = 6;

/// Row by row, from the top left.
const CURSORS: [CursorIcon; 36] = [
    CursorIcon::Default,
    CursorIcon::ContextMenu,
    CursorIcon::Help,
    CursorIcon::Pointer,
    CursorIcon::Progress,
    CursorIcon::Wait,
    CursorIcon::Cell,
    CursorIcon::Crosshair,
    CursorIcon::Text,
    CursorIcon::VerticalText,
    CursorIcon::Alias,
    CursorIcon::Copy,
    CursorIcon::Move,
    CursorIcon::NoDrop,
    CursorIcon::NotAllowed,
    CursorIcon::Grab,
    CursorIcon::Grabbing,
    CursorIcon::AllScroll,
    CursorIcon::EResize,
    CursorIcon::NResize,
    CursorIcon::NeResize,
    CursorIcon::NwResize,
    CursorIcon::SResize,
    CursorIcon::SeResize,
    CursorIcon::SwResize,
    CursorIcon::WResize,
    CursorIcon::EwResize,
    CursorIcon::NsResize,
    CursorIcon::NeswResize,
    CursorIcon::NwseResize,
    CursorIcon::ColResize,
    CursorIcon::RowResize,
    CursorIcon::ZoomIn,
    CursorIcon::ZoomOut,
    CursorIcon::DndAsk,
    CursorIcon::AllResize,
];

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("Cursors : hover a cell".to_owned());

    let rows = CURSORS.len().div_ceil(COLUMNS);
    // The window is 2 units wide and 2 units high.
    let cell_size = vec2(2.0 / COLUMNS as float, 2.0 / rows as float);
    let margin = vec2(0.01, 0.01);
    let mut hovered = None;

    loop {
        AppLoop.next_frame().await;

        let window = CurrentWindow.size().to_float();
        let mouse = Input.mouse_pos();
        // From the top left, like the grid.
        let column = (mouse.x / window.x.max(1.0) * COLUMNS as float) as usize;
        let row = (mouse.y / window.y.max(1.0) * rows as float) as usize;
        let index = Some(row * COLUMNS + column).filter(|&index| column < COLUMNS && index < CURSORS.len());

        if index != hovered {
            hovered = index;
            let icon = index.map_or(CursorIcon::Default, |index| CURSORS[index]);
            CurrentWindow.set_cursor(icon);
            CurrentWindow.set_title(format!("Cursors : {}", icon.name()));
        }

        for i in 0..CURSORS.len() {
            let top_left = vec2(-1.0 + (i % COLUMNS) as float * cell_size.x, 1.0 - (i / COLUMNS) as float * cell_size.y);
            let bottom_left = top_left - vec2(0.0, cell_size.y);
            let color = if hovered == Some(i) { Color::ORANGE } else { Color::rgb(0.2, 0.2, 0.2) };
            Draw.quad(DrawQuad::new(Rect2::new(bottom_left + margin, cell_size - margin * 2.0), color));
        }
    }
}
