//! How each locale writes the dates and the numbers, the direction of its text and its keyboard.
//!
//! Run with `cargo run -p hexga_locale --example dates_and_numbers`
use hexga_calendar::prelude::*;
use hexga_locale::prelude::*;

fn main() {
    let date: DateTime = "2026-12-25 20:30:00".parse().unwrap();
    for locale in ["en-US", "en-GB", "fr-FR", "fr-CH", "de-DE", "de-CH", "es", "pt-BR", "pl", "ru", "ja", "zh", "ko", "ar"] {
        Locale.set_locales(locale);
        let format = Locale.format();
        println!("--- {locale}: {}", format.name);
        println!("{}", format.date_long(date.date));
        println!("{}", format.date_time(date));
        // Any number, here with 2 decimals.
        println!("{}", format.number(format_args!("{:.2}", 1234567.5)));
        println!("{:?}, {:?}\n", format.direction, format.keyboard);
    }
}
