//! A window whose language is chosen by the user: the texts, the dates, the numbers and the keyboard change at once.
//!
//! - The texts are in `asset/language_menu`, a file for each language. `de-CH.ron` only has what is not the same as in `de.ron`.
//! - The names of the languages, and how they write the dates and the numbers, are already in the crate.
//! - The keyboard of the ui follows the [`Locale`]: AZERTY in French, QWERTZ in German.
//! - Nothing to rebuild: each frame asks the [`Locale`] for its texts.
//!
//! The other languages (Japanese, Russian, Arabic...) work the same way, with a font that has their letters. To keep the language chosen
//! for the next launch, see the example `settings`.
//!
//! Run with `cargo run -p hexga_locale --example language_menu`
// The gpu types (wgpu) are deep: checking that they are `Sync` goes past the default recursion limit (128).
#![recursion_limit = "256"]
use hexga_calendar::prelude::*;
use hexga_engine::prelude::*;

const TEXTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/asset/language_menu");
const LANGUAGES: [&str; 10] = ["en-US", "en-GB", "fr-FR", "fr-CH", "de-DE", "de-CH", "es-ES", "it-IT", "pt-PT", "nl-NL"];

#[hexga_engine::main]
async fn main() {
    // On the web there is no disk: the texts are embedded.
    wasm_embbed_dir!("asset/language_menu", concat!(env!("CARGO_MANIFEST_DIR"), "/asset/language_menu"));
    let m = UiFloat::monitor_min;

    // Not changed yet: the language of the system.
    let system = Locale.locales();
    // Each language in its own language, some at once. `None`: the one of the system, whose text is translated.
    let mut languages: Vec<(Option<LocaleID>, String)> = vec![(None, String::new())];
    for some in LANGUAGES.chunks(Locales::MAX) {
        Locale.set_locales(some.to_vec());
        languages.extend(Locale.formats().iter().map(|format| (Some(format.id), format.name.clone())));
    }
    Locale.set_locales(system.clone());
    Locale.set_sources([TEXTS]);

    let mut language: Option<LocaleID> = None;
    let mut gold = 1234567.5;

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);

        {
            let mut left = columns.ui_panel(UiVec::new(m(0.5), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title(Locale.translate("language"));
            languages[0].1 = Locale.translate("system").to_string();
            if left.ui_radios(&mut language, &languages, UiChoiceLook::List).value {
                // All that is needed to change the language.
                Locale.set_locales(language.map_or_else(|| system.clone(), Locales::from));
            }
        }

        let format = Locale.format();
        let now = Calendar.now();
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title(Locale.translate("welcome"));
        right.ui_add(UiText::caption(ui_format!("{} ({})", format.name, format.id)));

        right.ui_property(Locale.translate("today")).ui_text(format.date_long(now.date));
        right.ui_property("").ui_text(ui_format!("{}, {}", format.date(now.date), format.time_long(now.time)));
        right.ui_property(Locale.translate("gold")).ui_text(format.number(format_args!("{gold:.2}")));
        if right.ui_property("").ui_button(Locale.translate("dig")).is_clicked() {
            gold += 1234.25;
        }

        right.ui_separator();
        right.ui_text(ui_format!("{}: {:?}", Locale.translate("keys"), format.keyboard));
        // Where the keys are: `W` is written `Z` on an AZERTY keyboard.
        let labels = [(KeyCode::W, "keys.forward"), (KeyCode::S, "keys.backward"), (KeyCode::A, "keys.left"), (KeyCode::D, "keys.right"), (KeyCode::Space, "keys.jump")].map(|(key, text)| (key, Locale.translate(text)));
        right.ui_add(UiTutoKeyboard::new().with_labels(&labels.each_ref().map(|(key, text)| (*key, &**text))).with_size(UiVec::ZERO));
    }
}
