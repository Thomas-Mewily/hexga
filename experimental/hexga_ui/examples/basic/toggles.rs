//! The looks of the toggles of `hexga_ui`: switches, toggle buttons, a segmented control (radios drawn as buttons) and chips
//! in a flow that wraps. The checkboxes and the radios are in the `widgets` example, the tabs in `tabs`.
//!
//! - Click a toggle, or focus it with `Tab` and press `Enter` (or `Space`).
//!
//! Run with `cargo run -p hexga_ui --example toggles`
use hexga_engine::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum View {
    List,
    Grid,
    Map,
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: toggles".to_string());
    let m = UiFloat::monitor_min;
    let (mut fullscreen, mut vsync) = (false, true);
    let (mut bold, mut italic) = (true, false);
    let mut view = View::List;
    let names = ["Rust", "Games", "Ui", "Web", "Music", "Art"];
    let mut tags = [true, false, true, false, false, true];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);

        // The toggles.
        {
            let mut left = columns.ui_panel(UiVec::new(m(0.95), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Switches");
            left.ui_switch(&mut fullscreen, "Fullscreen");
            left.ui_switch(&mut vsync, "Vertical sync");
            left.ui_title("Toggle buttons");
            {
                let mut row = left.ui_container(UiVec::new(UiFloat::ZERO, m(0.045)), UiSeparatorAxis::X);
                bold = row.ui_add(UiCheckbox::new(bold).with_text("Bold").with_look(UiToggleLook::Button)).value.checked;
                italic = row.ui_add(UiCheckbox::new(italic).with_text("Italic").with_look(UiToggleLook::Button)).value.checked;
            }
            left.ui_title("Segmented control");
            left.ui_radios(&mut view, &[(View::List, "List"), (View::Grid, "Grid"), (View::Map, "Map")], UiChoiceLook::Button);
            left.ui_title("Chips");
            let mut chips = left.ui_flow(UiVec::new(UiFloat::ZERO, m(0.1)), UiFlow::WRAP);
            for (tag, name) in tags.iter_mut().zip(names) {
                chips.ui_id(name);
                *tag = chips.ui_add(UiCheckbox::new(*tag).with_text(name).with_look(UiToggleLook::Chip)).value.checked;
            }
        }

        // Their values.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Values");
        right.ui_add(UiText::caption(ui_format!("Fullscreen {fullscreen}, vertical sync {vsync}")));
        right.ui_add(UiText::caption(ui_format!("Bold {bold}, italic {italic}")));
        right.ui_add(UiText::caption(ui_format!("View {view:?}")));
        right.ui_add(UiText::caption("Tags:"));
        for (tag, name) in tags.iter().zip(names) {
            if *tag {
                right.ui_add(UiText::caption(name));
            }
        }
    }
}
