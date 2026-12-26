//! An app for Android, with a few things to try with the fingers: see `how_to_compile_for_android.md` in `hexga_engine`.
//!
//! - "Gestures": cards on a map, to drag, zoom and rotate (`Input.gestures()`).
//! - "Ui": the widgets of the ui, and a viewport moved with the fingers.
use hexga_engine::event_loop::window::traits::*;
use hexga_engine::prelude::*;

mod gestures;
mod widgets;

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Gestures,
    Ui,
}

/// The entry point on Android too: `#[hexga_engine::main]` makes its `android_main`.
#[hexga_engine::main("Hexga")]
pub async fn main() {
    let mut page = Page::Gestures;
    let mut gestures = gestures::GesturePage::default();
    let mut widgets = widgets::WidgetPage::default();

    // Big enough for the fingers.
    let style = Draw.ui_style().scaled(2.);
    Draw.ui_set_style(style);

    loop {
        let frame = AppLoop.next_frame().await;
        Draw.clear_target(Color::rgb(0.01, 0.012, 0.02));

        // Not under the bar of the phone, nor under its keyboard: 0.8 on its smallest side, the pages at the top.
        const BAR: float = 0.12;
        let safe = CurrentWindow.safe_area();
        let bar = safe.size.x.min(safe.size.y) * (BAR + 0.012) / 0.8;

        // The map first, below the bar: its cards go under it.
        if page == Page::Gestures {
            gestures.show(Rect2::new(safe.pos + vec2(0., bar), vec2(safe.size.x, float::max(safe.size.y - bar, 1.))));
        }

        let _focus = Draw.focus_in(Viewport { rect: safe, ..Draw.viewport() }, Rect2::new_centered(Vec2::ZERO, Vec2::splat(0.8)));
        // The bar, then the page under it.
        let ui = &mut Draw;
        let mut ui = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::Y);
        {
            let mut bar = ui.ui_panel(UiVec::new(UiFloat::ZERO, UiFloat::value(BAR)), UiSeparatorAxis::X);
            bar.ui_set_next_size(UiVec::new(UiFloat::value(0.2), UiFloat::ZERO));
            if bar.ui_button("Reset").is_clicked() {
                gestures = Default::default();
                widgets = Default::default();
            }
            bar.ui_radios(&mut page, &[(Page::Gestures, "Gestures"), (Page::Ui, "Ui")], UiChoiceLook::Tab);
        }
        if page == Page::Ui {
            widgets.show(&mut ui, frame.dt);
        }
    }
}
