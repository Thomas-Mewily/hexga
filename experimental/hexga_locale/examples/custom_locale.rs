//! A locale is only data: a file adds a new one, or changes how a known one writes its dates and its numbers.
//!
//! Run with `cargo run -p hexga_locale --example custom_locale`
use hexga_calendar::prelude::*;
use hexga_io::prelude::*;
use hexga_locale::prelude::*;

fn show(date: DateTime) {
    let format = Locale.format();
    println!("--- {} ({})", format.name, format.id);
    println!("{}", format.date_long(date.date));
    println!("{}", format.time(date.time));
    println!("{}", format.number(1234567.5));
    println!("{}\n", Locale.translate("menu.play"));
}

fn main() -> IoResult {
    // The keys `locale.*` say how it works. What it doesn't say (here the names of the days) is as in English.
    let files = [
        ("_tmp/locale/custom/pirate.qpi.ron", r#"{
            "locale.name": "Pirate",
            "locale.date.long": "'The' d'th day of' MMMM, y",
            "locale.time": "H 'bells and' m",
            "locale.number.group": "-",
            "menu.play": "Set sail!",
        }"#),
        // French, with another date.
        ("_tmp/locale/custom/fr.ron", r#"{ "locale.date.long": "EEE d MMM yy", "menu.play": "Jouer" }"#),
    ];
    for (path, content) in files {
        Fs.write_bytes_at(path, content.as_bytes())?;
    }
    let date: DateTime = "2026-12-25 20:30:00".parse().unwrap();

    Locale.set_locales("fr");
    show(date);
    Locale.set_sources(["_tmp/locale/custom"]);
    show(date);
    Locale.set_locales("qpi");
    show(date);
    Ok(())
}
