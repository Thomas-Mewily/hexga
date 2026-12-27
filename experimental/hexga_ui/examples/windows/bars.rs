//! The bars of `hexga_ui`: a toolbar with a badge on a button, a status bar at the bottom, and a side panel that slides in.
//!
//! - `Panel` in the toolbar opens the side panel: `Escape` (or a click outside) hides it.
//! - `Mail` adds a message to the badge of `Inbox`, `Inbox` reads them.
//!
//! Run with `cargo run -p hexga_ui --example bars`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: bars".to_string());
    let m = UiFloat::monitor_min;
    let mut panel = false;
    let mut unread = 3;
    let mut read = 0;
    let (mut music, mut effects) = (0.6, 0.8);

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        {
            let mut page = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
            // A toolbar at the top.
            let inbox_rect;
            {
                let mut tools = page.ui_bar(false);
                // A button takes all the room left in a row: sized.
                let button = UiVec::new(m(0.12), UiFloat::ZERO);
                if tools.ui_set_next_size(button).ui_button("Panel").is_clicked() {
                    panel = !panel;
                }
                if tools.ui_set_next_size(button).ui_button("Mail").is_clicked() {
                    unread += 1;
                }
                let inbox = tools.ui_set_next_size(button).ui_button("Inbox");
                if inbox.is_clicked() {
                    read += unread;
                    unread = 0;
                }
                inbox_rect = inbox.rect;
            }
            // Drawn by the page: the badge goes out of its button, the toolbar would cut it.
            page.ui_badge(inbox_rect, unread);
            // A status bar at the bottom.
            {
                let mut status = page.ui_bar(true);
                status.ui_add(UiText::caption(ui_format!("{unread} unread")));
                status.ui_at_end().ui_add(UiText::caption(ui_format!("{read} read")));
            }
            page.ui_title("Bars");
            page.ui_add(UiText::caption("The toolbar is at the top, the status bar at the bottom, the content between them."));
        }

        // Over the rest: drawn last.
        if let Some(mut side) = ui.ui_side_panel(UiSide::Right, m(0.5), &mut panel) {
            side.ui_title("Side panel");
            side.ui_add(UiText::caption("It slides in from the side. Escape hides it."));
            side.ui_property("Music").ui_slider(&mut music, 0. ..=1.);
            side.ui_property("Effects").ui_slider(&mut effects, 0. ..=1.);
        }
    }
}
