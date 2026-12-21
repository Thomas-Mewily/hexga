//! The elements of `hexga_ui`, drawn with the `Draw` of `hexga_engine`: buttons, a margin, progress bars, separators, checkboxes,
//! radios, a list of elements of any size, and a very long list of elements of a fixed size.
//!
//! - Resize the window: the sizes depend on the monitor, so the elements keep their size on the screen.
//! - Click the first button: it fills the bar under it.
//! - Scroll the long list on the right with the mouse wheel: only its visible rows are drawn. Click a row: the bar on top shows
//!   where it is in the list.
//!
//! Run with `cargo run -p hexga_ui --example widgets`
use hexga_engine::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Difficulty {
    Easy,
    Normal,
    Hard,
}

const ROWS: usize = 10_000;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: widgets".to_string());
    let mut clicks = 0;
    let (mut sound, mut music) = (true, false);
    let mut difficulty = Difficulty::Normal;
    let mut scroll = 0;
    let mut selected = 0;

    loop {
        AppLoop.next_frame().await;
        let ui = &mut Draw;

        // The whole screen, split in two columns side by side.
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        {
            // As wide on every screen, and all the height.
            let mut left = columns.ui_panel(UiVec::new(UiFloat::monitor_min(0.3), UiFloat::ZERO), UiSeparatorAxis::Y);

            if left.ui_button().value.is_clicked() {
                clicks += 1;
            }
            left.ui_add(UiProgressBar::from_range((clicks % 10) as float, 0., 9.));
            // Smaller: in an empty space of 8 pixels on each side.
            left.ui_add(UiButton::new().with_margin(UiFloat::pixel(8.)));
            left.ui_add(UiSeparator::new());

            // Side by side, in a row as high as a checkbox.
            {
                let mut row = left.ui_container(UiVec::new(UiFloat::ZERO, UiCheckbox::SIZE.y), UiSeparatorAxis::Opposite);
                row.ui_checkbox(&mut sound);
                row.ui_checkbox(&mut music);
            }
            {
                let mut row = left.ui_container(UiVec::new(UiFloat::ZERO, UiCheckbox::SIZE.y), UiSeparatorAxis::Opposite);
                for value in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
                    row.ui_radio(&mut difficulty, value);
                }
            }
            left.ui_add(UiSeparator::new());

            // Elements of different sizes, until the panel is full.
            let bars: Vec<_> = (1..=20)
                .map(|i| {
                    let value = i as float / 20.;
                    UiProgressBar::new(value).with_size(UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.005 + 0.02 * value)))
                })
                .collect();
            left.ui_add(UiList::new(bars.iter()));
        }
        {
            let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
            right.ui_add(UiProgressBar::from_range(selected as float, 0., (ROWS - 1) as float));
            right.ui_add(UiSeparator::new());

            let wheel = Input.mouse_wheel().y;
            if wheel != 0. {
                scroll = Ord::clamp(scroll as isize - 3 * wheel.signum() as isize, 0, ROWS as isize - 1) as usize;
            }
            // Only the rows that fit are drawn: the others are skipped.
            let row = UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.03));
            let rows = UiFixedList::new((0..ROWS).map(|_| UiButton::new()), row).with_first(scroll);
            if let Some(index) = right.ui_add(rows).value.iter().position(|button| button.value.is_clicked()) {
                selected = scroll + index;
            }
        }
    }
}
