//! A scrolled list of a million elements: only the visible ones are made and drawn, the others are skipped
//! (`(0..1_000_000).skip(first)` takes no time).
//!
//! - Scroll with the mouse wheel over the list, or drag its scroll bar.
//! - Click an element to select it.
//! - "Grid": in cells, scrolled by rows. "Discrete": only whole elements, never a part of the first one.
//! - "Hide the list": it is not drawn at all.
//! - "Fade in": the elements that scroll into view fade in (`UiStyle::fade_in`). Off: they are shown at once.
//! - The smoothness is how the scroll follows its target (`UiScrollParam::lerp`).
//! - The buttons set the scroll of the list, kept by the drawer (`ui_scroll` and `ui_set_scroll`).
//! - Resize the window, or switch to the grid: the selected element stays in view (`with_focus`), else the one in the middle.
//!
//! Run with `cargo run -p hexga_ui --example scroll`
use hexga_engine::prelude::*;

const LEN: usize = 1_000_000;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title(format!("hexga_ui: a {LEN} elements"));
    let mut selected = None;
    let (mut grid, mut discrete, mut hidden) = (false, false, false);
    let mut fade_in = true;
    let mut lerp: float = 0.25;
    let mut list_id = None;
    let mut made = 0;

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        // The style is data: the time of the fade can change at any moment.
        ui.ui_style_mut(|style| style.fade_in = if fade_in { UiStyle::DEFAULT.fade_in } else { 0. });
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);

        // Where the buttons want the list to go, in rows from its start.
        let mut go_to: Option<UiScrollPos> = None;
        let mut scroll = list_id.and_then(|id| columns.ui_scroll(id)).unwrap_or_default();
        {
            let mut left = columns.ui_panel(UiVec::new(UiFloat::monitor_min(0.4), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("A million elements");
            left.ui_add(UiText::caption(ui_format!("{made} made in this frame, the others are skipped.")));
            match selected {
                Some(index) => left.ui_text(ui_format!("Selected: {index}")),
                None => left.ui_text("Click an element."),
            };
            if let Some(scroll) = list_id.and_then(|id| left.ui_scroll(id)) {
                left.ui_add(UiText::caption(ui_format!("Scroll: element {} (+{:.2} line), going to {}", scroll.value.index, scroll.value.fract, scroll.target.index)));
            }
            left.ui_separator();
            left.ui_checkbox(&mut grid, "Grid");
            left.ui_checkbox(&mut discrete, "Discrete");
            left.ui_checkbox(&mut hidden, "Hide the list");
            left.ui_checkbox(&mut fade_in, "Fade in");
            left.ui_text("Smoothness");
            {
                let mut row = left.ui_container(UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.045)), UiSeparatorAxis::X);
                for (value, name) in [(0.05, "Slow"), (0.25, "Smooth"), (1., "Instant")] {
                    row.ui_radio(&mut lerp, value, name);
                }
            }
            left.ui_separator();
            if left.ui_button("To the start").is_clicked() {
                go_to = Some(UiScrollPos::ZERO);
            }
            if left.ui_button("1000 elements forward").is_clicked() {
                go_to = Some(UiScrollPos::at(scroll.target.index.saturating_add(1000)));
            }
            if left.ui_button("To the end").is_clicked() {
                // Past the end: the last line.
                go_to = Some(UiScrollPos::at(usize::MAX));
            }
        }

        // Set the scroll of the list before drawing it: it is kept by the drawer.
        if let (Some(id), Some(go_to)) = (list_id, go_to) {
            columns.ui_set_scroll(id, *scroll.scroll_to(go_to));
        }
        made = 0;
        if !hidden {
            let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
            let param = UiScrollParam::DEFAULT.with_lerp(lerp).with_continuity(if discrete { Continuity::Discrete } else { Continuity::Continuous });
            let list = if grid {
                UiScrollList::new(0..LEN, UiVec::new(UiFloat::monitor_min(0.13), UiFloat::monitor_min(0.07))).grid()
            } else {
                UiScrollList::new(0..LEN, UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.05)))
            }
            .with_param(param)
            // Kept in view when the window is resized, or when the list becomes a grid. Else: the element in the middle.
            .with_focus(selected);
            // Called only for the visible elements.
            let output = right.ui_scroll_list(&list, |ui, index, _| {
                if selected == Some(index) { ui.ui_button(ui_format!("> {index} <")) } else { ui.ui_button(ui_format!("Element {index}")) }
            });
            made = output.value.len();
            for (index, button) in &output.value {
                if button.is_clicked() {
                    selected = Some(*index);
                }
            }
            list_id = Some(output.id);
        }
    }
}
