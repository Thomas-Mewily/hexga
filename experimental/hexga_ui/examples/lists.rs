//! The lists of `hexga_ui`, side by side in a splitter: an inventory (a list in cells, whose slots are dragged to swap them),
//! and a list by pages.
//!
//! - Drag a slot of the inventory on another one to swap them.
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
    let names = ["Ada", "Alan", "Barbara", "Claude", "Dennis", "Donald", "Edsger", "Grace", "John", "Ken", "Linus", "Margaret", "Niklaus", "Tim"];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        ui.ui_root().with_color(Color::rgba(0.004, 0.005, 0.008, 1.)).draw();
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Lists");
        let [first, second] = panel.ui_splitter(UiVec::ZERO, UiSeparatorAxis::X, &mut split);

        // An inventory.
        {
            let mut inventory = panel.ui_container_in(&first, UiSeparatorAxis::Y);
            inventory.ui_add(UiText::caption("An inventory: drag a slot on another one"));
            let cell = UiVec::new(m(0.1), m(0.1));
            let list = UiList::new(slots.iter().map(|item| UiButton::new(UiText::caption(*item)))).with_cells(cell).with_draggable(true);
            if let Some((a, b)) = inventory.ui_add(list).value.swap {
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
