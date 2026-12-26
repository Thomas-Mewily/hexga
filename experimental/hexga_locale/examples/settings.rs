//! The locales chosen by the user are kept in a file, and used at the next launch.
//!
//! Run with `cargo run -p hexga_locale --example settings`
use hexga_asset::prelude::*;
use hexga_io::prelude::*;
use hexga_locale::prelude::*;

const SETTINGS: &str = "_tmp/locale/settings/locales.ron";

fn main() {
    let _ = Fs.remove_at(SETTINGS);

    // The first launch: the language of the system.
    let mut settings = Asset::<Locales>::load_or_create(SETTINGS, || Locale.locales());
    println!("[system] {:?}", &**settings.value());

    // Chosen in a menu.
    *settings.value_mut() = Locales::from(["ja", "fr-CH"]);
    settings.save().unwrap();
    println!("[file]   {}", String::from_utf8_lossy(&Fs.read_bytes_at(SETTINGS).unwrap()).split_whitespace().collect::<String>());
    drop(settings);

    // The next launch.
    let settings = Asset::<Locales>::load_or_create(SETTINGS, || Locale.locales());
    Locale.set_locales(settings.value().clone());
    for format in Locale.formats() {
        println!("[used]   {:6} {}", format.id.to_string(), format.name);
    }
}
