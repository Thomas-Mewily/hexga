//! Translations split in many files, all asked with a single key, and a mod that replaces some of them.
//!
//! Run with `cargo run -p hexga_locale --example translations`
use hexga_io::prelude::*;
use hexga_locale::prelude::*;

fn show(title: &str) {
    println!("--- {title}");
    for key in ["menu.play", "menu.quit", "item.sword", "item.shield"] {
        println!("{key:12} {}", Locale.translate(key));
    }
    println!();
}

fn main() -> IoResult {
    // Usually on the disk, next to what they translate. The end of the name of a file is its locale.
    let files = [
        ("_tmp/locale/translations/assets/en.ron", r#"{ "menu.play": "Play", "menu.quit": "Quit" }"#),
        ("_tmp/locale/translations/assets/fr.ron", r#"{ "menu.play": "Jouer" }"#),
        ("_tmp/locale/translations/assets/items/sword/en.ron", r#"{ "item.sword": "Sword" }"#),
        ("_tmp/locale/translations/assets/items/sword/fr.ron", r#"{ "item.sword": "Épée" }"#),
        ("_tmp/locale/translations/mods/pirate/menu.fr.json", r#"{ "menu.play": "À l'abordage !" }"#),
    ];
    for (path, content) in files {
        Fs.write_bytes_at(path, content.as_bytes())?;
    }

    Locale.set_sources(["_tmp/locale/translations/assets"]);
    Locale.set_locales("en-US");
    show("In English");

    // A text that isn't in French is in English, and "TODO" when nothing has it.
    Locale.set_locales("fr-FR");
    show("In French");

    // To do something else when nothing has it.
    if Locale.get_translation("item.shield").is_none() {
        println!("The shield has no name yet\n");
    }

    Locale.add_source("_tmp/locale/translations/mods/pirate");
    show("In French, with a mod");
    Ok(())
}
