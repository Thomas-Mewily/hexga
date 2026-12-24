//! The flows of `hexga_ui` other than a line: a masonry (each element goes under the shortest column), a wrap (the elements go
//! to the next line when the line is full), and a stack (the elements over each other) in a screen kept at 16:9.
//!
//! - Resize the window: the wrap changes its lines, the screen keeps its ratio.
//!
//! Run with `cargo run -p hexga_ui --example layouts`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: layouts".to_string());
    let m = UiFloat::monitor_min;
    let heights = [0.12, 0.18, 0.09, 0.15, 0.1, 0.2, 0.13, 0.09, 0.16, 0.11, 0.14, 0.08];
    let colors = [
        Color::rgba(0.25, 0.47, 0.85, 1.),
        Color::rgba(0.85, 0.35, 0.4, 1.),
        Color::rgba(0.3, 0.7, 0.45, 1.),
        Color::rgba(0.9, 0.7, 0.25, 1.),
        Color::rgba(0.6, 0.4, 0.85, 1.),
    ];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        ui.ui_root().with_color(Color::rgba(0.004, 0.005, 0.008, 1.)).draw();
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);

        // A masonry.
        {
            let mut left = columns.ui_panel(UiVec::new(m(0.85), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Masonry");
            let mut wall = left.ui_flow(UiVec::ZERO, UiFlow::masonry(3));
            for (i, height) in heights.iter().enumerate() {
                let alloc = wall.ui_alloc(UiVec::new(UiFloat::ZERO, m(*height)));
                wall.ui_fill(&alloc.rect, colors[i % colors.len()]);
            }
        }

        // A wrap, a stack.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Wrap");
        {
            let mut wrap = right.ui_flow(UiVec::new(UiFloat::ZERO, m(0.25)), UiFlow::WRAP);
            for i in 0..20 {
                let alloc = wrap.ui_alloc(UiVec::new(m(0.07), m(0.07)));
                wrap.ui_fill(&alloc.rect, colors[i % colors.len()]);
            }
        }
        right.ui_title("Stack, in a screen at 16:9");
        let mut screen = right.ui_aspect_ratio(UiVec::ZERO, 16. / 9., UiAlign::CENTER);
        let mut layers = screen.ui_flow(UiVec::ZERO, UiFlow::Stack);
        let rect = layers.ui_alloc(UiVec::ZERO).rect;
        layers.ui_fill(&rect, Color::rgba(0.08, 0.1, 0.16, 1.));
        layers.ui_align(UiAlign::CENTER).ui_title("Game over");
        layers.ui_align(UiAlign::BOTTOM).ui_add(UiText::caption("Press a key"));
    }
}
