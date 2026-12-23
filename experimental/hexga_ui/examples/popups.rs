//! What goes over the rest in `hexga_ui`: a bar of menus (with a sub menu, shortcuts and checks), a context menu, a popover
//! with an arrow, a tooltip, toasts, a modal window over a dimmed screen, and tasks dragged from a column to another one.
//!
//! - Click a menu, or move in it with the arrows (`Enter` chooses, `Escape` closes).
//! - Click a button with the right button of the mouse (or a long touch) for its context menu.
//! - Drag a task, and drop it in the other column.
//!
//! Run with `cargo run -p hexga_ui --example popups`
use hexga_engine::prelude::*;

const RECENT: &[UiMenuItem] = &[UiMenuItem::new("level_1.map"), UiMenuItem::new("level_2.map"), UiMenuItem::new("boss.map")];
const FILE: &[UiMenuItem] = &[
    UiMenuItem::new("New").with_shortcut("Ctrl+N"),
    UiMenuItem::new("Open").with_shortcut("Ctrl+O"),
    UiMenuItem::new("Recent").with_children(RECENT),
    UiMenuItem::SEPARATOR,
    UiMenuItem::new("Quit"),
];
const EDIT: &[UiMenuItem] = &[
    UiMenuItem::new("Undo").with_shortcut("Ctrl+Z"),
    UiMenuItem::new("Redo").with_shortcut("Ctrl+Y"),
    UiMenuItem::SEPARATOR,
    UiMenuItem::new("Cut").with_shortcut("Ctrl+X"),
    UiMenuItem::new("Copy").with_shortcut("Ctrl+C"),
    UiMenuItem::new("Paste").with_shortcut("Ctrl+V").with_enabled(false),
];
const CONTEXT: &[UiMenuItem] = &[UiMenuItem::new("Rename"), UiMenuItem::new("Duplicate"), UiMenuItem::SEPARATOR, UiMenuItem::new("Delete")];

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: popups".to_string());
    let m = UiFloat::monitor_min;
    let (mut grid, mut rulers) = (true, false);
    let mut chosen = String::from("Nothing yet");
    // Open at the start, to show it.
    let mut share = true;
    let mut modal = false;
    let mut deleted = 0;
    // Each task, and its column.
    let mut tasks = vec![("Draw the hero", 0), ("Write the music", 0), ("Fix the jump", 1), ("Add a menu", 0), ("Test on the web", 1)];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        let share_rect;
        ui.ui_root().with_color(Color::rgba(0.004, 0.005, 0.008, 1.)).draw();
        {
            let mut page = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::Y);
            // Built at each frame: their checks change.
            let view = [UiMenuItem::new("Grid").with_checked(grid), UiMenuItem::new("Rulers").with_checked(rulers)];
            if let Some(item) = page.ui_menu_bar(&[("File", FILE), ("Edit", EDIT), ("View", &view)]) {
                match item.label {
                    "Grid" => grid = !grid,
                    "Rulers" => rulers = !rulers,
                    label => {
                        page.ui_toast(ui_format!("{label}"));
                    }
                };
                chosen = item.label.to_string();
            }
            let mut columns = page.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
            let column = UiVec::new(m(0.5), UiFloat::ZERO);

            // Menus, a popover, a tooltip, toasts, a modal.
            {
                let mut left = columns.ui_panel(column, UiSeparatorAxis::Y);
                left.ui_title("Popups");
                left.ui_add(UiText::caption(ui_format!("Chosen: {chosen}")));
                left.ui_add(UiText::caption(ui_format!("Grid {grid}, rulers {rulers}")));
                let target = left.ui_button("Right click me");
                if let Some(item) = left.ui_context_menu(&target.value, CONTEXT) {
                    chosen = item.label.to_string();
                }
                let button = left.ui_button("Share (a popover)");
                if button.is_clicked() {
                    share = !share;
                }
                share_rect = button.rect;
                let hover = left.ui_button("Hover me");
                left.ui_tooltip(hover.id, "A tooltip: shown after a moment");
                if left.ui_button("A toast").is_clicked() {
                    left.ui_toast("Saved");
                }
                if left.ui_button("Delete (a modal)").is_clicked() {
                    modal = true;
                }
                left.ui_add(UiText::caption(ui_format!("{deleted} deleted")));
            }

            // Drag and drop.
            let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
            right.ui_title("Drag and drop");
            let mut lanes = right.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
            for (lane, title) in ["To do", "Done"].into_iter().enumerate() {
                let width = if lane == 0 { m(0.4) } else { UiFloat::ZERO };
                let mut column = lanes.ui_panel(UiVec::new(width, UiFloat::ZERO), UiSeparatorAxis::Y);
                let rect = column.rect();
                column.ui_title(title);
                for (index, (task, at)) in tasks.iter().enumerate() {
                    if *at != lane {
                        continue;
                    }
                    column.ui_id(task);
                    let card = column.ui_button(*task);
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

        // Over the rest: drawn last.
        if let Some(mut popup) = UiPopup::new(share_rect).with_side(UiSide::Right).with_arrow(true).with_size(UiVec::new(m(0.3), m(0.2))).show(ui, &mut share) {
            popup.ui_title("Share");
            if popup.ui_button("Copy the link").is_clicked() {
                popup.ui_set_clipboard("https://example.com".to_string());
                popup.ui_toast("Copied");
            }
            popup.ui_add(UiText::caption("A click out of it closes it"));
        }
        if modal {
            ui.ui_dim(0.7);
            let window = UiWindow::new(UiText::title("Delete?")).with_align(UiAlign::CENTER).with_size(UiVec::new(m(0.45), m(0.22)));
            let mut open = true;
            if let Some(mut content) = ui.ui_window(&window, &mut open) {
                content.ui_add(UiText::new("It can't be undone."));
                let mut row = content.ui_container(UiVec::new(UiFloat::ZERO, m(0.06)), UiSeparatorAxis::X);
                if row.ui_set_next_size(UiVec::new(m(0.12), UiFloat::ZERO)).ui_button("Delete").is_clicked() {
                    deleted += 1;
                    open = false;
                }
                if row.ui_set_next_size(UiVec::new(m(0.12), UiFloat::ZERO)).ui_button("Cancel").is_clicked() {
                    open = false;
                }
            }
            modal = open;
        }
    }
}
