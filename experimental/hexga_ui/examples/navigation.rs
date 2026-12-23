//! The elements of `hexga_ui` that show where you are: a stepper (the steps of a task), a breadcrumb (a path of folders), and
//! a carousel (pages, one at a time).
//!
//! - Click a step done to go back to it, or use `Back` and `Next`.
//! - Click a folder of the breadcrumb to go back to it.
//! - Swipe the carousel, or click one of its arrows.
//!
//! Run with `cargo run -p hexga_ui --example navigation`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: navigation".to_string());
    let m = UiFloat::monitor_min;
    let steps = ["Account", "Profile", "Theme", "Done"];
    let mut step = 1;
    let mut path = vec!["Home", "Games", "Hexga", "Saves"];
    let mut slide = 0;
    let colors = [Color::rgba(0.25, 0.47, 0.85, 1.), Color::rgba(0.85, 0.35, 0.4, 1.), Color::rgba(0.3, 0.7, 0.45, 1.)];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        ui.ui_root().with_color(Color::rgba(0.004, 0.005, 0.008, 1.)).draw();
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);

        // A stepper, a breadcrumb.
        {
            let mut left = columns.ui_panel(UiVec::new(m(0.95), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Stepper");
            if let Some(back) = left.ui_stepper(&steps, step).value {
                step = back;
            }
            {
                let mut row = left.ui_container(UiVec::new(UiFloat::ZERO, m(0.05)), UiSeparatorAxis::X);
                // A button takes all the room left in a row: sized.
                if row.ui_set_next_size(UiVec::new(m(0.12), UiFloat::ZERO)).ui_button("Back").is_clicked() {
                    step = step.saturating_sub(1);
                }
                if row.ui_set_next_size(UiVec::new(m(0.12), UiFloat::ZERO)).ui_button("Next").is_clicked() {
                    step = Ord::min(step + 1, steps.len() - 1);
                }
            }
            left.ui_add(UiText::caption(ui_format!("Step: {}", steps[step])));
            left.ui_separator();
            left.ui_title("Breadcrumb");
            if let Some(back) = left.ui_breadcrumb(&path).value {
                path.truncate(back + 1);
            }
            if left.ui_button("Open a folder").is_clicked() {
                path.push("Folder");
            }
        }

        // A carousel.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Carousel");
        let mut pages = right.ui_carousel(UiVec::new(UiFloat::ZERO, m(0.3)), &mut slide, colors.len());
        let rect = pages.ui_remaining();
        pages.ui_fill(&rect, colors[slide].faded(0.35));
        pages.ui_align(UiAlign::CENTER);
        match slide {
            0 => pages.ui_title("Swipe, or click an arrow"),
            1 => pages.ui_title("A page"),
            _ => pages.ui_title("The last page"),
        };
    }
}
