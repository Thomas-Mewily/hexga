//! The concepts and their looks: the code on the right only says what to draw (a choice, some sections, a number...), the
//! combo boxes on the left change the look of each concept, in the style ([`UiLooks`]). The state never changes with the look.
//!
//! - "Any number" and the sections: a click switches, `Shift` + click adds or removes one.
//!
//! Run with `cargo run -p hexga_ui --example looks`
use hexga_engine::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Difficulty {
    Easy,
    Normal,
    Hard,
}
const DIFFICULTIES: &[(Difficulty, &str)] = &[(Difficulty::Easy, "Easy"), (Difficulty::Normal, "Normal"), (Difficulty::Hard, "Hard")];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Page {
    Audio,
    Video,
    Files,
}
const PAGES: &[(Page, &str)] = &[(Page::Audio, "Audio"), (Page::Video, "Video"), (Page::Files, "Files")];
const TAGS: &[(&str, &str)] = &[("rust", "Rust"), ("games", "Games"), ("ui", "Ui"), ("music", "Music")];

const RECENT: &[UiMenuItem] = &[UiMenuItem::new("island.map"), UiMenuItem::new("cave.map")];
const ACTIONS: &[UiMenuItem] = &[
    UiMenuItem::new("New").with_shortcut("Ctrl+N"),
    UiMenuItem::new("Recent").with_children(RECENT),
    UiMenuItem::SEPARATOR,
    UiMenuItem::new("Save").with_shortcut("Ctrl+S"),
    UiMenuItem::new("Publish").with_enabled(false),
];
const FILES: &[(&str, &str, &str)] = &[("ferris.png", "12 kB", "Image"), ("rock.png", "8 kB", "Image"), ("theme.ogg", "2 MB", "Music"), ("cave.map", "64 kB", "Map")];

/// A combo box with every look of a concept.
fn look<L: UiLookKind>(ui: &mut Draw, concept: &str, look: &mut L) {
    let looks: Vec<_> = L::ALL.iter().map(|look| (*look, look.name())).collect();
    ui.ui_property(concept).ui_radios(look, &looks, UiChoiceLook::Combo);
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: looks".to_string());
    let m = UiFloat::monitor_min;
    let mut looks = UiLooks::DEFAULT;
    let mut fullscreen = true;
    let mut difficulty = Difficulty::Normal;
    let mut tags = vec!["rust", "ui"];
    let mut pages = vec![Page::Audio];
    let (mut volume, mut score) = (0.6, 3.);
    let mut selected = None;
    let mut options = false;

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);

        // The part of the designer.
        {
            let mut left = columns.ui_panel(UiVec::new(m(0.6), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Looks");
            look(&mut left, "Toggle", &mut looks.toggle);
            look(&mut left, "Choice", &mut looks.choice);
            look(&mut left, "Sections", &mut looks.sections);
            look(&mut left, "Number", &mut looks.number);
            look(&mut left, "Actions", &mut looks.actions);
            look(&mut left, "Floating", &mut looks.floating);
            look(&mut left, "Collection", &mut looks.collection);
        }

        // The part of the programmer: no look at all.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        let mut right = right.ui_scope_style_mut(|style| style.look = looks);
        let mut area = right.ui_scroll_area(UiVec::ZERO);
        if let Some(item) = area.ui_actions(ACTIONS) {
            area.ui_toast(item.label);
        }
        area.ui_checkbox(&mut fullscreen, "Fullscreen");
        area.ui_add(UiText::caption("Exactly one"));
        area.ui_choice(&mut difficulty, DIFFICULTIES);
        area.ui_add(UiText::caption("Any number"));
        area.ui_choice(&mut tags, TAGS);
        area.ui_add(UiText::caption("Sections"));
        area.ui_sections(&mut pages, PAGES, |ui, page| match page {
            Page::Audio => {
                ui.ui_add(UiText::caption("Volume"));
                ui.ui_number(&mut volume, 0.0..=1.);
            }
            Page::Video => {
                ui.ui_add(UiText::caption("Quality"));
                score = ui.ui_add(UiNumber::new(score).with_range(0., 5.).with_continuity(Continuity::Discrete)).value.value;
            }
            Page::Files => {
                let files = UiCollection::new(&["Name", "Size", "Kind"], FILES.len()).with_selected(selected).with_size(UiVec::new(UiFloat::ZERO, m(0.2)));
                let output = files.show(ui, |ui, file, field| {
                    let (name, size, kind) = FILES[file];
                    ui.ui_text([name, size, kind][field]);
                });
                selected = output.value.clicked.or(selected);
            }
        });
        area.ui_set_next_size(UiVec::new(m(0.2), m(0.045)));
        let button = area.ui_button("Options");
        if button.is_clicked() {
            options = !options;
        }
        drop(area);
        if let Some(mut window) = UiFloating::new("Options").with_source(button.rect).show(&mut *right, &mut options) {
            window.ui_checkbox(&mut fullscreen, "Fullscreen");
        }
    }
}
