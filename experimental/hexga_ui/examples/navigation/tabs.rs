//! Tabs in `hexga_ui` (radios drawn as tabs), each page with group boxes: boxes with a title in their border.
//!
//! - Click a tab, or focus it with `Tab` and press `Enter`.
//!
//! Run with `cargo run -p hexga_ui --example tabs`
use hexga_engine::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Output {
    Speakers,
    Headphones,
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: tabs".to_string());
    let m = UiFloat::monitor_min;
    let mut tab = 0;
    let (mut music, mut effects, mut output) = (0.6, 0.8, Output::Speakers);
    let (mut fullscreen, mut vsync) = (false, true);
    let (mut sensitivity, mut invert) = (0.5, false);

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);

        // The tabs, then the content of the selected one.
        {
            let mut left = columns.ui_panel(UiVec::new(m(0.95), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Settings");
            left.ui_radios(&mut tab, &[(0, "Audio"), (1, "Video"), (2, "Controls")], UiChoiceLook::Tab);
            let group = UiVec::new(UiFloat::ZERO, m(0.16));
            match tab {
                0 => {
                    {
                        let mut volume = left.ui_group_box(group, "Volume");
                        volume.ui_property("Music").ui_slider(&mut music, 0. ..=1.);
                        volume.ui_property("Effects").ui_slider(&mut effects, 0. ..=1.);
                    }
                    let mut out = left.ui_group_box(group, "Output");
                    out.ui_radio(&mut output, Output::Speakers, "Speakers");
                    out.ui_radio(&mut output, Output::Headphones, "Headphones");
                }
                1 => {
                    let mut screen = left.ui_group_box(group, "Screen");
                    screen.ui_switch(&mut fullscreen, "Fullscreen");
                    screen.ui_switch(&mut vsync, "Vertical sync");
                }
                _ => {
                    let mut mouse = left.ui_group_box(group, "Mouse");
                    mouse.ui_property("Sensitivity").ui_slider(&mut sensitivity, 0. ..=1.);
                    mouse.ui_switch(&mut invert, "Invert the y axis");
                }
            }
        }

        // The values.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Values");
        right.ui_add(UiText::caption(ui_format!("Music {music:.2}, effects {effects:.2}, {output:?}")));
        right.ui_add(UiText::caption(ui_format!("Fullscreen {fullscreen}, vertical sync {vsync}")));
        right.ui_add(UiText::caption(ui_format!("Sensitivity {sensitivity:.2}, inverted {invert}")));
    }
}
