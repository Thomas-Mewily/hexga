//! The menus of `hexga_ui`: a bar of menus (with a sub menu, shortcuts and checks), and a context menu.
//!
//! - Click a menu, or move in it with the arrows (`Enter` chooses, `Escape` closes).
//! - Click a file with the right button of the mouse (or a long touch) for its context menu.
//!
//! Run with `cargo run -p hexga_ui --example menus`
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
    CurrentWindow.set_title("hexga_ui: menus".to_string());
    let (mut grid, mut rulers) = (true, false);
    let mut chosen = String::from("Nothing yet");
    let files = ["level_1.map", "level_2.map", "boss.map"];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut page = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::Y);

        // A bar of menus. Built at each frame: the checks of `View` change.
        let view = [UiMenuItem::new("Grid").with_checked(grid), UiMenuItem::new("Rulers").with_checked(rulers)];
        if let Some(item) = page.ui_menu_bar(&[("File", FILE), ("Edit", EDIT), ("View", &view)]) {
            match item.label {
                "Grid" => grid = !grid,
                "Rulers" => rulers = !rulers,
                _ => {}
            };
            chosen = item.label.to_string();
        }

        let mut panel = page.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Menus");
        panel.ui_add(UiText::caption(ui_format!("Chosen: {chosen}")));
        panel.ui_add(UiText::caption(ui_format!("Grid {grid}, rulers {rulers}")));
        panel.ui_separator();
        // A context menu on each file.
        panel.ui_add(UiText::caption("Right click a file:"));
        for file in files {
            panel.ui_id(file);
            let target = panel.ui_button(file);
            if let Some(item) = panel.ui_context_menu(&target.value, CONTEXT) {
                chosen = format!("{} {file}", item.label);
            }
        }
    }
}
