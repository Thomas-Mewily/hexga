//! From 1 to 4 locales, in order: the first one that has a text gives it, or all of them at once (to learn a language).
//!
//! Run with `cargo run -p hexga_locale --example many_languages`
use hexga_io::prelude::*;
use hexga_locale::prelude::*;

fn main() -> IoResult {
    let files = [
        ("_tmp/locale/many/en.ron", r#"{ "sword": "Sword", "shield": "Shield", "potion": "Potion", "map": "Map" }"#),
        ("_tmp/locale/many/fr.ron", r#"{ "sword": "Épée", "shield": "Bouclier" }"#),
        ("_tmp/locale/many/ja.ron", r#"{ "sword": "剣", "shield": "盾", "potion": "ポーション" }"#),
    ];
    for (path, content) in files {
        Fs.write_bytes_at(path, content.as_bytes())?;
    }
    println!("The language of the system: {}\n", Locale.primary());

    Locale.set_sources(["_tmp/locale/many"]);
    Locale.set_locales(["fr-FR", "ja"]);

    println!("--- One text: in French, else in Japanese, else in English");
    for key in ["sword", "shield", "potion", "map"] {
        println!("{key:8} {}", Locale.translate(key));
    }

    // Their language is next to them, or not: chosen by the user.
    for label in [LocaleLabel::Never, LocaleLabel::Language, LocaleLabel::Always] {
        Locale.set_label(label);
        println!("\n--- All of them, LocaleLabel::{label:?}");
        for key in ["sword", "shield", "potion", "map"] {
            let texts: Vec<String> = Locale.translations(key).iter().map(ToString::to_string).collect();
            println!("{key:8} {}", texts.join(", "));
        }
    }

    println!("\n--- Always between 1 and {}", Locales::MAX);
    for locales in [vec![], vec!["not a locale"], vec!["fr", "fr", "ja"], vec!["fr", "ja", "de", "es", "it"]] {
        println!("{:35} {:?}", format!("{locales:?}"), &*Locales::from(locales));
    }
    Ok(())
}
