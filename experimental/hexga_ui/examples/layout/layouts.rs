//! The flows of `hexga_ui` other than a line: a wrap (the elements go to the next line when the line is full), and a stack (the
//! elements over each other) in a screen kept at 16:9. The masonry is in the `masonry` example.
//!
//! - Resize the window: the wrap changes its lines, the screen keeps its ratio.
//!
//! Run with `cargo run -p hexga_ui --example layouts`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: layouts".to_string());
    let m = UiFloat::monitor_min;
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
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Wrap");
        {
            let mut wrap = panel.ui_flow(UiVec::new(UiFloat::ZERO, m(0.25)), UiFlow::WRAP);
            for i in 0..20 {
                let alloc = wrap.ui_alloc(UiVec::new(m(0.07), m(0.07)));
                wrap.ui_fill(&alloc.rect, colors[i % colors.len()]);
            }
        }
        panel.ui_title("Stack, in a screen at 16:9");
        let mut screen = panel.ui_aspect_ratio(UiVec::ZERO, 16. / 9., UiAlign::CENTER);
        let mut layers = screen.ui_flow(UiVec::ZERO, UiFlow::Stack);
        let rect = layers.ui_alloc(UiVec::ZERO).rect;
        layers.ui_fill(&rect, Color::rgba(0.08, 0.1, 0.16, 1.));
        layers.ui_align(UiAlign::CENTER).ui_title("Game over");
        layers.ui_align(UiAlign::BOTTOM).ui_add(UiText::caption("Press a key"));
    }
}
