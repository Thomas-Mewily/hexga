//! What goes over the rest in `hexga_ui`: a popover with an arrow, a tooltip, toasts, and a modal window over a dimmed screen.
//! The menus are in the `menus` example.
//!
//! - A click out of the popover closes it.
//! - Hover a button a moment for its tooltip.
//!
//! Run with `cargo run -p hexga_ui --example popups`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: popups".to_string());
    let m = UiFloat::monitor_min;
    // Open at the start, to show it.
    let mut share = true;
    let mut modal = false;
    let mut deleted = 0;

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let share_rect;
        {
            let mut panel = ui.ui_panel(UiVec::new(m(0.7), UiFloat::ZERO), UiSeparatorAxis::Y);
            panel.ui_title("Popups");
            let button = panel.ui_button("Share (a popover)");
            if button.is_clicked() {
                share = !share;
            }
            share_rect = button.rect;
            let hover = panel.ui_button("Hover me");
            panel.ui_tooltip(hover.id, "A tooltip: shown after a moment");
            if panel.ui_button("A toast").is_clicked() {
                panel.ui_toast("Saved");
            }
            if panel.ui_button("Delete (a modal)").is_clicked() {
                modal = true;
            }
            panel.ui_add(UiText::caption(ui_format!("{deleted} deleted")));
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
                // A button takes all the room left in a row: sized.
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
