//! The elements of `hexga_ui`, drawn with the `Draw` of `hexga_engine`: texts, buttons, checkboxes, radios, progress bars, a grid,
//! a resizable area and a popup window.
//!
//! - Resize the window: the sizes depend on the monitor, so the elements keep their size on the screen.
//! - Hover the buttons: their color follows the cursor, and the second one changes its text.
//! - Click the first button: the grid gets more buttons, that fade in when they appear.
//! - "Light" and "Compact" change the style (data): the colors, and the coefficient of the margins.
//! - Uncheck "Bars": they are not drawn, but their space is kept (`ui_enable`).
//! - Drag the corner of the area to resize it, open the window and drag its title bar.
//!
//! Run with `cargo run -p hexga_ui --example widgets`
use hexga_engine::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Difficulty {
    Easy,
    Normal,
    Hard,
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: widgets".to_string());
    let mut clicks = 0;
    let (mut sound, mut music, mut light, mut compact, mut bars) = (true, false, false, false, true);
    let mut difficulty = Difficulty::Normal;
    let mut window_open = true;

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        // The style is data: it can change at any moment.
        ui.ui_style_mut(|style| {
            style.color = if light { UiPalette::LIGHT } else { UiPalette::DARK };
            style.margin_coef = if compact { 0.3 } else { 1. };
        });
        let background = if light { Color::rgba(0.5, 0.55, 0.6, 1.) } else { Color::rgba(0.004, 0.005, 0.008, 1.) };
        Draw.quad().rect(ui.ui_root()).color(background);

        // The whole screen, split in two columns side by side.
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        {
            // As wide on every screen, and all the height.
            let mut left = columns.ui_panel(UiVec::new(UiFloat::monitor_min(0.42), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Widgets");
            left.ui_add(UiText::caption("Resize the window: the sizes depend on the monitor."));
            if left.ui_button(ui_format!("Clicked {clicks} times")).is_clicked() {
                clicks += 1;
            }
            left.ui_add(UiProgressBar::from_range((clicks % 10) as float, 0., 9.));
            // Its content changes while it is hot, with more margin around it.
            left.ui_margin(UiFloat::monitor_min(0.008)).ui_add(UiButton::new(UiText::new("Hover me")).with_hover(UiText::new("Click me!")));
            if left.ui_button(if window_open { "Close the window" } else { "Open the window" }).is_clicked() {
                window_open = !window_open;
            }
            left.ui_separator();
            // Two columns of checkboxes.
            {
                let mut row = left.ui_container(UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.09)), UiSeparatorAxis::X);
                {
                    let mut column = row.ui_container(UiVec::new(UiFloat::monitor_min(0.18), UiFloat::ZERO), UiSeparatorAxis::Y);
                    column.ui_checkbox(&mut sound, "Sound");
                    column.ui_checkbox(&mut music, "Music");
                }
                let mut column = row.ui_container(UiVec::ZERO, UiSeparatorAxis::Y);
                column.ui_checkbox(&mut light, "Light");
                column.ui_checkbox(&mut compact, "Compact");
            }
            left.ui_separator();
            // Side by side.
            {
                let mut row = left.ui_container(UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.045)), UiSeparatorAxis::X);
                for (value, name) in [(Difficulty::Easy, "Easy"), (Difficulty::Normal, "Normal"), (Difficulty::Hard, "Hard")] {
                    row.ui_radio(&mut difficulty, value, name);
                }
            }
            left.ui_add(UiText::caption(ui_format!("Difficulty: {difficulty:?}")));
            left.ui_separator();
            left.ui_checkbox(&mut bars, "Bars (their space is kept)");
            for i in 1..=4 {
                left.ui_enable(bars, UiProgressBar::new(i as float / 4.));
            }
            left.ui_text("After the bars");
        }
        {
            let mut right = columns.ui_container(UiVec::ZERO, UiSeparatorAxis::Y);
            right.ui_title("A grid");
            {
                // As many cells in a row as it fits. The new buttons fade in.
                let cell = UiVec::new(UiFloat::monitor_min(0.11), UiFloat::monitor_min(0.055));
                let mut grid = right.ui_grid(UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.2)), cell);
                for i in 0..(clicks % 20 + 3) {
                    grid.ui_button(i);
                }
            }
            right.ui_title("A resizable area");
            {
                let min = UiVec::new(UiFloat::monitor_min(0.3), UiFloat::monitor_min(0.12));
                let max = UiVec::new(UiFloat::monitor_min(0.8), UiFloat::monitor_min(0.4));
                let mut area = right.ui_area(&UiArea::new(min).with_max(max).resizable());
                let id = area.id();
                area.ui_text("Drag the corner to resize me.");
                let visible = area.ui_visible_time(id);
                area.ui_add(UiText::caption(ui_format!("Visible for {visible:.1} s")));
                // The id comes from a hint: it is kept when the elements before it change.
                area.ui_id("always the same").ui_button("A button with a stable id");
            }
        }
        drop(columns);

        // Over the rest: drawn last.
        let window = UiWindow::new(UiText::title("A window")).with_align(UiAlign::BOTTOM_RIGHT);
        if let Some(mut window) = ui.ui_window(&window, &mut window_open) {
            window.ui_text("Drag my title bar to move me.");
            window.ui_checkbox(&mut sound, "Sound");
            window.ui_checkbox(&mut music, "Music");
            window.ui_add(UiProgressBar::new(if sound { 0.8 } else { 0.1 }));
        }

        //Draw.circle().center(Input.mouse_pos_world()).radius(0.25);
    }
}
