//! A carousel in `hexga_ui`: pages, one at a time.
//!
//! - Swipe the carousel, or click one of its arrows.
//!
//! Run with `cargo run -p hexga_ui --example carousel`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: carousel".to_string());
    let m = UiFloat::monitor_min;
    let mut slide = 0;
    let colors = [Color::rgba(0.25, 0.47, 0.85, 1.), Color::rgba(0.85, 0.35, 0.4, 1.), Color::rgba(0.3, 0.7, 0.45, 1.)];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        ui.ui_root().with_color(Color::rgba(0.004, 0.005, 0.008, 1.)).draw();
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Carousel");
        let mut pages = panel.ui_carousel(UiVec::new(UiFloat::ZERO, m(0.3)), &mut slide, colors.len());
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
