//! A carousel in `hexga_ui`: pages, one at a time.
//!
//! - Swipe the carousel, or click one of its sides (at any height) or a dot: the name of its page shows over it.
//! - Once it is clicked, or with `Tab`: left and right, with the arrows, `WASD` or a gamepad.
//! - Choose how a page goes to the next one: at once, by sliding or by fading, with an easing and a duration.
//!
//! Run with `cargo run -p hexga_ui --example carousel`
use hexga_engine::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Transition {
    Instant,
    Slide,
    /// To the background, then to the other page.
    Fade,
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: carousel".to_string());
    let m = UiFloat::monitor_min;
    let colors = [Color::rgba(0.25, 0.47, 0.85, 1.), Color::rgba(0.85, 0.35, 0.4, 1.), Color::rgba(0.3, 0.7, 0.45, 1.)];
    let titles = ["The first page", "A page", "The last page"];

    let transitions = [Transition::Instant, Transition::Slide, Transition::Fade];
    let transition_names = ["Instant", "Slide", "Fade"];
    let easings = [Easing::Linear, Easing::Smooth(3.), Easing::PowOut(3.), Easing::BackOut, Easing::BounceOut];
    let easing_names = ["Linear", "Smooth", "Slow at the end", "Back", "Bounce"];
    let (mut transition, mut easing, mut duration) = (1, 1, 0.4);

    let mut slide = 0;
    // The last change: the page it goes to, and where it was between the pages at this time (`0.5`: half of the first two).
    let (mut to, mut from, mut since) = (0, 0., 0.);

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        let time = ui.ui_time();
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Carousel");
        {
            let mut pages = panel.ui_carousel(UiVec::new(UiFloat::ZERO, m(0.45)), &mut slide, &titles);
            let position = |from: float, to: usize, since: float| match transitions[transition] {
                Transition::Instant => to as float,
                _ => from.ease(to as float, (time - since) / duration, easings[easing]),
            };
            if slide != to {
                // From where it is, even if the previous transition isn't over.
                (from, to, since) = (position(from, to, since), slide, time);
            }
            let position = position(from, to, since);
            let (id, rect, clip) = (pages.id(), pages.ui_remaining(), pages.ui_current().clip);
            for (i, (color, title)) in colors.into_iter().zip(titles).enumerate() {
                // In pages, from the one shown.
                let offset = i as float - position;
                let is_fade = transitions[transition] == Transition::Fade;
                if offset.abs() >= if is_fade { 0.5 } else { 1. } {
                    continue;
                }
                let moved = if is_fade { 0. } else { offset * rect.size.x };
                let page = Rect2::new(rect.pos + vec2(moved, 0.), rect.size);
                let alloc = UiAlloc { id: id.child(i as u32), outer: page, rect: page, clip: pages.ui_clip_of(page, clip), align: None };
                let mut content = pages.ui_container_in(&alloc, UiSeparatorAxis::Y);
                content.ui_fill(&page, color.faded(0.35));
                content.ui_align(UiAlign::CENTER);
                content.ui_title(title);
                if is_fade {
                    let background = content.ui_style().color.background;
                    content.ui_fill(&page, background.faded(offset.abs() * 2.));
                }
            }
        }
        panel.ui_separator();
        panel.ui_property("Transition").ui_combo_box(&mut transition, &transition_names);
        if transitions[transition] != Transition::Instant {
            panel.ui_property("Easing").ui_combo_box(&mut easing, &easing_names);
            panel.ui_property("Duration").ui_slider(&mut duration, 0.1..=2.);
        }
    }
}
