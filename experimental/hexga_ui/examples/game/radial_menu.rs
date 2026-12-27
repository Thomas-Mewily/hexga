//! A radial menu of a game with `hexga_ui`.
//!
//! - Point at a part of the menu, click to choose it.
//!
//! Run with `cargo run -p hexga_ui --example radial_menu`
use hexga_engine::prelude::*;

const ACTIONS: &[&str] = &["Heal", "Attack", "Defend", "Flee", "Item", "Magic"];

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: radial menu".to_string());
    let m = UiFloat::monitor_min;
    let mut pointed = None;

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Radial menu");
        let radial = panel.ui_add(UiRadialMenu::new(ACTIONS).with_size(UiVec::new(m(0.42), m(0.42)))).value;
        pointed = radial.hot.or(pointed);
        if let Some(chosen) = radial.chosen {
            panel.ui_toast(ui_format!("{}", ACTIONS[chosen]));
        }
        match pointed {
            Some(action) => panel.ui_add(UiText::caption(ui_format!("Pointed at: {}", ACTIONS[action]))),
            None => panel.ui_add(UiText::caption("Point at a part")),
        };
    }
}
