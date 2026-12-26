//! Hot reload: the translations are edited, added and removed while the app runs.
//!
//! Run with `cargo run -p hexga_locale --example hot_reload`
use hexga_asset::prelude::*;
use hexga_io::prelude::*;
use hexga_locale::prelude::*;

fn show(title: &str) {
    println!("{title:10} play: {:10} quit: {}", Locale.translate("play"), Locale.translate("quit"));
}

fn main() -> IoResult {
    let _ = Fs.remove_at("_tmp/locale/hot_reload");
    Fs.write_bytes_at("_tmp/locale/hot_reload/fr.ron", br#"{ "play": "Jouer" }"#)?;
    Locale.set_sources(["_tmp/locale/hot_reload"]);
    Locale.set_locales("fr");
    show("[start]");

    // Edited by something else: nothing changes until it is reloaded.
    Fs.write_bytes_at("_tmp/locale/hot_reload/fr.ron", br#"{ "play": "Commencer" }"#)?;
    Fs.write_bytes_at("_tmp/locale/hot_reload/menu/fr.ron", br#"{ "quit": "Quitter" }"#)?;
    show("[edit]");
    Locale.hot_reload();
    show("[reload]");

    Fs.remove_at("_tmp/locale/hot_reload/menu/fr.ron")?;
    Locale.hot_reload();
    show("[remove]");

    // Not valid: the last valid texts are kept.
    Fs.write_bytes_at("_tmp/locale/hot_reload/fr.ron", b"{ oops")?;
    if let Err(errors) = Locale.try_hot_reload() {
        println!("[error]    {} file can't be read", errors.len());
    }
    show("[kept]");
    Ok(())
}
