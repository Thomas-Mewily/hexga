//! The lists of `hexga_ui`, side by side in a splitter: an inventory (a list in cells, whose slots are dragged to swap them),
//! and a list by pages.
//!
//! - Drag a slot of the inventory on another one to swap them: it follows the cursor, the slot under it is highlighted, and the
//!   text above says what would happen.
//! - Drag the bar of the splitter.
//! - Click the arrows under the list to change its page.
//!
//! Run with `cargo run -p hexga_ui --example lists`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: lists".to_string());
    let m = UiFloat::monitor_min;
    let mut split = 0.55;
    let mut slots = ["Axe", "Bow", "", "Key", "", "Map", "Gem", "", "", "Hat", "", "Orb", "", "Ring", "", ""];
    let mut page = 0;
    // While a slot is dragged: it, and the one it is over.
    let mut hint: Option<(usize, Option<usize>)> = None;
    let names = ["Ada", "Alan", "Barbara", "Claude", "Dennis", "Donald", "Edsger", "Grace", "John", "Ken", "Linus", "Margaret", "Niklaus", "Tim"];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Lists");
        let [first, second] = panel.ui_splitter(UiVec::ZERO, UiSeparatorAxis::X, &mut split);

        // An inventory.
        {
            let mut inventory = panel.ui_container_in(&first, UiSeparatorAxis::Y);
            // What the drag would do: known from the previous frame.
            let name = |slot: usize| if slots[slot].is_empty() { "the empty slot" } else { slots[slot] };
            match hint {
                Some((dragged, Some(over))) => inventory.ui_add(UiText::caption(ui_format!("Swap {} with {}", name(dragged), name(over)))),
                Some((dragged, None)) => inventory.ui_add(UiText::caption(ui_format!("Drop {} on another slot", name(dragged)))),
                None => inventory.ui_add(UiText::caption("An inventory: drag a slot on another one")),
            };
            let cell = UiVec::new(m(0.1), m(0.1));
            let list = UiList::new(slots.iter().map(|item| UiButton::new(UiText::caption(*item)))).with_cells(cell).with_draggable(true);
            let listed = inventory.ui_add(list).value;
            hint = listed.dragged.map(|dragged| (dragged, listed.over));
            if let Some((a, b)) = listed.swap {
                slots.swap(a, b);
            }
        }

        // A list by pages.
        let mut people = panel.ui_container_in(&second, UiSeparatorAxis::Y);
        people.ui_add(UiText::caption("By pages"));
        let list = UiList::new(names.iter().map(|name| UiText::new(*name))).with_page(page, 8);
        page = people.ui_add(list).value.page;
    }
}
